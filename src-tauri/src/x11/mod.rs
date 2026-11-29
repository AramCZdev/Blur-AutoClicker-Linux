//! Shared X11 connection used by the Linux input backend.
//!
//! The connection is initialized lazily so unit tests and headless processes can
//! still start without a DISPLAY. XTest is checked during initialization rather
//! than letting the first click fail with an opaque protocol error.

use std::sync::OnceLock;

use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::Window;
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

pub struct X11Connection {
    pub connection: RustConnection,
    pub root: Window,
}

static CONNECTION: OnceLock<Option<X11Connection>> = OnceLock::new();

/// Returns the shared X11 connection, or None when no usable X11/XWayland
/// display is available or the server does not provide the XTest extension.
pub fn get() -> Option<&'static X11Connection> {
    CONNECTION
        .get_or_init(|| {
            let (connection, screen_num) = x11rb::connect(None).ok()?;
            let root = connection.setup().roots.get(screen_num)?.root;

            // Confirm XTest exists before exposing this connection to callers.
            connection.xtest_get_version(2, 2).ok()?.reply().ok()?;

            Some(X11Connection { connection, root })
        })
        .as_ref()
}

/// Apply an X11 input shape to a window. An empty input region makes the
/// window click-through without relying on tao's Linux implementation, which
/// unwraps the GDK window and panics when it is not realized yet.
pub fn set_input_shape(window_id: u32, click_through: bool) -> bool {
    use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
    use x11rb::protocol::xproto::{ClipOrdering, Rectangle};

    let Some(server) = get() else {
        return false;
    };

    let cookie = if click_through {
        server.connection.shape_rectangles(
            SO::SET,
            SK::INPUT,
            ClipOrdering::UNSORTED,
            window_id,
            0,
            0,
            &[] as &[Rectangle],
        )
    } else {
        // Resetting the input shape to no mask restores the normal,
        // rectangular window shape.
        server
            .connection
            .shape_mask(SO::SET, SK::INPUT, window_id, 0, 0, 0u32)
    };

    match cookie {
        Ok(cookie) => {
            if let Err(error) = cookie.check() {
                log::warn!("[X11] Failed to set window input shape: {error}");
                return false;
            }
        }
        Err(error) => {
            log::warn!("[X11] Failed to queue window input shape: {error}");
            return false;
        }
    }

    server.connection.flush().is_ok()
}

/// Queue XTest events and flush them as one batch. XTest uses device id 0 for
/// the core pointer and NONE to target the pointer's current root window.
pub fn send_events(events: &[(u8, u8, i16, i16)]) -> bool {
    use x11rb::{CURRENT_TIME, NONE};

    let Some(server) = get() else {
        return false;
    };

    for &(event_type, detail, x, y) in events {
        if server
            .connection
            .xtest_fake_input(event_type, detail, CURRENT_TIME, NONE, x, y, 0)
            .is_err()
        {
            return false;
        }
    }

    server.connection.flush().is_ok()
}
