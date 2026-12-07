//! Buttons and the switch, styled like the Control Center's `Button` and `Toggle` and animated on hover, press,
//! focus and state change.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Global, Pixels, Rgba, SharedString, Stateful, Window, div, prelude::*,
    px,
};

use super::{
    motion::{self, Hover},
    widgets::icon,
};
use crate::{
    icons::Icon,
    theme::{RADIUS_CONTROL, TEXT_BODY, TEXT_NOTE, Theme},
};

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

const BUTTON_HEIGHT: Pixels = px(36.);
const BUTTON_HEIGHT_SMALL: Pixels = px(28.);
const BUTTON_ICON: Pixels = px(16.);
const BUTTON_ICON_SMALL: Pixels = px(14.);
const ICON_BUTTON: Pixels = px(32.);
const TOGGLE_WIDTH: Pixels = px(36.);
const TOGGLE_HEIGHT: Pixels = px(20.);
const TOGGLE_KNOB: f32 = 16.;
const TOGGLE_INSET: f32 = 2.;

/// Whether focus moved by keyboard, so focus rings show only for keyboard users (`:focus-visible`).
#[derive(Default)]
pub struct KeyboardFocus(pub bool);

impl Global for KeyboardFocus {}

pub fn keyboard_focus(cx: &App) -> bool {
    cx.try_global::<KeyboardFocus>().is_some_and(|focus| focus.0)
}

pub fn child_id(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

pub(super) fn transparent(colour: Rgba) -> Rgba {
    Rgba { a: 0.0, ..colour }
}

/// Focusable, clickable by mouse, Enter or Space, with the focus ring the web shows on `:focus-visible`.
fn focusable(element: Stateful<Div>, theme: &Theme, cx: &App) -> Stateful<Div> {
    let ring = theme.focus_ring();

    element
        .tab_index(0)
        .when(keyboard_focus(cx), |this| this.focus(move |style| style.shadow(ring)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<Icon>,
    kind: ButtonKind,
    small: bool,
    full_width: bool,
    on_click: Option<Handler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            kind: ButtonKind::Secondary,
            small: false,
            full_width: false,
            on_click: None,
        }
    }

    pub fn primary(mut self) -> Self {
        self.kind = ButtonKind::Primary;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let hover = Hover::new(self.id.clone(), motion::FAST, window, cx);
        let t = hover.t;
        let (rest, hovered, pressed, border, fg) = match self.kind {
            ButtonKind::Primary => (theme.brand, theme.brand_hover, theme.brand_active, None, theme.on_brand),
            ButtonKind::Secondary => (
                theme.control,
                theme.control_hover,
                theme.pressed,
                Some(theme.border_strong),
                theme.text,
            ),
        };
        let bg = motion::mix(rest, hovered, t);
        let (height, padding, text_size, icon_size) = if self.small {
            (BUTTON_HEIGHT_SMALL, px(10.), TEXT_NOTE, BUTTON_ICON_SMALL)
        } else {
            (BUTTON_HEIGHT, px(14.), TEXT_BODY, BUTTON_ICON)
        };

        let button = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_1p5()
            .when(self.full_width, |this| this.w_full())
            .h(height)
            .px(padding)
            .rounded(RADIUS_CONTROL)
            .border_1()
            .border_color(border.unwrap_or(bg))
            .bg(bg)
            .text_color(fg)
            .text_size(text_size)
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .when_some(self.icon, |this, leading| this.child(icon(leading, icon_size, fg)))
            .child(self.label);

        let button = focusable(button, &theme, cx)
            .cursor_pointer()
            .on_hover(hover.listener())
            .active(move |style| style.bg(pressed));

        match self.on_click {
            Some(handler) => button.on_click(move |event, window, cx| handler(event, window, cx)),
            None => button,
        }
    }
}

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: Icon,
    selected: bool,
    on_click: Option<Handler>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            icon,
            selected: false,
            on_click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let hover = Hover::new(self.id.clone(), motion::FAST, window, cx);
        let t = if self.selected { 1.0 } else { hover.t };
        let pressed = theme.pressed;

        let button = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(ICON_BUTTON)
            .rounded(RADIUS_CONTROL)
            .bg(motion::mix(transparent(theme.hover), theme.hover, t))
            .cursor_pointer()
            .on_hover(hover.listener())
            .active(move |style| style.bg(pressed))
            .child(icon(self.icon, BUTTON_ICON, motion::mix(theme.text_2, theme.text, t)));
        let button = focusable(button, &theme, cx);

        match self.on_click {
            Some(handler) => button.on_click(move |event, window, cx| handler(event, window, cx)),
            None => button,
        }
    }
}

#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    on: bool,
    passive: bool,
    on_click: Option<Handler>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            passive: false,
            on_click: None,
        }
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Only shows the state; the surrounding row is the control and owns focus and the click.
    pub fn passive(mut self) -> Self {
        self.passive = true;
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let target = if self.on { 1.0 } else { 0.0 };
        let on = motion::animated(child_id(&self.id, "on"), target, motion::DEFAULT, window, cx);
        let hover = Hover::new(self.id.clone(), motion::FAST, window, cx);
        let rest = motion::mix(theme.track, theme.brand, on);
        let hovered = motion::mix(theme.track_hover, theme.brand_hover, on);
        let travel = TOGGLE_WIDTH.to_f64() as f32 - TOGGLE_KNOB - 2.0 * TOGGLE_INSET;

        let toggle = div()
            .id(self.id)
            .flex_none()
            .relative()
            .w(TOGGLE_WIDTH)
            .h(TOGGLE_HEIGHT)
            .rounded_full()
            .bg(motion::mix(rest, hovered, hover.t))
            .child(
                div()
                    .absolute()
                    .top(px(TOGGLE_INSET))
                    .left(px(TOGGLE_INSET + travel * on))
                    .size(px(TOGGLE_KNOB))
                    .rounded_full()
                    .bg(theme.knob),
            );

        if self.passive {
            return toggle;
        }

        let toggle = focusable(toggle, &theme, cx)
            .cursor_pointer()
            .on_hover(hover.listener());

        match self.on_click {
            Some(handler) => toggle.on_click(move |event, window, cx| handler(event, window, cx)),
            None => toggle,
        }
    }
}
