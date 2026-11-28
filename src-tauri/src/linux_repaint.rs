//! WebKitGTK focus/repaint workaround for X11.
//!
//! After a run toggle, a tray hide/show or an app switch, WebKitGTK can leave
//! the webview widget unfocused and painted with a stale/empty surface. Queue a
//! GTK redraw and explicitly grab focus on the webview widget instead of
//! resizing the window, which only produced more focus churn.

use tauri::{AppHandle, Manager};

pub fn repaint_main_window(app: &AppHandle) {
    refresh_main_webview(app, false);
}

pub fn focus_main_webview(app: &AppHandle) {
    refresh_main_webview(app, true);
}

pub fn refresh_main_webview(app: &AppHandle, grab_focus: bool) {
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
