//! GPUI views. All text comes from `strings`, all colours and sizes from `theme`.

mod access_tab;
mod actions;
mod activity_tab;
mod app;
mod chart;
mod content;
mod controls;
mod debug_overlay;
mod decor;
mod left_pane;
mod limits_tab;
mod motion;
mod onboarding;
mod orb;
mod overlays;
mod sidebar;
mod slider;
mod text_input;
mod titlebar;
mod tooltip;
mod widgets;

use gpui::{App, KeyBinding, actions};

pub use app::AppView;
pub use debug_overlay::{DebugOverlay, enabled as debug_overlay_enabled};
pub use decor::{DecorView, SharedDecor, Shell};

actions!(navigation, [FocusNext, FocusPrevious]);

pub fn bind_keys(cx: &mut App) {
    cx.set_global(controls::KeyboardFocus::default());
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
    text_input::bind_keys(cx);
}

/// Window size with the details open: the sidebar and a content area that holds the Home grid in two columns, tall
/// enough for Home without an empty band under it (the other sections scroll).
pub const DETAILS_WIDTH: f32 = 800.;
pub const DETAILS_HEIGHT: f32 = 520.;
/// Smallest wide window: the sidebar plus a content column the cards still fit in.
pub const DETAILS_MIN_WIDTH: f32 = 640.;
pub const DETAILS_MIN_HEIGHT: f32 = 520.;
/// The compact column's height: the main column fits in it; taller adds only empty space.
pub const COMPACT_HEIGHT: f32 = 740.;
/// The compact window may grow a little for long names, never into a wide empty column.
pub const COMPACT_MAX_WIDTH: f32 = 400.;
