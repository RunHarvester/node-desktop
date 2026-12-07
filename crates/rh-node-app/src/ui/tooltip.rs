//! Plain text tooltip: one line while it fits the window, wrapped to the window width when it does not.

use gpui::{AnyView, App, Context, Pixels, SharedString, TextRun, Window, div, font, prelude::*, px};

use crate::{
    fonts,
    theme::{RADIUS_CONTROL, TEXT_TECHNICAL, Theme},
};

/// Free space kept between a wrapped tooltip and the window edges.
const WINDOW_MARGIN: Pixels = px(8.);
/// Horizontal padding plus border on both sides, matching `px_2` and `border_1` below.
const CHROME_WIDTH: Pixels = px(18.);

struct TextTooltip(SharedString);

impl TextTooltip {
    /// GPUI lays a tooltip out at its min-content size and only moves it inside the window, so a long line is cut
    /// at the edge. An explicit width makes the text wrap instead.
    fn width(&self, window: &Window) -> Pixels {
        let run = TextRun {
            len: self.0.len(),
            font: font(fonts::MONO),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window
            .text_system()
            .shape_line(self.0.clone(), TEXT_TECHNICAL, &[run], None);
        let room = window.viewport_size().width - WINDOW_MARGIN * 2.;

        (line.width + CHROME_WIDTH).ceil().min(room)
    }
}

impl Render for TextTooltip {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);

        div()
            .w(self.width(window))
            .px_2()
            .py_1()
            .rounded(RADIUS_CONTROL)
            .border_1()
            .border_color(theme.border)
            .bg(theme.raised)
            .shadow(theme.overlay_shadow())
            .text_color(theme.text)
            .font_family(fonts::MONO)
            .text_size(TEXT_TECHNICAL)
            .child(self.0.clone())
    }
}

pub fn text(text: String) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = SharedString::from(text);

    move |_, cx| cx.new(|_| TextTooltip(text.clone())).into()
}
