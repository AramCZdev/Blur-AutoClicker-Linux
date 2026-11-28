use std::sync::atomic::{AtomicBool, Ordering};

use super::cycle::{execute_click_cycle, ClickCycleKind, ClickCyclePlan};
use super::worker::{sleep_interruptible, RunControl};
use super::SendResult;

#[cfg(target_os = "windows")]
use super::AUTOCLICKER_EXTRA_INFO;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC_EX, VK_CAPITAL,
    VK_SHIFT,
};

#[cfg(not(target_os = "windows"))]
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT};

#[cfg(target_os = "windows")]
const SHIFT_VK: u16 = VK_SHIFT as u16;
#[cfg(not(target_os = "windows"))]
const SHIFT_VK: u16 = 0x10;

#[cfg(target_os = "windows")]
const KEY_UP_FLAG: u32 = KEYEVENTF_KEYUP;
#[cfg(not(target_os = "windows"))]
const KEY_UP_FLAG: u32 = 0x0002;

#[cfg(target_os = "windows")]
#[inline]
fn vk_to_scan(vk: u16) -> (u16, bool) {
    // MAPVK_VK_TO_VSC_EX returns the scan code in the low byte and, for
    // extended keys (arrows, Ins/Del/Home/End/PgUp/PgDn, numpad Enter, etc.),
    // a 0xE0/0xE1 prefix byte in the high byte. A non-zero high byte means
    // KEYEVENTF_EXTENDEDKEY must be set so apps that key off the extended
    // bit (or use raw input) see the correct key.
    let raw = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC_EX) };
    ((raw & 0xFF) as u16, (raw >> 8) != 0)
}

#[cfg(target_os = "windows")]
#[inline]
fn make_keyboard_input_with_scan(scan: u16, extended: bool, flags: u32) -> INPUT {
    let ext_flag = if extended { KEYEVENTF_EXTENDEDKEY } else { 0 };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: windows_sys::Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: scan,
                dwFlags: flags | KEYEVENTF_SCANCODE | ext_flag,
                time: 0,
                dwExtraInfo: AUTOCLICKER_EXTRA_INFO,
            },
        },
    }
}

#[cfg(target_os = "windows")]
#[inline]
pub fn make_keyboard_input(vk: u16, flags: u32) -> INPUT {
    let (scan, extended) = vk_to_scan(vk);
    make_keyboard_input_with_scan(scan, extended, flags)
}

#[cfg(target_os = "windows")]
#[inline]
pub fn send_key_event(vk: u16, flags: u32) -> bool {
    let input = make_keyboard_input(vk, flags);
    let sent = unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) };
    if sent == 1 && flags & KEY_UP_FLAG != 0 {
        crate::hotkeys::note_injected_key(vk as i32);
    }
    sent == 1
}

/// Translate the Win32-style virtual key persisted in settings to an X11
/// keysym. The values match the token parser in `hotkeys.rs`; keeping the
/// stored value as a VK preserves hotkey conflict checks across platforms.
#[cfg(not(target_os = "windows"))]
fn vk_to_keysym(vk: u16) -> Option<u32> {
    Some(match vk {
        0x08 => 0xFF08, // Backspace
        0x09 => 0xFF09, // Tab
        0x0D => 0xFF0D, // Enter
        0x13 => 0xFF13, // Pause
        0x10 => 0xFFE1, // Shift
        0x14 => 0xFFE5, // Caps Lock
        0x1B => 0xFF1B, // Escape
        0x20 => 0x20,
        0x21 => 0xFF55, // Page Up
        0x22 => 0xFF56, // Page Down
        0x24 => 0xFF50, // Home
        0x25 => 0xFF51, // Left
        0x26 => 0xFF52, // Up
        0x27 => 0xFF53, // Right
        0x28 => 0xFF54, // Down
        0x2C => 0xFF61, // Print Screen
        0x2D => 0xFF63, // Insert
        0x2E => 0xFFFF, // Delete
        0x30..=0x39 => vk as u32,
        0x41..=0x5A => vk as u32 + 0x20,
        0x5B => 0xFFEB, // Left Super
        0x5C => 0xFFEC, // Right Super
        0x5D => 0xFF67, // Menu
        0x60..=0x69 => 0xFFB0 + (vk - 0x60) as u32,
        0x6A => 0xFFAA,                             // Numpad Multiply
        0x6B => 0xFFAB,                             // Numpad Add
        0x6D => 0xFFAD,                             // Numpad Subtract
        0x6E => 0xFFAE,                             // Numpad Decimal
        0x6F => 0xFFAF,                             // Numpad Divide
        0x70..=0x87 => 0xFFBE + (vk - 0x70) as u32, // F1..F24
        0x90 => 0xFFB7,                             // Num Lock
        0x91 => 0xFF14,                             // Scroll Lock
        0xA0 => 0xFFE1,                             // Left Shift
        0xA1 => 0xFFE2,                             // Right Shift
        0xA2 => 0xFFE3,                             // Left Control
        0xA3 => 0xFFE4,                             // Right Control
        0xA4 => 0xFFE9,                             // Left Alt
        0xA5 => 0xFFEA,                             // Right Alt
        0xBA => 0x3B,                               // ;
        0xBB => 0x3D,                               // =
        0xBC => 0x2C,                               // ,
        0xBD => 0x2D,                               // -
        0xBE => 0x2E,                               // .
        0xBF => 0x2F,                               // /
        0xC0 => 0x60,                               // `
        0xDB => 0x5B,                               // [
        0xDC => 0x5C,                               // \
        0xDD => 0x5D,                               // ]
        0xDE => 0x27,                               // '
        0xE2 => 0x5C,                               // Intl backslash
        _ => return None,
    })
}

