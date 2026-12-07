//! The live speed chart: download and upload as two 2px lines over faint areas on one scale, with horizontal grid
//! lines. Each new sample slides the series left instead of jumping; the first sample sits one step
//! left of the frame, so the line slides out under the left edge.

use gpui::{
    App, Bounds, Hsla, PathBuilder, Pixels, Point, Rgba, Window, canvas, div, fill, point, prelude::*, px, size,
};

use super::motion::Tween;
use crate::theme::Theme;

const LINE_WIDTH: Pixels = px(2.);
const AREA_OPACITY: f32 = 0.08;
const GRID_LINES: usize = 4;
const HEADROOM: f32 = 0.88;
const SCROLL: std::time::Duration = std::time::Duration::from_millis(600);

struct Scroll {
    seq: u64,
    tween: Tween,
}

/// How far the series still has to slide (1 → 0) since sample `seq` arrived.
fn scroll_offset(seq: u64, window: &mut Window, cx: &mut App) -> f32 {
    let state = window.use_keyed_state("live-chart-scroll", cx, |_, _| Scroll {
        seq,
        tween: Tween::new(0.0, SCROLL),
    });

    state.update(cx, |scroll, _| {
        if scroll.seq != seq {
            scroll.seq = seq;
            scroll.tween.replay(1.0, 0.0);
        }
    });
    state.read(cx).tween.sample(window)
}

/// One series: its samples (0..=1 of the shared scale) and colour.
pub struct Series {
    pub samples: Vec<f32>,
    pub colour: Rgba,
}

pub fn live_chart(
    series: Vec<Series>,
    seq: u64,
    live: bool,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let shift = if live { scroll_offset(seq, window, cx) } else { 0.0 };
    let grid: Hsla = theme.border_subtle.into();

    div().size_full().overflow_hidden().child(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                paint_grid(bounds, grid, window);

                if !live {
                    return;
                }

                // A flat zero line on the bottom edge reads as a border, so an idle series is not drawn at all.
                for series in series.iter().filter(|series| series.samples.len() >= 3) {
                    if series.samples.iter().all(|value| *value <= 0.0) {
                        continue;
                    }

                    let step = bounds.size.width / (series.samples.len() - 2) as f32;
                    let points: Vec<Point<Pixels>> = series
                        .samples
                        .iter()
                        .enumerate()
                        .map(|(index, value)| {
                            point(
                                bounds.left() + step * (index as f32 - 1.0 + shift),
                                bounds.bottom()
                                    - LINE_WIDTH
                                    - (bounds.size.height - LINE_WIDTH) * HEADROOM * value.clamp(0.0, 1.0),
                            )
                        })
                        .collect();
                    let area: Hsla = Rgba {
                        a: AREA_OPACITY,
                        ..series.colour
                    }
                    .into();

                    window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
                        paint_series(&points, bounds, area, series.colour.into(), window);
                    });
                }
            },
        )
        .size_full(),
    )
}

fn paint_grid(bounds: Bounds<Pixels>, colour: Hsla, window: &mut Window) {
    for line in 0..GRID_LINES {
        let y = bounds.top() + bounds.size.height * (line as f32 / GRID_LINES as f32);

        window.paint_quad(fill(
            Bounds::new(point(bounds.left(), y), size(bounds.size.width, px(1.))),
            colour,
        ));
    }
}

/// Quadratic segments through the midpoints keep the line smooth without overshooting zero.
fn smooth(builder: &mut PathBuilder, points: &[Point<Pixels>]) {
    for pair in points.windows(2) {
        let middle = point((pair[0].x + pair[1].x) / 2., (pair[0].y + pair[1].y) / 2.);

        builder.curve_to(middle, pair[0]);
    }

    if let Some(last) = points.last() {
        builder.line_to(*last);
    }
}

fn paint_series(points: &[Point<Pixels>], bounds: Bounds<Pixels>, area: Hsla, line: Hsla, window: &mut Window) {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return;
    };

    let mut fill_path = PathBuilder::fill();

    fill_path.move_to(point(first.x, bounds.bottom()));
    fill_path.line_to(*first);
    smooth(&mut fill_path, points);
    fill_path.line_to(point(last.x, bounds.bottom()));
    fill_path.close();

    let mut stroke = PathBuilder::stroke(LINE_WIDTH);

    stroke.move_to(*first);
    smooth(&mut stroke, points);

    for path in [
        fill_path.build().map(|path| (path, area)),
        stroke.build().map(|path| (path, line)),
    ] {
        match path {
            Ok((path, colour)) => window.paint_path(path, colour),
            Err(error) => tracing::debug!(%error, "live chart path"),
        }
    }
}
