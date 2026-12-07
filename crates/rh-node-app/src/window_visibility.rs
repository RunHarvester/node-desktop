//! Hide to tray and back. GPUI quits when its last window closes and has no "hide window" call, so on Windows
//! the window is hidden with `ShowWindow`; on macOS the whole app is hidden (`cx.hide()`, the node keeps running and
//! the Dock icon brings the window back); elsewhere it is minimised.

use gpui::{App, Window};

#[cfg(windows)]
mod platform {
    use gpui::{App, Window};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn ShowWindow(hwnd: isize, command: i32) -> i32;
        fn IsIconic(hwnd: isize) -> i32;
        fn IsZoomed(hwnd: isize) -> i32;
    }

    fn hwnd(window: &Window) -> Option<isize> {
        let handle = HasWindowHandle::window_handle(window).ok()?;

        match handle.as_raw() {
            RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
            _ => None,
        }
    }

    fn show_window(window: &Window, command: i32) -> bool {
        let Some(hwnd) = hwnd(window) else {
            return false;
        };

        // SAFETY: the handle belongs to a live GPUI window owned by this thread.
        unsafe { ShowWindow(hwnd, command) };
        true
    }

    pub fn is_minimized(window: &Window) -> bool {
        // SAFETY: as above; IsIconic only reads window state.
        hwnd(window).is_some_and(|hwnd| unsafe { IsIconic(hwnd) } != 0)
    }

    pub fn unmaximize(window: &mut Window) {
        // SAFETY: as above; IsZoomed only reads window state.
        if hwnd(window).is_some_and(|hwnd| unsafe { IsZoomed(hwnd) } != 0) {
            show_window(window, SW_RESTORE);
        }
    }

    pub fn hide(window: &mut Window, _cx: &mut App) {
        if !show_window(window, SW_HIDE) {
            window.minimize_window();
        }
    }

    pub fn show(window: &mut Window, _cx: &mut App) {
        // SW_SHOW does not bring back a minimised window.
        show_window(window, if is_minimized(window) { SW_RESTORE } else { SW_SHOW });
        window.activate_window();
    }
}

#[cfg(not(windows))]
mod platform {
    use gpui::{App, Window};

    // shortcut: minimises instead of hiding on Linux; upgrade when GPUI gains a hide-window call.
    pub fn hide(window: &mut Window, cx: &mut App) {
        if cfg!(target_os = "macos") {
            cx.hide();
        } else {
            window.minimize_window();
        }
    }

    /// A hidden macOS app is shown again by activating it.
    pub fn show(window: &mut Window, cx: &mut App) {
        if cfg!(target_os = "macos") {
            cx.activate(true);
        }

        window.activate_window();
    }

    pub fn is_minimized(_window: &Window) -> bool {
        false
    }

    pub fn unmaximize(window: &mut Window) {
        if window.is_maximized() {
            window.zoom_window();
        }
    }
}

pub fn hide(window: &mut Window, cx: &mut App) {
    platform::hide(window, cx);
}

pub fn show(window: &mut Window, cx: &mut App) {
    platform::show(window, cx);
}

/// Leaves the maximised state at once, so a following resize applies to a normal window.
pub fn unmaximize(window: &mut Window) {
    platform::unmaximize(window);
}

/// Minimised windows draw nothing, so continuous animations pause.
pub fn is_minimized(window: &Window) -> bool {
    platform::is_minimized(window)
}
