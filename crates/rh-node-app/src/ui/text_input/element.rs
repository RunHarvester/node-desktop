//! Painting of [`TextInput`]: the shaped line, selection, IME underline and caret, scrolled to keep the caret
//! in view, inside a Control Center input box.

use gpui::{
    App, Bounds, Context, CursorStyle, ElementId, ElementInputHandler, Entity, GlobalElementId, LayoutId, MouseButton,
    PaintQuad, Pixels, Render, ShapedLine, Style, TextRun, UnderlineStyle, Window, div, fill, point, prelude::*, px,
    relative, size,
};

use super::{KEY_CONTEXT, TextInput};
use crate::{
    theme::{RADIUS_CONTROL, Theme},
    ui::motion::{self, Hover},
};

const FIELD_HEIGHT: Pixels = px(36.);
const CARET_WIDTH: Pixels = px(1.5);
const UNDERLINE: Pixels = px(1.);

struct TextElement {
    input: Entity<TextInput>,
}

struct Prepaint {
    line: Option<ShapedLine>,
    scroll_x: Pixels,
    caret: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();

        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let theme = Theme::of(window);
        let input = self.input.read(cx);
        let style = window.text_style();
        let (text, colour) = if input.content.is_empty() {
            (input.placeholder.clone(), theme.text_3)
        } else {
            (input.content.clone(), theme.text)
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color: colour.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = match input.marked_range.as_ref().filter(|_| !input.content.is_empty()) {
            Some(marked) => [
                TextRun {
                    len: marked.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked.end - marked.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: UNDERLINE,
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: text.len() - marked.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect(),
            None => vec![run],
        };
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window.text_system().shape_line(text, font_size, &runs, None);
        let selected = input.selected_range.clone();
        let caret_x = if input.content.is_empty() {
            Pixels::ZERO
        } else {
            line.x_for_index(input.cursor_offset())
        };
        let visible = bounds.size.width - CARET_WIDTH;
        let scroll_x = input.scroll_x.min(caret_x).max(caret_x - visible).max(Pixels::ZERO);
        let left = bounds.left() - scroll_x;

        let (selection, caret) = if selected.is_empty() {
            let caret = Bounds::new(
                point(left + caret_x, bounds.top()),
                size(CARET_WIDTH, bounds.size.height),
            );

            (None, Some(fill(caret, theme.brand)))
        } else {
            let selection = Bounds::from_corners(
                point(left + line.x_for_index(selected.start), bounds.top()),
                point(left + line.x_for_index(selected.end), bounds.bottom()),
            );

            (Some(fill(selection, theme.selection)), None)
        };

        Prepaint {
            line: Some(line),
            scroll_x,
            caret,
            selection,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.input.read(cx).focus.clone();

        window.handle_input(&focus, ElementInputHandler::new(bounds, self.input.clone()), cx);

        let Some(line) = prepaint.line.take() else {
            return;
        };

        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            if let Some(selection) = prepaint.selection.take() {
                window.paint_quad(selection);
            }

            let origin = point(bounds.left() - prepaint.scroll_x, bounds.top());

            if let Err(error) = line.paint(origin, window.line_height(), window, cx) {
                tracing::debug!(%error, "text input paint");
            }
        });

        if focus.is_focused(window)
            && let Some(caret) = prepaint.caret.take()
        {
            window.paint_quad(caret);
        }

        let scroll_x = prepaint.scroll_x;

        self.input.update(cx, |input, _| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
            input.scroll_x = scroll_x;
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let focused = self.focus.is_focused(window);
        let hover = Hover::new("text-input-hover", motion::FAST, window, cx);
        let focus_t = motion::animated(
            "text-input-focus",
            if focused { 1.0 } else { 0.0 },
            motion::FAST,
            window,
            cx,
        );
        let rest = motion::mix(theme.border_strong, theme.text_off, hover.t);
        let ring = theme.focus_ring();

        div()
            .id("text-input")
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::cancel))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_hover(hover.listener())
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .h(FIELD_HEIGHT)
            .px_3()
            .rounded(RADIUS_CONTROL)
            .border_1()
            .border_color(motion::mix(rest, theme.brand, focus_t))
            .bg(theme.input)
            .when(focused, |this| this.shadow(ring))
            .cursor(CursorStyle::IBeam)
            .child(TextElement { input: cx.entity() })
    }
}
