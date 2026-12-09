//! WebKitGTK recovery helpers for X11.
//!
//! WebKitGTK on some X11 drivers keeps a stale or empty webview surface after
//! a run toggle, a tray hide/show or an app switch, and can stop processing
//! input. Repainting and grabbing GTK focus fixes the mild cases; an explicit
//! tray/Show recovery reloads the page when a stale surface cannot be cleared.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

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

/// Called on `WindowEvent::Resized`. WebKitGTK can keep the previous surface
/// for a frame after the X11 window shrinks, which shows up as an unpainted
/// (black) strip until something else forces a redraw. Queue a draw now and
/// once more after the surface has settled.
pub fn resize_main_webview(app: &AppHandle) {
    refresh_main_webview(app, false);

    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.with_webview(|webview| {
        use gtk::prelude::WidgetExt;

        let webview = webview.inner();
        gtk::glib::timeout_add_local_once(Duration::from_millis(30), move || {
            webview.queue_resize();
            webview.queue_draw();
        });
    });
}

/// Called when the window is restored from the tray or explicitly focused by
/// a frontend command. Always reload: at this point the user expects a clean
/// window, and a stale WebKit surface cannot be detected reliably.
pub fn restore_main_webview(app: &AppHandle) {
    refresh_main_webview(app, true);
    reload_main_webview(app);
}

/// Called on `WindowEvent::Focused(true)`. Only repaint and grab focus: a
/// reload here resets React state and looks like a UI crash to the user, so
/// page reloads are reserved for explicit tray/Show recovery.
pub fn focus_main_webview(app: &AppHandle) {
    if !crate::webview_guard::frontend_is_ready() {
        return;
    }

    refresh_main_webview(app, true);
}

pub fn reload_main_webview(app: &AppHandle) {
    let now = now_ms();
    let cooldown = RELOAD_COOLDOWN.as_millis() as u64;
    let mut previous = LAST_RELOAD_MS.load(Ordering::SeqCst);
    loop {
        if previous != 0 && now.saturating_sub(previous) < cooldown {
            return;
        }
        match LAST_RELOAD_MS.compare_exchange(previous, now, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => break,
            Err(current) => previous = current,
        }
    }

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
