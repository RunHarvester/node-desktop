//! Window size limits. GPUI fixes one minimum at creation, so on Windows the frame answers `WM_GETMINMAXINFO` with a
//! per-mode minimum and maximum and the edge stops while the owner drags it; elsewhere the view narrows an oversized
//! compact window back.

use gpui::{Pixels, Size, Window};

#[cfg(windows)]
mod platform {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    use gpui::{Pixels, Size, Window};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    const WM_GETMINMAXINFO: u32 = 0x0024;
    const WM_NCHITTEST: u32 = 0x0084;
    const WM_SYSCOMMAND: u32 = 0x0112;
    const SC_MAXIMIZE: usize = 0xF030;
    const HTCLIENT: isize = 1;
    const HTLEFT: isize = 10;
    const HTBOTTOMRIGHT: isize = 17;
    const SUBCLASS_ID: usize = 0x5248_4D58;
    const BASE_DPI: f32 = 96.;

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct MinMaxInfo {
        reserved: Point,
        max_size: Point,
        max_position: Point,
        min_track_size: Point,
        max_track_size: Point,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    type SubclassProc = unsafe extern "system" fn(isize, u32, usize, isize, usize, usize) -> isize;

    #[link(name = "comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(hwnd: isize, proc: SubclassProc, id: usize, data: usize) -> i32;
        fn DefSubclassProc(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> isize;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetDpiForWindow(hwnd: isize) -> u32;
        fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
        fn GetClientRect(hwnd: isize, rect: *mut Rect) -> i32;
    }

    // One main window per process, so the limit lives in statics rather than behind the subclass data pointer.
    static MAX_WIDTH: AtomicU32 = AtomicU32::new(0);
    static MAX_HEIGHT: AtomicU32 = AtomicU32::new(0);
    static MIN_WIDTH: AtomicU32 = AtomicU32::new(0);
    static MIN_HEIGHT: AtomicU32 = AtomicU32::new(0);
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    static LOCKED: AtomicBool = AtomicBool::new(false);

    unsafe extern "system" fn limit_proc(
        hwnd: isize,
        message: u32,
        wparam: usize,
        lparam: isize,
        _id: usize,
        _data: usize,
    ) -> isize {
        let locked = LOCKED.load(Ordering::Relaxed);

        // A locked window cannot be maximised (button, title-bar double click, Win+Up).
        if locked && message == WM_SYSCOMMAND && (wparam & 0xFFF0) == SC_MAXIMIZE {
            return 0;
        }

        // SAFETY: forwards the message unchanged to the next procedure in the chain (GPUI's, which sets the minimum).
        let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };

        // A locked window has no sizing edges: no resize cursor, nothing to grab.
        if locked && message == WM_NCHITTEST && (HTLEFT..=HTBOTTOMRIGHT).contains(&result) {
            return HTCLIENT;
        }

        if message == WM_GETMINMAXINFO && lparam != 0 {
            // SAFETY: Windows passes a valid MINMAXINFO for this message, and the window rects are read on its thread.
            unsafe { apply_limit(hwnd, &mut *(lparam as *mut MinMaxInfo)) };
        }

        result
    }

    unsafe fn apply_limit(hwnd: isize, info: &mut MinMaxInfo) {
        let load = |value: &AtomicU32| f32::from_bits(value.load(Ordering::Relaxed));
        let (width, height) = (load(&MAX_WIDTH), load(&MAX_HEIGHT));
        let (min_width, min_height) = (load(&MIN_WIDTH), load(&MIN_HEIGHT));

        if (width <= 0. || height <= 0.) && (min_width <= 0. || min_height <= 0.) {
            return;
        }

        let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / BASE_DPI;
        let (mut frame, mut client) = (Rect::default(), Rect::default());

        unsafe {
            GetWindowRect(hwnd, &mut frame);
            GetClientRect(hwnd, &mut client);
        }

        let border_x = (frame.right - frame.left) - (client.right - client.left);
        let border_y = (frame.bottom - frame.top) - (client.bottom - client.top);

        if min_width > 0. && min_height > 0. {
            info.min_track_size = Point {
                x: (min_width * scale).round() as i32 + border_x,
                y: (min_height * scale).round() as i32 + border_y,
            };
        }

        if width <= 0. || height <= 0. {
            return;
        }

        let max = Point {
            x: (width * scale).round() as i32 + border_x,
            y: (height * scale).round() as i32 + border_y,
        };

        if LOCKED.load(Ordering::Relaxed) {
            info.min_track_size = Point { x: max.x, y: max.y };
        }

        info.max_track_size = Point { x: max.x, y: max.y };
        info.max_size = max;
    }

    pub fn set_min(min: Option<Size<Pixels>>) {
        let (width, height) = min.map_or((0., 0.), |min| (f32::from(min.width), f32::from(min.height)));

        MIN_WIDTH.store(width.to_bits(), Ordering::Relaxed);
        MIN_HEIGHT.store(height.to_bits(), Ordering::Relaxed);
    }

    pub fn set_max(window: &Window, max: Option<Size<Pixels>>, locked: bool) {
        let (width, height) = max.map_or((0., 0.), |max| (f32::from(max.width), f32::from(max.height)));

        MAX_WIDTH.store(width.to_bits(), Ordering::Relaxed);
        MAX_HEIGHT.store(height.to_bits(), Ordering::Relaxed);
        LOCKED.store(locked && max.is_some(), Ordering::Relaxed);

        if INSTALLED.load(Ordering::Relaxed) {
            return;
        }

        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };

        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            // SAFETY: the handle belongs to a live GPUI window owned by this thread; the procedure is 'static.
            let installed = unsafe { SetWindowSubclass(win32.hwnd.get(), limit_proc, SUBCLASS_ID, 0) } != 0;

            INSTALLED.store(installed, Ordering::Relaxed);
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use gpui::{Pixels, Size, Window};

    // shortcut: no hard maximum outside Windows, the view snaps the compact width back; upgrade if GPUI gains one.
    pub fn set_max(_window: &Window, _max: Option<Size<Pixels>>, _locked: bool) {}

    // shortcut: outside Windows the window keeps GPUI's creation minimum; upgrade if GPUI gains a runtime minimum.
    pub fn set_min(_min: Option<Size<Pixels>>) {}
}

/// Stops the window edge at `max` (logical pixels), or lifts the limit with `None`; a smaller window is left as it is.
/// With `locked` the window is pinned to exactly `max`: no resizing, no maximising (Windows only).
pub fn set_max(window: &Window, max: Option<Size<Pixels>>, locked: bool) {
    platform::set_max(window, max, locked);
}

/// Stops the window edge from going below `min` (logical pixels), or falls back to GPUI's minimum with `None`. Takes
/// effect once [`set_max`] has hooked the window; a locked window ignores it.
pub fn set_min(min: Option<Size<Pixels>>) {
    platform::set_min(min);
}
