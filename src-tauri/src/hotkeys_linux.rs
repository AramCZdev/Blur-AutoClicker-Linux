//! Global hotkeys for X11/XWayland.
//!
//! The upstream hotkey listener is built around Win32 low-level hooks. On
//! Linux we use X11 passive grabs plus `QueryKeymap` to evaluate bindings.
//! Because active grabs are recreated whenever a binding changes, chords,
//! side-specific modifiers and hold mode all keep working without a
//! privileged helper.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use tauri::Manager;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{self, ConnectionExt as _, GrabMode, Keycode, Window};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use crate::engine::worker::{emit_status, now_epoch_ms, stop_clicker_inner};
use crate::error::poisoned_inner;
use crate::hotkeys::{handle_hotkey_pressed, handle_hotkey_released, HotkeyBinding};
use crate::AppHandle;

const SHIFT_MASK: u16 = 1 << 0;
const LOCK_MASK: u16 = 1 << 1;
const CONTROL_MASK: u16 = 1 << 2;
const MOD1_MASK: u16 = 1 << 3;
const MOD2_MASK: u16 = 1 << 4;
const MOD4_MASK: u16 = 1 << 6;

const KEY_SHIFT_L: u32 = 0xFFE1;
const KEY_SHIFT_R: u32 = 0xFFE2;
const KEY_CONTROL_L: u32 = 0xFFE3;
const KEY_CONTROL_R: u32 = 0xFFE4;
const KEY_ALT_L: u32 = 0xFFE9;
const KEY_ALT_R: u32 = 0xFFEA;
const KEY_SUPER_L: u32 = 0xFFEB;
const KEY_SUPER_R: u32 = 0xFFEC;

/// Translate the canonical token stored in a `HotkeyBinding` to an X11
/// keysym. Mouse-button tokens are intentionally unsupported here: X11
/// passive grabs are keyboard-only, and the Win32 mouse-hook behaviour can be
/// added later with button grabs if needed.
fn token_keysym(token: &str) -> Option<u32> {
    let token = token.trim().to_ascii_lowercase();

    if token.chars().count() == 1 {
        let ch = token.chars().next()?;
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            return Some(ch as u32);
        }
        return match ch {
            ' ' => Some(0x20),
            '/' => Some(0x2F),
            '\\' => Some(0x5C),
            ';' => Some(0x3B),
            '\'' => Some(0x27),
            '[' => Some(0x5B),
            ']' => Some(0x5D),
            '-' => Some(0x2D),
            '=' => Some(0x3D),
            '`' => Some(0x60),
            ',' => Some(0x2C),
            '.' => Some(0x2E),
            '<' => Some(0x3C),
            '>' => Some(0x3E),
            _ => None,
        };
    }

    if let Some(number) = token.strip_prefix('f') {
        if let Ok(n) = number.parse::<i32>() {
            if (1..=24).contains(&n) {
                return Some(0xFFBE + (n - 1) as u32);
            }
        }
    }

    if let Some(number) = token.strip_prefix("numpad") {
        if let Ok(n) = number.parse::<u32>() {
            if n <= 9 {
                return Some(0xFFB0 + n);
            }
        }
    }

    Some(match token.as_str() {
        "space" | "spacebar" => 0x20,
        "tab" => 0xFF09,
        "enter" | "return" => 0xFF0D,
        "backspace" => 0xFF08,
        "delete" | "del" => 0xFFFF,
        "insert" | "ins" => 0xFF63,
        "home" => 0xFF50,
        "end" => 0xFF57,
        "pageup" | "pgup" => 0xFF55,
        "pagedown" | "pgdn" => 0xFF56,
        "up" | "arrowup" => 0xFF52,
        "down" | "arrowdown" => 0xFF54,
        "left" | "arrowleft" => 0xFF51,
        "right" | "arrowright" => 0xFF53,
        "esc" | "escape" => 0xFF1B,
        "leftctrl" | "ctrlleft" | "lctrl" => KEY_CONTROL_L,
        "rightctrl" | "ctrlright" | "rctrl" => KEY_CONTROL_R,
        "leftshift" | "shiftleft" | "lshift" => KEY_SHIFT_L,
        "rightshift" | "shiftright" | "rshift" => KEY_SHIFT_R,
        "leftalt" | "altleft" | "lalt" => KEY_ALT_L,
        "rightalt" | "altright" | "ralt" | "altgr" => KEY_ALT_R,
        "leftsuper" | "superleft" | "leftwin" | "winleft" | "lwin" => KEY_SUPER_L,
        "rightsuper" | "superright" | "rightwin" | "winright" | "rwin" => KEY_SUPER_R,
        "capslock" => 0xFFE5,
        "numlock" => 0xFFB7,
        "scrolllock" => 0xFF14,
        "menu" | "apps" | "contextmenu" => 0xFF67,
        "printscreen" | "prtsc" | "snapshot" => 0xFF61,
        "pause" | "break" => 0xFF13,
        // Canonical names produced by the Windows physical-code parser.
        "backquote" => 0x60,
        "minus" => 0x2D,
        "equal" => 0x3D,
        "bracketleft" => 0x5B,
        "bracketright" => 0x5D,
        "backslash" => 0x5C,
        "semicolon" => 0x3B,
        "quote" | "apostrophe" => 0x27,
        "comma" => 0x2C,
        "period" | "dot" => 0x2E,
        "slash" => 0x2F,
        "numpadadd" => 0xFFAB,
        "numpadsubtract" => 0xFFAD,
        "numpadmultiply" => 0xFFAA,
        "numpaddivide" => 0xFFAF,
        "numpaddecimal" => 0xFFAE,
        _ => return None,
    })
}

