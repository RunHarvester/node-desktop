//! Static building blocks in the Control Center's shapes: glass cards, badges, section labels, list panels, notes
//! and meters.

use gpui::{
    App, Div, ElementId, Font, FontWeight, ObjectFit, Pixels, Rgba, SharedString, Stateful, StyledImage as _, Svg,
    TextRun, Window, div, font, img, linear_color_stop, linear_gradient, prelude::*, px, relative, rgb, svg,
};

use super::motion::{self, Hover};
use crate::{
    flags, fonts,
    icons::Icon,
    theme::{
        LEADING_TECHNICAL, RADIUS_BADGE, RADIUS_CARD, RADIUS_CONTROL, TEXT_LABEL, TEXT_NOTE, TEXT_TECHNICAL, Theme,
    },
};

pub const ICON_SIZE: Pixels = px(16.);

const TILE_SIZE: Pixels = px(32.);
const AVATAR_SIZE: Pixels = px(32.);
const BADGE_ICON: Pixels = px(12.);
const FLAG_WIDTH: Pixels = px(16.);
const FLAG_HEIGHT: Pixels = px(12.);
const FLAG_RADIUS: Pixels = px(2.);
const ROW_HEIGHT: Pixels = px(48.);
const METER_HEIGHT: Pixels = px(4.);
const LOGO_TILE_TOP: u32 = 0xff3347;
const LOGO_TILE_BOTTOM: u32 = 0xd90d22;
/// Corner radius and glyph size as fractions of the tile, matching the app icon in `assets/`.
const LOGO_TILE_RADIUS: f32 = 0.225;
const LOGO_TILE_GLYPH: f32 = 0.9;
const ELLIPSIS: &str = "…";

pub fn icon(icon: Icon, size: Pixels, colour: Rgba) -> Svg {
    svg().path(icon.path()).size(size).flex_none().text_color(colour)
}

/// A country's flag in colour, 16 x 12 with rounded corners and a hairline edge; `None` for a code without one.
pub fn flag(code: &str, theme: &Theme) -> Option<Div> {
    let path = flags::path(code)?;

    Some(
        div()
            .relative()
            .flex_none()
            .w(FLAG_WIDTH)
            .h(FLAG_HEIGHT)
            .child(img(path).size_full().rounded(FLAG_RADIUS).object_fit(ObjectFit::Fill))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(FLAG_RADIUS)
                    .border_1()
                    .border_color(theme.border_strong),
            ),
    )
}

/// The app icon drawn live: a white mark on a red rounded tile, so it reads on light and dark surfaces alike.
pub fn logo_tile(size: Pixels) -> Div {
    // Equal whole-pixel margins: a fractional one is snapped to one side and the mark looks off-centre.
    let margin = ((f32::from(size) * (1. - LOGO_TILE_GLYPH)) / 2.).round();
    let glyph = size - px(margin * 2.);

    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(size)
        .rounded(size * LOGO_TILE_RADIUS)
        .bg(linear_gradient(
            180.,
            linear_color_stop(rgb(LOGO_TILE_TOP), 0.),
            linear_color_stop(rgb(LOGO_TILE_BOTTOM), 1.),
        ))
        .child(icon(Icon::Logo, glyph, gpui::white().into()))
}

/// A card, the first level above the window tint: a nearly opaque fill and an even hairline edge, no shadow.
pub fn glass(theme: &Theme) -> Div {
    div()
        .relative()
        .rounded(RADIUS_CARD)
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
}

pub fn card(theme: &Theme) -> Div {
    glass(theme).flex().flex_col().p_4()
}

/// Technical chip: monospace, 4px corners, colour by meaning.
pub fn badge(text: impl Into<SharedString>, leading: Option<Icon>, fg: Rgba, bg: Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px_1p5()
        .rounded(RADIUS_BADGE)
        .bg(bg)
        .text_color(fg)
        .font_family(fonts::MONO)
        .text_size(TEXT_TECHNICAL)
        .line_height(LEADING_TECHNICAL)
        .font_weight(FontWeight::MEDIUM)
        .when_some(leading, |this, leading| this.child(icon(leading, BADGE_ICON, fg)))
        .child(text.into())
}

