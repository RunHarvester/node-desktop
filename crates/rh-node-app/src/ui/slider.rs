//! A stepped slider in the Control Center style: crimson fill on a rounded track, white thumb with a crimson
//! edge. Click or drag to pick a stop, or focus it and use the arrow keys.

use std::rc::Rc;

use gpui::{
    App, Bounds, BoxShadow, ElementId, Entity, MouseButton, Pixels, Point, Window, canvas, div, point, prelude::*, px,
    relative,
};

use super::{
    controls::{child_id, keyboard_focus},
    motion::{self, Hover},
};
use crate::theme::Theme;

const HEIGHT: Pixels = px(24.);
const TRACK: Pixels = px(6.);
const THUMB: f32 = 18.;
const THUMB_BORDER: Pixels = px(2.);
const HOVER_RING: f32 = 4.;

type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    stops: usize,
    index: usize,
    on_change: OnChange,
}

impl Slider {
    pub fn new(
        id: impl Into<ElementId>,
        stops: usize,
        index: usize,
        on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            stops: stops.max(2),
            index: index.min(stops.saturating_sub(1)),
            on_change: Rc::new(on_change),
        }
    }
}

fn stop_at(position: Point<Pixels>, bounds: Option<Bounds<Pixels>>, stops: usize) -> Option<usize> {
    let bounds = bounds?;
    let width = bounds.size.width.to_f64() as f32 - THUMB;

    if width <= 0.0 {
        return None;
    }

    let fraction = ((position.x - bounds.left()).to_f64() as f32 - THUMB / 2.0) / width;

    Some((fraction.clamp(0.0, 1.0) * (stops - 1) as f32).round() as usize)
}

fn pick(
    state: &Entity<Option<Bounds<Pixels>>>,
    position: Point<Pixels>,
    slider: (usize, usize),
    on_change: &OnChange,
    window: &mut Window,
    cx: &mut App,
) {
    let (stops, current) = slider;

    if let Some(stop) = stop_at(position, *state.read(cx), stops)
        && stop != current
    {
        on_change(stop, window, cx);
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let bounds = window.use_keyed_state(child_id(&self.id, "bounds"), cx, |_, _| None::<Bounds<Pixels>>);
        let target = self.index as f32 / (self.stops - 1) as f32;
        let position = motion::animated(child_id(&self.id, "position"), target, motion::FAST, window, cx);
        let hover = Hover::new(self.id.clone(), motion::FAST, window, cx);
        let slider = (self.stops, self.index);
        let (down_bounds, move_bounds, capture) = (bounds.clone(), bounds.clone(), bounds);
        let (down_change, move_change, key_change) = (self.on_change.clone(), self.on_change.clone(), self.on_change);
        let ring = theme.focus_ring();
        let halo = BoxShadow {
            color: theme.focus.into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(HOVER_RING * hover.t),
        };

        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .h(HEIGHT)
            .w_full()
            .px(px(THUMB / 2.0))
            .cursor_pointer()
            .tab_index(0)
            .when(keyboard_focus(cx), |this| this.focus(move |style| style.shadow(ring)))
            .on_hover(hover.listener())
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                pick(&down_bounds, event.position, slider, &down_change, window, cx);
            })
            .on_mouse_move(move |event, window, cx| {
                if event.dragging() {
                    pick(&move_bounds, event.position, slider, &move_change, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                let (stops, current) = slider;
                let next = match event.keystroke.key.as_str() {
                    "left" | "down" => current.checked_sub(1),
                    "right" | "up" => Some(current + 1).filter(|next| *next < stops),
                    "home" => Some(0),
                    "end" => Some(stops - 1),
                    _ => return,
                };

                if let Some(next) = next.filter(|next| *next != current) {
                    key_change(next, window, cx);
                }

                cx.stop_propagation();
            })
            .child(
                div()
                    .flex_1()
                    .h(TRACK)
                    .rounded_full()
                    .bg(theme.track)
                    .child(div().h_full().w(relative(position)).rounded_full().bg(theme.brand)),
            )
            .child(
                div()
                    .absolute()
                    .top(px((HEIGHT.to_f64() as f32 - THUMB) / 2.0))
                    .left(relative(position))
                    .ml(px(-THUMB * position))
                    .size(px(THUMB))
                    .rounded_full()
                    .bg(theme.knob)
                    .border(THUMB_BORDER)
                    .border_color(theme.brand)
                    .shadow(vec![halo]),
            )
            .child(
                canvas(
                    move |element_bounds, _, cx| capture.update(cx, |stored, _| *stored = Some(element_bounds)),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn positions_map_to_the_nearest_stop() {
        let bounds = Some(Bounds::new(point(px(100.), px(0.)), size(px(118.), px(24.))));
        let at = |x: f32| stop_at(point(px(x), px(12.)), bounds, 6);

        assert_eq!(at(0.), Some(0));
        assert_eq!(at(109.), Some(0));
        assert_eq!(at(155.), Some(2));
        assert_eq!(at(400.), Some(5));
        assert_eq!(stop_at(point(px(0.), px(0.)), None, 6), None);
    }
}
