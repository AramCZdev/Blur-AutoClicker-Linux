//! WebKitGTK repaint workaround for X11.
//!
//! After a clicker run starts or stops, an expose/hide cycle can leave the
//! main window painted with the GTK background colour (grey) instead of the
//! webview content. A one-pixel resize forces WebKitGTK to redraw the whole
//! surface.

use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager, PhysicalSize};

static REPAINT_LOCK: Mutex<()> = Mutex::new(());

pub fn repaint_main_window(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let _guard = REPAINT_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        let Ok(size) = window.inner_size() else {
            return;
        };
        if size.width == 0 || size.height == 0 {
            return;
        }

        // Ask WebKitGTK directly to redraw. A resize alone is not always
        // enough: after an expose/hide cycle WebKit can keep a stale, empty
        // backing surface even though the GTK window itself is mapped.
        let _ = window.with_webview(|webview| {
            use gtk::prelude::WidgetExt;
            webview.inner().queue_draw();
        });

        // Tauri window calls are marshalled to the main thread, so doing the
        // waits here does not block the UI event loop.
        let _ = window.set_size(PhysicalSize::new(size.width.saturating_add(1), size.height));
        thread::sleep(Duration::from_millis(30));
        let _ = window.with_webview(|webview| {
            use gtk::prelude::WidgetExt;
            webview.inner().queue_draw();
        });
        let _ = window.set_size(PhysicalSize::new(size.width, size.height));
    });
}