/// Uppercase section label above a control.
/// A section label: small, quiet and in sentence case.
pub fn label(text: &str, theme: &Theme) -> Div {
    div()
        .text_size(TEXT_LABEL)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_2)
        .child(text.to_owned())
}

/// `text` cut with an ellipsis to fit `width`. GPUI truncates a single line only if the first measurement of it
/// already knows the width, and a flex child usually does not (it clips instead), so names that can be long are cut
/// here, where the room is known.
pub fn ellipsize(text: &str, weight: FontWeight, size: Pixels, width: Pixels, window: &Window) -> SharedString {
    let font = Font {
        weight,
        ..font(fonts::SANS)
    };
    let mut runs = vec![TextRun {
        len: text.len(),
        font: font.clone(),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }];
    let mut wrapper = window.text_system().line_wrapper(font, size);

    wrapper.truncate_line(text.to_owned().into(), width, ELLIPSIS, &mut runs)
}

/// A 1 px hairline between groups of rows inside a card.
pub fn divider(theme: &Theme) -> Div {
    div().w_full().h(px(1.)).flex_none().bg(theme.divider)
}

pub fn tile(leading: Icon, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(TILE_SIZE)
        .rounded(RADIUS_CONTROL)
        .border_1()
        .border_color(theme.border)
        .bg(theme.sunken)
        .child(icon(leading, ICON_SIZE, theme.text_2))
}

pub fn avatar(text: impl Into<SharedString>, fg: Rgba, bg: Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(AVATAR_SIZE)
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_size(TEXT_TECHNICAL)
        .font_weight(FontWeight::BOLD)
        .child(text.into())
}

/// A bordered list with a header row (`console-panel` with a table inside).
pub fn panel(title: &str, note: &str, theme: &Theme) -> Div {
    glass(theme).flex().flex_col().overflow_hidden().child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(theme.divider)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.to_owned()),
            )
            .child(
                div()
                    .text_size(TEXT_TECHNICAL)
                    .text_color(theme.text_2)
                    .child(note.to_owned()),
            ),
    )
}

/// A list row with the table hover tint.
pub fn row(id: impl Into<ElementId>, theme: &Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = id.into();
    let hover = Hover::new(id.clone(), motion::FAST, window, cx);

    div()
        .id(id)
        .flex()
        .items_center()
        .gap_3()
        .min_h(ROW_HEIGHT)
        .px_4()
        .py_2()
        .border_t_1()
        .border_color(theme.divider)
        .bg(motion::mix(Rgba { a: 0.0, ..theme.sunken }, theme.sunken, hover.t))
        .on_hover(hover.listener())
}

pub enum Tone {
    Info,
    Warn,
}

/// Info or warning note; `title` is ours, `text` may be a server message shown as is.
pub fn note(title: Option<&str>, text: impl Into<SharedString>, tone: Tone, theme: &Theme) -> Div {
    let (fg, bg, leading) = match tone {
        Tone::Info => (theme.info, theme.info_bg, Icon::Info),
        Tone::Warn => (theme.warn, theme.warn_bg, Icon::Alert),
    };

    div()
        .flex()
        .gap_2()
        .px_3()
        .py_2p5()
        .rounded(RADIUS_CARD)
        .bg(bg)
        .text_color(fg)
        .text_size(TEXT_NOTE)
        .child(div().pt(px(2.)).child(icon(leading, ICON_SIZE, fg)))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .when_some(title, |this, title| {
                    this.child(div().font_weight(FontWeight::BOLD).child(title.to_owned()))
                })
                .child(text.into()),
        )
}

/// A thin progress bar whose fill glides to `fraction`.
pub fn meter(id: &'static str, fraction: f32, fill: Rgba, theme: &Theme, window: &mut Window, cx: &mut App) -> Div {
    let width = motion::animated(id, fraction.clamp(0.0, 1.0), motion::DATA, window, cx);

    div()
        .h(METER_HEIGHT)
        .rounded_full()
        .bg(theme.track)
        .overflow_hidden()
        .child(div().h_full().w(relative(width)).rounded_full().bg(fill))
}