#[cfg(not(target_os = "windows"))]
fn keycode_for_vk(vk: u16) -> Option<u8> {
    let keysym = vk_to_keysym(vk)?;
    crate::hotkeys_linux::keycode_for_keysym(keysym)
}

#[cfg(not(target_os = "windows"))]
#[inline]
fn send_x11_key(keycode: u8, press: bool) -> bool {
    let event_type = if press {
        KEY_PRESS_EVENT
    } else {
        KEY_RELEASE_EVENT
    };
    crate::x11::send_events(&[(event_type, keycode, 0, 0)])
}

#[cfg(not(target_os = "windows"))]
#[inline]
pub fn send_key_event(vk: u16, flags: u32) -> bool {
    let Some(keycode) = keycode_for_vk(vk) else {
        return false;
    };
    let sent = send_x11_key(keycode, flags & KEY_UP_FLAG == 0);
    if sent && flags & KEY_UP_FLAG != 0 {
        crate::hotkeys::note_injected_key(vk as i32);
    }
    sent
}

pub fn is_alphabetic_vk(vk: u16) -> bool {
    (b'A' as u16..=b'Z' as u16).contains(&vk)
}

#[cfg(target_os = "windows")]
fn caps_lock_enabled() -> bool {
    unsafe { (GetKeyState(VK_CAPITAL as i32) & 1) != 0 }
}

#[cfg(not(target_os = "windows"))]
fn caps_lock_enabled() -> bool {
    // QueryKeymap reports which keys are physically held, not whether Caps
    // Lock is latched. X11 exposes the toggle state in the keyboard LEDs.
    const CAPS_LOCK_LED: u32 = 1 << 0;

    let Some(server) = crate::x11::get() else {
        return false;
    };
    let Ok(cookie) = server.connection.get_keyboard_control() else {
        return false;
    };
    let Ok(reply) = cookie.reply() else {
        return false;
    };
    reply.led_mask & CAPS_LOCK_LED != 0
}

fn should_hold_shift_for_case(vk: u16, uppercase: bool) -> bool {
    shift_needed_for_case(vk, uppercase, caps_lock_enabled())
}

fn shift_needed_for_case(vk: u16, uppercase: bool, caps_lock_on: bool) -> bool {
    is_alphabetic_vk(vk) && (caps_lock_on != uppercase)
}

