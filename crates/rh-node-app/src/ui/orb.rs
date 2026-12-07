//! The status dot and the route strip. Their continuous motion is painted by the decoration layer (`decor`); this
//! module places the anchors and draws the still parts.

use gpui::{Div, FontWeight, Pixels, Rgba, div, prelude::*, px};

use super::{
    decor::{Anchor, SharedDecor, anchor},
    widgets::icon,
};
use crate::{
    icons::Icon,
    strings as s,
    theme::{RADIUS_CONTROL, TEXT_LABEL, Theme},
    view_model::status::{Motion, StatusView, Tone},
};

const DOT: Pixels = px(8.);
const HOP_TILE: Pixels = px(34.);
/// Labels are wider than their tiles and hang centred below them, so the wires span tile edge to tile edge.
const HOP_LABEL_WIDTH: f32 = 84.;
const HOP_LABEL_GAP: f32 = 6.;
const HOP_LABEL_HEIGHT: f32 = 16.;
const WIRE_HEIGHT: Pixels = px(2.);
const WIRE_TOP: Pixels = px(16.);
const WIRE_GAP: Pixels = px(6.);
const FLOW_BASE_OPACITY: f32 = 0.35;
const ROUTE_BORDER: f32 = 0.;
const BREAK_BADGE: Pixels = px(16.);

pub fn tone_colour(tone: Tone, theme: &Theme) -> Rgba {
    match tone {
        // Green for "sharing": the brand red would read as stopped or failed.
        Tone::Live => theme.ok_solid,
        Tone::Warn => theme.warn,
        Tone::Err => theme.err,
        Tone::Idle => theme.idle,
    }
}

pub fn dot_colour(tone: Tone, theme: &Theme) -> Rgba {
    match tone {
        Tone::Live => theme.ok_solid,
        other => tone_colour(other, theme),
    }
}

/// The status dot; online, the decoration layer sends a soft ring out of it.
pub fn status_dot(tone: Tone, decor: &SharedDecor, animate: bool, theme: &Theme) -> Div {
    let colour = dot_colour(tone, theme);

    decor.borrow_mut().dot = (tone == Tone::Live && animate).then_some(colour);

    div()
        .relative()
        .flex_none()
        .size(DOT)
        .child(anchor(decor, Anchor::Dot))
        .child(div().size_full().rounded_full().bg(colour))
}

#[derive(Clone, Copy, PartialEq)]
enum Wire {
    Idle,
    Flow,
    Broken,
}

/// `decor` is `None` where the strip is only an illustration and never moves. `width` is the strip's outer width:
/// the wires get explicit widths because a content-less `flex_1` wire was laid out wider than its slot and the
/// flowing dashes, painted from its bounds, ran into the next tile.
pub fn render_route(status: &StatusView, decor: Option<&SharedDecor>, width: Pixels, theme: &Theme) -> Div {
    let (first, second) = match status.tone {
        Tone::Live => (Wire::Flow, Wire::Flow),
        Tone::Warn if status.motion == Motion::Spin => (Wire::Flow, Wire::Idle),
        Tone::Err => (Wire::Broken, Wire::Idle),
        _ => (Wire::Idle, Wire::Idle),
    };

    let overhang = (HOP_LABEL_WIDTH - HOP_TILE.to_f64() as f32) / 2.0;
    let padding = overhang + 4.;
    let wire_width =
        (f32::from(width) - 2. * (padding + ROUTE_BORDER) - 3. * f32::from(HOP_TILE) - 4. * f32::from(WIRE_GAP)) / 2.;

    div()
        .w(width)
        .flex()
        .items_start()
        .gap(WIRE_GAP)
        .px(px(padding))
        .pt_3()
        .pb(px(HOP_LABEL_GAP + HOP_LABEL_HEIGHT + 12.))
        // Jobs come from RunHarvester and leave through this computer: websites see the owner's IP.
        .child(hop(Icon::Logo, s::ROUTE_RUNHARVESTER, false, theme))
        .child(wire(0, first, wire_width, decor, theme))
        .child(hop(Icon::Monitor, s::ROUTE_THIS_COMPUTER, true, theme))
        .child(wire(1, second, wire_width, decor, theme))
        .child(hop(Icon::Globe, s::ROUTE_WEBSITES, false, theme))
}

fn wire(index: usize, state: Wire, width: f32, decor: Option<&SharedDecor>, theme: &Theme) -> Div {
    let colour = match state {
        Wire::Idle => theme.border_strong,
        Wire::Flow => theme.ok_solid,
        Wire::Broken => theme.err,
    };
    let flowing = state == Wire::Flow && decor.is_some_and(|decor| decor.borrow().animate);
    let mut track = div().relative().w_full().h(WIRE_HEIGHT).overflow_hidden();

    if let Some(decor) = decor {
        if let Some(slot) = decor.borrow_mut().wires.get_mut(index) {
            *slot = flowing.then_some(colour);
        }

        track = track.child(anchor(decor, Anchor::Wire(index)));
    }

    // A solid line; while traffic flows the decoration layer runs a short light along it.
    track = track.child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .rounded_full()
            .bg(if flowing {
                Rgba {
                    a: FLOW_BASE_OPACITY,
                    ..colour
                }
            } else {
                colour
            }),
    );

    div()
        .relative()
        .flex_none()
        .w(px(width))
        .mt(WIRE_TOP)
        .child(track)
        .when(state == Wire::Broken, |this| {
            this.child(
                div()
                    .absolute()
                    .top((WIRE_HEIGHT - BREAK_BADGE) / 2.)
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(BREAK_BADGE)
                            .rounded_full()
                            .bg(theme.err_bg)
                            .child(icon(Icon::Close, px(10.), theme.err)),
                    ),
            )
        })
}

/// Every hop uses the same tile; "this computer" is marked by its label, not by a different container.
pub fn hop(glyph: Icon, text: &str, me: bool, theme: &Theme) -> Div {
    let overhang = (HOP_LABEL_WIDTH - HOP_TILE.to_f64() as f32) / 2.0;
    let mark = if glyph == Icon::Logo {
        theme.logo_mark
    } else if me {
        theme.text
    } else {
        theme.text_2
    };

    div()
        .relative()
        .flex_none()
        .size(HOP_TILE)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .rounded(RADIUS_CONTROL)
                .border_1()
                .border_color(if me { theme.text_3 } else { theme.border_strong })
                .bg(theme.control)
                .child(icon(glyph, px(18.), mark)),
        )
        .child(
            div()
                .absolute()
                .top(HOP_TILE + px(HOP_LABEL_GAP))
                .left(px(-overhang))
                .w(px(HOP_LABEL_WIDTH))
                .flex()
                .justify_center()
                .text_size(TEXT_LABEL)
                .font_weight(if me { FontWeight::BOLD } else { FontWeight::SEMIBOLD })
                .text_color(if me { theme.text } else { theme.text_2 })
                .whitespace_nowrap()
                .child(text.to_owned()),
        )
}
