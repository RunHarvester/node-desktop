//! Continuous animations (online pulse, connecting spinner, status dot, flowing route) drawn by a small view that
//! sits on top of the cached main view. GPUI redraws a view and all of its ancestors on every animation frame, so
//! keeping these out of the main view lets a frame cost a few quads instead of the whole window.
//!
//! The main view marks where each decoration goes with [`anchor`] while it lays out, and says what to draw in
//! [`DecorState`]; this view only paints.

use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    BorderStyle, Bounds, Context, Corners, Edges, Hsla, Pixels, Rgba, Window, canvas, div, point, prelude::*, px, quad,
    size,
};

use super::titlebar;
use crate::theme::Theme;

const DOT_RING_GROWTH: f32 = 10.;
const DOT_RING_OPACITY: f32 = 0.35;
const DOT_PULSE_PERIOD: Duration = Duration::from_millis(1800);
const FLOW_PERIOD: Duration = Duration::from_millis(1400);
const FLOW_LIGHT: f32 = 18.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Dot,
    Wire(usize),
}

#[derive(Default)]
pub struct DecorState {
    pub animate: bool,
    pub dot: Option<Rgba>,
    pub wires: [Option<Rgba>; 2],
    dot_bounds: Option<Bounds<Pixels>>,
    wire_bounds: [Option<Bounds<Pixels>>; 2],
}

impl DecorState {
    pub fn clear(&mut self) {
        self.dot = None;
        self.wires = [None; 2];
    }

    fn active(&self) -> bool {
        self.animate && (self.dot.is_some() || self.wires.iter().any(Option::is_some))
    }

    fn set_anchor(&mut self, anchor: Anchor, bounds: Bounds<Pixels>) {
        match anchor {
            Anchor::Dot => self.dot_bounds = Some(bounds),
            Anchor::Wire(index) => {
                if let Some(slot) = self.wire_bounds.get_mut(index) {
                    *slot = Some(bounds);
                }
            }
        }
    }
}

pub type SharedDecor = Rc<RefCell<DecorState>>;

/// An invisible element that records where a decoration belongs; place it absolutely over the target.
pub fn anchor(decor: &SharedDecor, at: Anchor) -> impl IntoElement {
    let decor = Rc::clone(decor);

    canvas(
        move |bounds, _, _| decor.borrow_mut().set_anchor(at, bounds),
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub struct DecorView {
    state: SharedDecor,
    epoch: Instant,
}

impl DecorView {
    pub fn new(state: SharedDecor) -> Self {
        Self {
            state,
            epoch: Instant::now(),
        }
    }
}

fn phase(epoch: Instant, period: Duration) -> f32 {
    // f64 before the modulo: an f32 of the uptime loses the sub-second precision after a few days.
    ((epoch.elapsed().as_secs_f64() % period.as_secs_f64()) / period.as_secs_f64()) as f32
}

fn disc(centre: gpui::Point<Pixels>, diameter: f32, colour: Hsla, window: &mut Window) {
    let radius = diameter / 2.0;
    let bounds = Bounds::new(
        point(centre.x - px(radius), centre.y - px(radius)),
        size(px(diameter), px(diameter)),
    );

    window.paint_quad(quad(
        bounds,
        Corners::all(px(radius)),
        colour,
        Edges::default(),
        colour,
        BorderStyle::Solid,
    ));
}

fn fade(colour: Rgba, opacity: f32) -> Hsla {
    Rgba {
        a: colour.a * opacity,
        ..colour
    }
    .into()
}

/// A short light that runs along the wire in the direction traffic goes; clipped to the wire by hand.
fn paint_wire(colour: Rgba, bounds: Bounds<Pixels>, epoch: Instant, window: &mut Window) {
    let colour: Hsla = colour.into();
    let width = bounds.size.width.to_f64() as f32;
    let head = (width + FLOW_LIGHT) * phase(epoch, FLOW_PERIOD);
    let start = (bounds.left() + px(head - FLOW_LIGHT)).max(bounds.left());
    let end = (bounds.left() + px(head)).min(bounds.right());

    if end <= start {
        return;
    }

    let height = bounds.size.height;

    window.paint_quad(quad(
        Bounds::new(point(start, bounds.top()), size(end - start, height)),
        Corners::all(height / 2.),
        colour,
        Edges::default(),
        colour,
        BorderStyle::Solid,
    ));
}

impl Render for DecorView {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if !self.state.borrow().active() {
            return div();
        }

        // Every display frame: the main view stays cached, so a frame repaints only these few quads.
        window.request_animation_frame();

        let state = Rc::clone(&self.state);
        let epoch = self.epoch;
        let dot_period = DOT_PULSE_PERIOD;

        div().absolute().top_0().left_0().size_full().child(
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let state = state.borrow();

                    if let (Some(colour), Some(bounds)) = (state.dot, state.dot_bounds) {
                        let delta = phase(epoch, dot_period);

                        disc(
                            bounds.center(),
                            bounds.size.width.to_f64() as f32 + DOT_RING_GROWTH * delta,
                            fade(colour, DOT_RING_OPACITY * (1.0 - delta)),
                            window,
                        );
                    }

                    for (colour, bounds) in state.wires.iter().zip(state.wire_bounds.iter()) {
                        if let (Some(colour), Some(bounds)) = (colour, bounds) {
                            paint_wire(*colour, *bounds, epoch, window);
                        }
                    }
                },
            )
            .size_full(),
        )
    }
}

/// The window root: the cached main view plus the decoration layer.
pub struct Shell {
    pub app: gpui::Entity<super::AppView>,
    decor: gpui::Entity<DecorView>,
    /// The performance overlay, only when `RH_NODE_DEBUG_OVERLAY=1`.
    overlay: Option<gpui::Entity<super::DebugOverlay>>,
}

impl Shell {
    pub fn new(
        app: gpui::Entity<super::AppView>,
        decor: gpui::Entity<DecorView>,
        overlay: Option<gpui::Entity<super::DebugOverlay>>,
    ) -> Self {
        Self { app, decor, overlay }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // One line per render of the window root: the idle budget is "no lines while nothing changes".
        if super::debug_overlay::root_rendered() {
            tracing::trace!(target: "rh_node_app::frames", "render");
        }

        let theme = Theme::of(window);
        let (can_maximize, wide) = {
            let app = self.app.read(cx);

            (app.prefs.details_open, app.wide())
        };

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.canvas)
            // The compact window has a bar over its column; the wide one lets the sidebar run the full height and
            // has the bar's drag areas and buttons lie over the top of the window (see `titlebar`).
            .when(titlebar::wants_titlebar(window) && !wide, |this| {
                this.child(titlebar::render_titlebar(
                    &self.app,
                    &theme,
                    window,
                    can_maximize,
                    false,
                ))
            })
            .when(!wide, |this| {
                this.children(titlebar::traffic_light_strip(window, &theme, false))
            })
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(gpui::AnyView::from(self.app.clone()).cached(gpui::StyleRefinement::default().size_full())),
            )
            .when(titlebar::wants_titlebar(window) && wide, |this| {
                this.child(titlebar::render_titlebar(&self.app, &theme, window, can_maximize, true))
            })
            .when(wide, |this| {
                this.children(titlebar::traffic_light_strip(window, &theme, true))
            })
            .child(self.decor.clone())
            .children(self.overlay.clone())
    }
}
