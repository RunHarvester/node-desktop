//! Our own title bar. On Windows the native one is hidden (`appears_transparent`) and the buttons report
//! `WindowControlArea`s, so Windows itself runs minimise, maximise (with Snap Layouts) and close, and dragging the bar
//! keeps Aero Snap. On Linux it is drawn only for client-side decorations and calls the window directly. On macOS no
//! bar is drawn: the system's traffic lights float over the content, which keeps a draggable strip clear for them.
//!
//! The compact window has one bar over its column, on its own plate and parted from the column by a hairline. In the
//! wide window the sidebar runs the full height, as in Finder: the bar is only over the content, and what it looks
//! like (the sidebar's logo and name, the section title, the plate, the hairline) is drawn by `AppView`; this root
//! lays the drag areas and the buttons over it.
//!
//! The areas and buttons are rendered by the uncached window root, not by `AppView`: GPUI does not carry window
//! control areas over when it reuses a cached view, so inside `AppView` they vanished on every decoration frame and
//! Windows saw plain client area — the bar would not drag and the buttons did nothing.

use std::rc::Rc;

use gpui::{
    App, Decorations, Div, ElementId, Entity, FontWeight, MouseButton, Pixels, Rgba, Stateful, Window,
    WindowControlArea, div, prelude::*, px,
};

use super::{
    app::AppView,
    motion::{self, Hover},
    sidebar::SIDEBAR_WIDTH,
    widgets::{icon, logo_tile},
};
use crate::{
    icons::Icon,
    strings as s,
    theme::{TEXT_NOTE, Theme},
};

pub const TITLEBAR_HEIGHT: Pixels = px(36.);
const CONTROL_WIDTH: Pixels = px(46.);
const CONTROL_GLYPH: Pixels = px(10.);
const LOGO_SIZE: Pixels = px(18.);
const NATIVE_CONTROLS: bool = cfg!(windows);
/// The height of the macOS title-bar strip the traffic lights sit in.
pub const TRAFFIC_LIGHT_STRIP: Pixels = px(28.);

type Action = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chrome {
    /// Our own bar with minimise, maximise and close.
    OwnBar,
    /// The system's traffic lights over the content: leave a draggable strip for them.
    TrafficLights,
    Nothing,
}

fn chrome(windows: bool, macos: bool, client_decorations: bool) -> Chrome {
    if macos {
        Chrome::TrafficLights
    } else if windows || client_decorations {
        Chrome::OwnBar
    } else {
        Chrome::Nothing
    }
}

fn current_chrome(window: &Window) -> Chrome {
    chrome(
        NATIVE_CONTROLS,
        cfg!(target_os = "macos"),
        matches!(window.window_decorations(), Decorations::Client { .. }),
    )
}

pub fn wants_titlebar(window: &Window) -> bool {
    current_chrome(window) == Chrome::OwnBar
}

/// The height of the strip along the top of the window that its bar, or the traffic lights, take.
pub fn strip_height(window: &Window) -> Pixels {
    if current_chrome(window) == Chrome::TrafficLights {
        TRAFFIC_LIGHT_STRIP
    } else {
        TITLEBAR_HEIGHT
    }
}

/// Whether the logo and the name head the window: not on macOS, where the traffic lights are in that corner.
pub fn shows_brand(window: &Window) -> bool {
    current_chrome(window) != Chrome::TrafficLights
}

/// The logo and the name of the app, in the bar and over the sidebar.
pub fn brand(theme: &Theme, window: &Window) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h(TITLEBAR_HEIGHT)
        .text_size(TEXT_NOTE)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if window.is_window_active() {
            theme.text
        } else {
            theme.text_3
        })
        .child(logo_tile(LOGO_SIZE))
        .child(s::APP_NAME)
}

/// On macOS the empty top strip of the window: the traffic lights sit in it and dragging it moves the window. In the
/// compact window it is a bar of its own; in the wide one it lies over the top of the window, whose look is drawn
/// by `AppView`.
pub fn traffic_light_strip(window: &Window, theme: &Theme, wide: bool) -> Option<Stateful<Div>> {
    (current_chrome(window) == Chrome::TrafficLights).then(|| {
        let strip = div()
            .id("traffic-light-strip")
            .flex_none()
            .w_full()
            .h(TRAFFIC_LIGHT_STRIP)
            .window_control_area(WindowControlArea::Drag);

        if wide {
            strip.absolute().top_0().left_0()
        } else {
            strip.bg(theme.sunken).border_b_1().border_color(theme.divider)
        }
    })
}