pub(crate) fn keycode_for_keysym(keysym: u32) -> Option<Keycode> {
    let server = crate::x11::get()?;
    keyboard_codes(&server.connection)?.get(&keysym).copied()
}

fn keyboard_codes(conn: &RustConnection) -> Option<HashMap<u32, Keycode>> {
    let setup = conn.setup();
    let first = setup.min_keycode;
    let count = setup.max_keycode.saturating_sub(first).saturating_add(1);
    if count == 0 {
        return None;
    }
    let mapping = conn.get_keyboard_mapping(first, count).ok()?.reply().ok()?;
    let per_key = mapping.keysyms_per_keycode as usize;
    if per_key == 0 {
        return None;
    }

    let mut codes = HashMap::new();
    for (index, keysym) in mapping.keysyms.iter().enumerate() {
        let keycode = first.saturating_add((index / per_key) as u8);
        codes.entry(*keysym).or_insert(keycode);
    }
    Some(codes)
}

fn base_modifiers(binding: &HotkeyBinding) -> u16 {
    let mut mask = 0;
    if binding.ctrl || binding.left_ctrl || binding.right_ctrl {
        mask |= CONTROL_MASK;
    }
    if binding.alt || binding.left_alt || binding.right_alt {
        mask |= MOD1_MASK;
    }
    if binding.shift || binding.left_shift || binding.right_shift {
        mask |= SHIFT_MASK;
    }
    if binding.super_key || binding.left_super || binding.right_super {
        mask |= MOD4_MASK;
    }
    mask
}

/// All keycode/modifier pairs that must be grabbed for the current bindings.
/// Caps Lock and Num Lock are included as separate variants so a binding
/// works regardless of lock state.
fn grab_set(bindings: &[&HotkeyBinding], codes: &HashMap<u32, Keycode>) -> Vec<(Keycode, u16)> {
    let mut grabs = Vec::new();
    for binding in bindings {
        let base = base_modifiers(binding);
        for token in &binding.key_tokens {
            let Some(keycode) = token_keysym(token).and_then(|sym| codes.get(&sym)).copied() else {
                continue;
            };
            for mask in [
                base,
                base | LOCK_MASK,
                base | MOD2_MASK,
                base | LOCK_MASK | MOD2_MASK,
            ] {
                grabs.push((keycode, mask));
            }
        }
    }
    grabs.sort_unstable();
    grabs.dedup();
    grabs
}

fn key_down(keys: &[u8; 32], code: Keycode) -> bool {
    keys[(code / 8) as usize] & (1 << (code % 8)) != 0
}

fn any_down(keys: &[u8; 32], codes: &HashMap<u32, Keycode>, symbols: &[u32]) -> bool {
    symbols
        .iter()
        .filter_map(|sym| codes.get(sym))
        .any(|code| key_down(keys, *code))
}

