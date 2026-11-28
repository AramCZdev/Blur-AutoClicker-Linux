//! WebKitGTK recovery helpers for X11.
//!
//! WebKitGTK on some X11 drivers keeps a stale or empty webview surface after
//! a run toggle, a tray hide/show or an app switch, and can stop processing
//! input. Repainting and grabbing GTK focus fixes the mild cases; when the
//! renderer is actually wedged (heartbeat stops) or the window is restored,
//! reloading the page is the only reliable recovery.

use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

static LAST_FOCUS_MS: AtomicU64 = AtomicU64::new(0);
static LAST_RELOAD_MS: AtomicU64 = AtomicU64::new(0);
const RELOAD_COOLDOWN: Duration = Duration::from_secs(5);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn repaint_main_window(app: &AppHandle) {
    refresh_main_webview(app, false);
}

/// Called when the window is restored from the tray or explicitly focused by
/// a frontend command. Always reload: at this point the user expects a clean
/// window, and a stale WebKit surface cannot be detected reliably.
pub fn restore_main_webview(app: &AppHandle) {
    refresh_main_webview(app, true);
    reload_main_webview(app);
}

/// Called on `WindowEvent::Focused(true)`. Only reload when focus genuinely
/// returned after being away for a while (Alt-Tab/app switch), not on every
/// incidental focus notification.
pub fn focus_main_webview(app: &AppHandle) {
    if !crate::webview_guard::frontend_is_ready() {
        return;
    }

    let now = now_ms();
    let previous = LAST_FOCUS_MS.swap(now, Ordering::SeqCst);
    refresh_main_webview(app, true);
    if previous != 0 && now.saturating_sub(previous) >= 1_000 {
        reload_main_webview(app);
    }
}

pub fn reload_main_webview(app: &AppHandle) {
    let now = now_ms();
    let previous = LAST_RELOAD_MS.load(Ordering::SeqCst);
    if previous != 0 && now.saturating_sub(previous) < RELOAD_COOLDOWN.as_millis() as u64 {
        return;
    }
    LAST_RELOAD_MS.store(now, Ordering::SeqCst);

    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    log::warn!("[LinuxRepaint] Reloading main webview to recover WebKitGTK");
    let _ = window.reload();
}

fn refresh_main_webview(app: &AppHandle, grab_focus: bool) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let _ = window.with_webview(move |webview| {
        use gtk::prelude::WidgetExt;

        let webview = webview.inner();
        webview.queue_resize();
        webview.queue_draw();
        if grab_focus {
            webview.grab_focus();
        }
    });
}

/// If the renderer stops long enough to miss several 5-second heartbeats while
/// the window is visible, reload the page to bring the interface back.
pub fn spawn_recovery_watchdog(app: &AppHandle) {
    let app = app.clone();
    thread::Builder::new()
        .name("webkit-recovery".into())
        .spawn(move || loop {
            thread::sleep(Duration::from_secs(2));

            let Some(window) = app.get_webview_window("main") else {
                continue;
            };
            if !window.is_visible().unwrap_or(false) {
                continue;
            }
            if !crate::webview_guard::frontend_is_ready() {
                continue;
            }
            if crate::webview_guard::heartbeat_stale_for(Duration::from_secs(12)) {
                log::warn!("[LinuxRepaint] Frontend heartbeat stale; reloading webview");
                reload_main_webview(&app);
            }
        })
        .ok();
}