#[cfg(target_os = "windows")]
fn push_key_press(inputs: &mut Vec<INPUT>, vk: u16, use_shift: bool) {
    if use_shift {
        inputs.push(make_keyboard_input(SHIFT_VK, 0));
    }

    inputs.push(make_keyboard_input(vk, 0));
    inputs.push(make_keyboard_input(vk, KEY_UP_FLAG));

    if use_shift {
        inputs.push(make_keyboard_input(SHIFT_VK, KEY_UP_FLAG));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KeyDown {
    pub use_shift: bool,
    pub shift_down: bool,
    pub key_down: bool,
}

impl KeyDown {
    pub(crate) fn accepted(self) -> bool {
        self.key_down
    }

    pub(crate) fn held(self) -> bool {
        self.shift_down || self.key_down
    }

    pub(crate) fn latch(&mut self, press: KeyDown) {
        if press.shift_down {
            self.use_shift = press.use_shift;
        }
        self.shift_down |= press.shift_down;
        self.key_down |= press.key_down;
    }
}

pub(crate) fn send_key_down(vk: u16, uppercase: bool) -> KeyDown {
    let use_shift = should_hold_shift_for_case(vk, uppercase);
    if use_shift && !send_key_event(SHIFT_VK, 0) {
        return KeyDown {
            use_shift,
            shift_down: false,
            key_down: false,
        };
    }
    KeyDown {
        use_shift,
        shift_down: use_shift,
        key_down: send_key_event(vk, 0),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct KeyUpPlan {
    key: bool,
    shift: bool,
}

fn key_up_plan(down: KeyDown) -> KeyUpPlan {
    KeyUpPlan {
        key: down.key_down,
        shift: down.use_shift && down.shift_down,
    }
}

pub(crate) fn send_key_up(vk: u16, down: KeyDown) -> bool {
    let plan = key_up_plan(down);
    let key_ok = !plan.key || send_key_event(vk, KEY_UP_FLAG);
    let shift_ok = !plan.shift || send_key_event(SHIFT_VK, KEY_UP_FLAG);
    key_ok && shift_ok
}

pub(crate) fn after_release(down: KeyDown, released: bool) -> KeyDown {
    if released {
        KeyDown::default()
    } else {
        down
    }
}

static PARTIAL_KEYBOARD_INSERT_WARNED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
pub fn send_key_batch(vk: u16, n: usize, uppercase: bool) -> bool {
    let use_shift = should_hold_shift_for_case(vk, uppercase);
    let inputs_per_press = if use_shift { 4 } else { 2 };
    let mut inputs: Vec<INPUT> = Vec::with_capacity(n * inputs_per_press);
    for _ in 0..n {
        push_key_press(&mut inputs, vk, use_shift);
    }
    debug_assert_eq!(inputs.len(), n * inputs_per_press);
    let expected = inputs.len() as u32;
    let sent = unsafe {
        SendInput(
            expected,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    let accepted = sent == expected;
    if sent > 0 {
        crate::hotkeys::note_injected_key(vk as i32);
        if use_shift {
            crate::hotkeys::note_injected_key(SHIFT_VK as i32);
        }
    }
    if accepted {
        PARTIAL_KEYBOARD_INSERT_WARNED.store(false, Ordering::Relaxed);
    } else if !PARTIAL_KEYBOARD_INSERT_WARNED.swap(true, Ordering::Relaxed) {
        log::warn!("[engine] Windows accepted {sent} of {expected} keyboard input events");
    }
    accepted
}

#[cfg(not(target_os = "windows"))]
pub fn send_key_batch(vk: u16, n: usize, uppercase: bool) -> bool {
    let use_shift = should_hold_shift_for_case(vk, uppercase);
    let (Some(key), Some(shift)) = (
        keycode_for_vk(vk),
        use_shift.then(|| keycode_for_vk(SHIFT_VK)).flatten(),
    ) else {
        return false;
    };

    let events_per_press = if use_shift { 4 } else { 2 };
    let mut events: Vec<(u8, u8, i16, i16)> = Vec::with_capacity(n * events_per_press);
    for _ in 0..n {
        if use_shift {
            events.push((KEY_PRESS_EVENT, shift, 0, 0));
        }
        events.push((KEY_PRESS_EVENT, key, 0, 0));
        events.push((KEY_RELEASE_EVENT, key, 0, 0));
        if use_shift {
            events.push((KEY_RELEASE_EVENT, shift, 0, 0));
        }
    }

    let accepted = crate::x11::send_events(&events);
    if accepted {
        crate::hotkeys::note_injected_key(vk as i32);
        if use_shift {
            crate::hotkeys::note_injected_key(SHIFT_VK as i32);
        }
        PARTIAL_KEYBOARD_INSERT_WARNED.store(false, Ordering::Relaxed);
    } else if !PARTIAL_KEYBOARD_INSERT_WARNED.swap(true, Ordering::Relaxed) {
        log::warn!("[engine] X11 rejected a keyboard batch ({n} presses)");
    }
    accepted
}

fn batch_residual(vk: u16, uppercase: bool) -> KeyDown {
    let use_shift = should_hold_shift_for_case(vk, uppercase);
    KeyDown {
        use_shift,
        shift_down: use_shift,
        key_down: true,
    }
}

pub fn send_key_presses(
    vk: u16,
    count: usize,
    uppercase: bool,
    plan: ClickCyclePlan,
    control: &RunControl,
    should_abort: &dyn Fn() -> bool,
) -> SendResult {
    let (result, residual) =
        send_key_presses_inner(vk, count, uppercase, plan, control, should_abort);
    if result.is_blocked() && residual.held() {
        let _ = send_key_up(vk, residual);
    }
    result
}

fn send_key_presses_inner(
    vk: u16,
    count: usize,
    uppercase: bool,
    plan: ClickCyclePlan,
    control: &RunControl,
    should_abort: &dyn Fn() -> bool,
) -> (SendResult, KeyDown) {
    if count == 0 {
        return (SendResult::Sent, KeyDown::default());
    }

    if should_abort() {
        return (SendResult::Sent, KeyDown::default());
    }

    if plan.kind == ClickCycleKind::Single && plan.first_hold_ms == 0 {
        let residual = batch_residual(vk, uppercase);
        if count > 1 {
            return (batch_result(send_key_batch(vk, count, uppercase)), residual);
        }
        if !control.is_active() {
            return (SendResult::Sent, KeyDown::default());
        }
        return (batch_result(send_key_batch(vk, count, uppercase)), residual);
    }

    let blocked = std::cell::Cell::new(false);
    let down = std::cell::Cell::new(KeyDown::default());
    let is_active = || control.is_active() && !should_abort();
    let mut sleep_for = |duration| sleep_interruptible(duration, control, should_abort);

    for _ in 0..count {
        if should_abort() {
            break;
        }
        let mut press = || {
            let press = send_key_down(vk, uppercase);
            let mut held = down.get();
            held.latch(press);
            down.set(held);
            if !press.accepted() {
                blocked.set(true);
            }
        };
        let mut release = || {
            let held = down.get();
            if !held.held() {
                return;
            }
            let released = send_key_up(vk, held);
            down.set(after_release(held, released));
            if !released {
                blocked.set(true);
            }
        };
        if !execute_click_cycle(plan, &mut press, &mut release, &mut sleep_for, &is_active) {
            break;
        }
    }

    let result = if blocked.get() {
        SendResult::Blocked
    } else {
        SendResult::Sent
    };
    (result, down.get())
}

#[inline]
fn batch_result(sent: bool) -> SendResult {
    if sent {
        SendResult::Sent
    } else {
        SendResult::Blocked
    }
}

#[cfg(test)]
mod tests {
    use super::{after_release, key_up_plan, shift_needed_for_case, KeyDown, KeyUpPlan};

    fn down(use_shift: bool, shift_down: bool, key_down: bool) -> KeyDown {
        KeyDown {
            use_shift,
            shift_down,
            key_down,
        }
    }

    #[test]
    fn a_partial_press_still_releases_the_shift_it_pressed() {
        let partial = down(true, true, false);

        assert!(!partial.accepted());
        assert!(partial.held());
        assert_eq!(
            key_up_plan(partial),
            KeyUpPlan {
                key: false,
                shift: true
            }
        );
    }

    #[test]
    fn a_rejected_shift_press_leaves_nothing_to_release() {
        let rejected = down(true, false, false);

        assert!(!rejected.held());
        assert_eq!(
            key_up_plan(rejected),
            KeyUpPlan {
                key: false,
                shift: false
            }
        );
    }

    #[test]
    fn a_failed_repeat_press_keeps_the_earlier_press_releasable() {
        let mut held = KeyDown::default();
        held.latch(down(true, true, true));
        held.latch(down(true, false, false));

        assert_eq!(
            key_up_plan(held),
            KeyUpPlan {
                key: true,
                shift: true
            }
        );
    }

    #[test]
    fn a_failed_release_keeps_the_key_latched_for_a_retry() {
        let held = down(true, true, true);

        assert_eq!(after_release(held, false), held);
        assert_eq!(after_release(held, true), KeyDown::default());
    }

    #[test]
    fn a_blocked_batch_reports_the_press_it_must_release() {
        let residual = super::batch_residual(b'A' as u16, true);

        assert!(residual.held());
        assert!(key_up_plan(residual).key);
    }

    #[test]
    fn release_uses_the_shift_state_captured_at_press_time() {
        let vk = b'A' as u16;
        let mut held = KeyDown::default();
        held.latch(down(shift_needed_for_case(vk, true, false), true, true));

        assert!(!shift_needed_for_case(vk, true, true));
        assert_eq!(
            key_up_plan(held),
            KeyUpPlan {
                key: true,
                shift: true
            }
        );
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn vk_maps_to_expected_x11_keysyms() {
        assert_eq!(super::vk_to_keysym(b'A' as u16), Some(b'a' as u32));
        assert_eq!(super::vk_to_keysym(b'1' as u16), Some(b'1' as u32));
        assert_eq!(super::vk_to_keysym(0x6B), Some(0xFFAB)); // Numpad Add
        assert_eq!(super::vk_to_keysym(0x70), Some(0xFFBE)); // F1
        assert_eq!(super::vk_to_keysym(0x87), Some(0xFFD5)); // F24
        assert_eq!(super::vk_to_keysym(0x99), None);
    }
}