fn binding_pressed(
    binding: &HotkeyBinding,
    keys: &[u8; 32],
    codes: &HashMap<u32, Keycode>,
) -> bool {
    let ctrl_l = any_down(keys, codes, &[KEY_CONTROL_L]);
    let ctrl_r = any_down(keys, codes, &[KEY_CONTROL_R]);
    let alt_l = any_down(keys, codes, &[KEY_ALT_L]);
    let alt_r = any_down(keys, codes, &[KEY_ALT_R]);
    let shift_l = any_down(keys, codes, &[KEY_SHIFT_L]);
    let shift_r = any_down(keys, codes, &[KEY_SHIFT_R]);
    let super_l = any_down(keys, codes, &[KEY_SUPER_L]);
    let super_r = any_down(keys, codes, &[KEY_SUPER_R]);

    if binding.ctrl && !(ctrl_l || ctrl_r) {
        return false;
    }
    if binding.left_ctrl && !ctrl_l {
        return false;
    }
    if binding.right_ctrl && !ctrl_r {
        return false;
    }
    if binding.alt && !(alt_l || alt_r) {
        return false;
    }
    if binding.left_alt && !alt_l {
        return false;
    }
    if binding.right_alt && !alt_r {
        return false;
    }
    if binding.shift && !(shift_l || shift_r) {
        return false;
    }
    if binding.left_shift && !shift_l {
        return false;
    }
    if binding.right_shift && !shift_r {
        return false;
    }
    if binding.super_key && !(super_l || super_r) {
        return false;
    }
    if binding.left_super && !super_l {
        return false;
    }
    if binding.right_super && !super_r {
        return false;
    }

    if binding.key_tokens.is_empty() {
        return false;
    }
    binding.key_tokens.iter().all(|token| {
        token_keysym(token)
            .and_then(|sym| codes.get(&sym))
            .is_some_and(|code| key_down(keys, *code))
    })
}

fn apply_grabs(
    conn: &RustConnection,
    root: Window,
    wanted: &[(Keycode, u16)],
    current: &mut Vec<(Keycode, u16)>,
) {
    if *current == wanted {
        return;
    }
    for &(code, mask) in current.iter() {
        if let Ok(cookie) = conn.ungrab_key(code, root, xproto::ModMask::from(mask as u8)) {
            let _ = cookie.check();
        }
    }
    current.clear();
    for &(code, mask) in wanted {
        let modifiers = xproto::ModMask::from(mask as u8);
        match conn.grab_key(
            false,
            root,
            modifiers,
            code,
            GrabMode::ASYNC,
            GrabMode::ASYNC,
        ) {
            Ok(cookie) => {
                // BadAccess is normal when the window manager already owns
                // the same shortcut; just skip that combination.
                if let Err(err) = cookie.check() {
                    log::debug!("[Hotkeys] grab {code}/{mask:#x} failed: {err}");
                }
            }
            Err(err) => log::debug!("[Hotkeys] grab request {code}/{mask:#x} failed: {err}"),
        }
        current.push((code, mask));
    }
}