/// A part of the bar that moves the window: through Windows itself where it draws the buttons, by hand elsewhere.
fn drag_area(id: &'static str, can_maximize: bool) -> Stateful<Div> {
    let drag = div().id(id).h_full();

    if NATIVE_CONTROLS {
        return drag.window_control_area(WindowControlArea::Drag);
    }

    drag.on_mouse_down(MouseButton::Left, move |event, window, _| {
        if event.click_count > 1 && can_maximize {
            window.zoom_window();
        } else {
            window.start_window_move();
        }
    })
    .on_mouse_down(MouseButton::Right, |event, window, _| {
        window.show_window_menu(event.position)
    })
}

/// `can_maximize` is false while the window is pinned to its compact size: no maximise button, no double-click zoom.
/// With `wide` the bar lies over the top of the wide window, to the right of the sidebar.
pub fn render_titlebar(
    app: &Entity<AppView>,
    theme: &Theme,
    window: &mut Window,
    can_maximize: bool,
    wide: bool,
) -> Stateful<Div> {
    let maximized = window.is_maximized();
    let app = app.clone();
    let close: Action = Rc::new(move |window, cx| app.update(cx, |this, cx| this.on_close_requested(window, cx)));

    // GPUI reports the first control area under the cursor in paint order, so the drag area must not contain the
    // buttons: a parent drag area would win and turn every button click into a title-bar click.
    let bar = div()
        .id("titlebar")
        .flex()
        .flex_none()
        .items_center()
        .h(TITLEBAR_HEIGHT);
    let bar = if wide {
        bar.absolute()
            .top_0()
            .left_0()
            .w_full()
            .child(drag_area("sidebar-drag", can_maximize).flex_none().w(SIDEBAR_WIDTH))
            .child(drag_area("titlebar-drag", can_maximize).flex_1())
    } else {
        bar.bg(theme.sunken).border_b_1().border_color(theme.divider).child(
            drag_area("titlebar-drag", can_maximize)
                .flex()
                .flex_1()
                .items_center()
                .pl_3()
                .child(brand(theme, window)),
        )
    };

    bar.child(WindowButton::new(
        "minimize",
        Icon::WindowMinimize,
        WindowControlArea::Min,
        Rc::new(|window, _| window.minimize_window()),
    ))
    .when(can_maximize, |this| {
        this.child(WindowButton::new(
            "maximize",
            if maximized {
                Icon::WindowRestore
            } else {
                Icon::WindowMaximize
            },
            WindowControlArea::Max,
            Rc::new(|window, _| window.zoom_window()),
        ))
    })
    .child(WindowButton::new("close", Icon::WindowClose, WindowControlArea::Close, close).danger())
}

#[derive(IntoElement)]
struct WindowButton {
    id: ElementId,
    glyph: Icon,
    area: WindowControlArea,
    action: Action,
    danger: bool,
}

impl WindowButton {
    fn new(id: &'static str, glyph: Icon, area: WindowControlArea, action: Action) -> Self {
        Self {
            id: id.into(),
            glyph,
            area,
            action,
            danger: false,
        }
    }

    fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

impl RenderOnce for WindowButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let hover = Hover::new(self.id.clone(), motion::FAST, window, cx);
        let (hover_bg, hover_fg) = if self.danger {
            (theme.err_solid, gpui::white().into())
        } else {
            (theme.hover, theme.text)
        };
        let fg: Rgba = motion::mix(theme.text_2, hover_fg, hover.t);

        // Windows handles these clicks in its non-client code, so no GPUI mouse listener may claim them.
        let button = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(CONTROL_WIDTH)
            .h_full()
            .bg(motion::mix(Rgba { a: 0.0, ..hover_bg }, hover_bg, hover.t))
            .on_hover(hover.listener())
            .child(icon(self.glyph, CONTROL_GLYPH, fg));

        if NATIVE_CONTROLS {
            return button.window_control_area(self.area);
        }

        let action = self.action;

        button
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| action(window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_platform_gets_its_own_chrome() {
        assert_eq!(
            chrome(true, false, false),
            Chrome::OwnBar,
            "Windows draws its bar even with server decorations"
        );
        assert_eq!(
            chrome(false, false, true),
            Chrome::OwnBar,
            "Linux with client-side decorations"
        );
        assert_eq!(
            chrome(false, false, false),
            Chrome::Nothing,
            "Linux with server-side decorations"
        );
        assert_eq!(chrome(false, true, false), Chrome::TrafficLights);
        assert_eq!(
            chrome(false, true, true),
            Chrome::TrafficLights,
            "macOS never draws a second bar"
        );
    }
}