fn listener_loop(app: AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = x11rb::connect(None)?;
    let root = conn
        .setup()
        .roots
        .get(screen_num)
        .ok_or("X11 screen not available")?
        .root;
    let codes = keyboard_codes(&conn).ok_or("X11 keyboard mapping unavailable")?;

    // Passive grabs deliver events to the grabbing client; selecting the mask
    // on root also covers keys that arrive through normal propagation.
    conn.change_window_attributes(
        root,
        &x11rb::protocol::xproto::ChangeWindowAttributesAux::new()
            .event_mask(xproto::EventMask::KEY_PRESS | xproto::EventMask::KEY_RELEASE),
    )?
    .check()?;

    let mut grabbed: Vec<(Keycode, u16)> = Vec::new();
    let mut last_refresh = Instant::now() - Duration::from_secs(1);
    let mut previous_capture_active = false;
    let mut hotkey_was_pressed = false;
    let mut master_was_pressed = false;

    loop {
        let state = app.state::<crate::ClickerState>();
        let capture_active = state.hotkey_capture_active.load(Ordering::SeqCst)
            || state.click_point_pick_active.load(Ordering::SeqCst)
            || state.custom_stop_zone_pick_active.load(Ordering::SeqCst);
        let suppress_until = state.suppress_hotkey_until_ms.load(Ordering::SeqCst);
        let suppress_release = state.suppress_hotkey_until_release.load(Ordering::SeqCst);

        if capture_active != previous_capture_active
            || last_refresh.elapsed() >= Duration::from_millis(200)
        {
            // A passive grab delivers the key to this process instead of the
            // webview. While a capture field or picker is active, drop all
            // grabs so WebKitGTK receives every key, including the key that is
            // currently bound.
            let wanted = if capture_active {
                Vec::new()
            } else {
                let hotkey = state
                    .registered_hotkey
                    .lock()
                    .unwrap_or_else(poisoned_inner);
                let master = state.master_key.lock().unwrap_or_else(poisoned_inner);
                let bindings: Vec<&HotkeyBinding> = hotkey.iter().chain(master.iter()).collect();
                grab_set(&bindings, &codes)
            };
            apply_grabs(&conn, root, &wanted, &mut grabbed);
            previous_capture_active = capture_active;
            last_refresh = Instant::now();
        }

        let Some(event) = conn.poll_for_event()? else {
            std::thread::sleep(Duration::from_millis(15));
            continue;
        };
        if !matches!(event, Event::KeyPress(_) | Event::KeyRelease(_)) {
            continue;
        }

        let Ok(reply) = conn.query_keymap()?.reply() else {
            continue;
        };
        let keys = reply.keys;

        let hotkey_binding = state
            .registered_hotkey
            .lock()
            .unwrap_or_else(poisoned_inner)
            .clone();
        let master_binding = state
            .master_key
            .lock()
            .unwrap_or_else(poisoned_inner)
            .clone();
        let master_hold = state.master_hold_mode.load(Ordering::SeqCst);

        let hotkey_pressed = hotkey_binding
            .as_ref()
            .is_some_and(|b| binding_pressed(b, &keys, &codes));
        let master_pressed = master_binding
            .as_ref()
            .is_some_and(|b| binding_pressed(b, &keys, &codes));

        // Master switch: hold mode follows the key, toggle mode flips on the
        // press edge. This mirrors the upstream listener's semantics.
        let mut master_enabled = state.master_enabled.load(Ordering::SeqCst);
        if !master_hold && master_pressed && !master_was_pressed {
            master_enabled = !master_enabled;
            state.master_enabled.store(master_enabled, Ordering::SeqCst);
        }
        master_was_pressed = master_pressed;

        let master_allowed = match &master_binding {
            None => true,
            Some(_) => {
                if master_hold {
                    master_pressed
                } else {
                    master_enabled
                }
            }
        };
        if master_allowed != state.last_master_allowed.load(Ordering::SeqCst) {
            state.master_allowed.store(master_allowed, Ordering::SeqCst);
            state
                .last_master_allowed
                .store(master_allowed, Ordering::SeqCst);
            emit_status(&app);
        }
        if state.running.load(Ordering::SeqCst) && !master_allowed {
            let _ = stop_clicker_inner(&app, Some(String::from("Stopped by master switch")));
        }

        if capture_active {
            hotkey_was_pressed = hotkey_pressed;
            continue;
        }

        if suppress_release {
            if hotkey_pressed {
                hotkey_was_pressed = true;
                continue;
            }
            if hotkey_was_pressed {
                state
                    .suppress_hotkey_until_release
                    .store(false, Ordering::SeqCst);
                hotkey_was_pressed = false;
                continue;
            }
        }

        if suppress_until != 0 && now_epoch_ms() < suppress_until {
            hotkey_was_pressed = hotkey_pressed;
            continue;
        }

        if hotkey_pressed && !hotkey_was_pressed {
            if master_allowed {
                handle_hotkey_pressed(&app);
            }
        } else if !hotkey_pressed && hotkey_was_pressed {
            handle_hotkey_released(&app);
        }
        hotkey_was_pressed = hotkey_pressed;
    }
}

pub fn start_hotkey_listener(app: AppHandle) {
    std::thread::spawn(move || {
        if let Err(err) = listener_loop(app) {
            log::warn!("[Hotkeys] X11 listener stopped: {err}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::token_keysym;

    #[test]
    fn function_keys_map_to_x11_keysyms() {
        assert_eq!(token_keysym("f1"), Some(0xFFBE));
        assert_eq!(token_keysym("F12"), Some(0xFFBE + 11));
        assert_eq!(token_keysym("f24"), Some(0xFFBE + 23));
        assert_eq!(token_keysym("f25"), None);
    }
}
