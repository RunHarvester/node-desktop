//! The performance overlay: a small block in the corner of the window with the frames per second, the time of
//! the last frame, the CPU of the process and its memory. It exists only when `RH_NODE_DEBUG_OVERLAY=1`; otherwise
//! there is no view, no timer and no frame of its own, and the window root pays one branch per render.
//!
//! "Frames" are renders of the window root (the same count as the `rh_node_app::frames` trace). The block redraws once
//! a second, from a timer created with it; that redraw is not counted, so an idle window reads 0 FPS. The overlay
//! catches no mouse input and lies in the bottom-right corner, clear of the title bar's control areas.

use std::{
    cell::Cell,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use gpui::{Context, Div, Rgba, Window, canvas, div, prelude::*, px};

use crate::{
    fonts,
    process_stats::{self, Usage},
    theme::{RADIUS_CONTROL, TEXT_LABEL, Theme},
};

const ENV_OVERLAY: &str = "RH_NODE_DEBUG_OVERLAY";
const REFRESH: Duration = Duration::from_secs(1);
const MARGIN: f32 = 8.;
const BACKDROP_ALPHA: f32 = 0.94;
const MEGABYTE: f64 = 1024. * 1024.;
const NO_READING: &str = "—";

pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();

    *ON.get_or_init(|| std::env::var(ENV_OVERLAY).is_ok_and(|value| value == "1"))
}

static FRAMES: AtomicU64 = AtomicU64::new(0);
static LAST_FRAME_MICROS: AtomicU64 = AtomicU64::new(0);
/// Set just before the overlay redraws itself, so the render that follows is not counted as the app's.
static OWN_REDRAW: AtomicBool = AtomicBool::new(false);

thread_local! {
    static FRAME_STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Called at the start of every render of the window root; false for the overlay's own once-a-second redraw, which
/// is nobody's frame (the trace of renders skips it too).
pub fn root_rendered() -> bool {
    if !enabled() {
        return true;
    }

    if OWN_REDRAW.swap(false, Ordering::Relaxed) {
        FRAME_STARTED.set(None);
        return false;
    }

    FRAMES.fetch_add(1, Ordering::Relaxed);
    FRAME_STARTED.set(Some(Instant::now()));
    true
}

/// Called when the overlay itself is painted, the last thing a frame paints: render, layout and paint are over.
fn frame_painted() {
    if let Some(started) = FRAME_STARTED.take() {
        LAST_FRAME_MICROS.store(started.elapsed().as_micros() as u64, Ordering::Relaxed);
    }
}

pub struct DebugOverlay {
    fps: f64,
    frame_ms: f64,
    cpu_percent: Option<f64>,
    usage: Option<Usage>,
    frames_seen: u64,
    last_read: (Instant, Option<Duration>),
}

impl DebugOverlay {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH).await;

                if this.update(cx, |this, cx| this.refresh(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();

        let usage = process_stats::read();

        Self {
            fps: 0.,
            frame_ms: 0.,
            cpu_percent: None,
            frames_seen: FRAMES.load(Ordering::Relaxed),
            last_read: (Instant::now(), usage.map(|usage| usage.cpu)),
            usage,
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_read.0).as_secs_f64();
        let frames = FRAMES.load(Ordering::Relaxed);
        let usage = process_stats::read();

        self.fps = (frames - self.frames_seen) as f64 / elapsed;
        self.frames_seen = frames;
        self.frame_ms = LAST_FRAME_MICROS.load(Ordering::Relaxed) as f64 / 1000.;
        self.cpu_percent = match (self.last_read.1, usage) {
            (Some(before), Some(usage)) => Some(100. * usage.cpu.saturating_sub(before).as_secs_f64() / elapsed),
            _ => None,
        };
        self.last_read = (now, usage.map(|usage| usage.cpu));
        self.usage = usage;

        OWN_REDRAW.store(true, Ordering::Relaxed);
        cx.notify();
    }

    fn line(label: &str, value: String, theme: &Theme) -> Div {
        div()
            .flex()
            .justify_between()
            .gap_3()
            .child(div().text_color(theme.text_3).child(label.to_owned()))
            .child(value)
    }
}

impl Render for DebugOverlay {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let megabytes = |bytes: u64| format!("{:.1} MB", bytes as f64 / MEGABYTE);
        let (working_set, private) = self.usage.map_or_else(
            || (NO_READING.to_owned(), NO_READING.to_owned()),
            |usage| (megabytes(usage.working_set), megabytes(usage.private)),
        );
        let cpu = self
            .cpu_percent
            .map_or_else(|| NO_READING.to_owned(), |percent| format!("{percent:.1} %"));

        div()
            .absolute()
            .right(px(MARGIN))
            .bottom(px(MARGIN))
            .w(px(150.))
            .flex()
            .flex_col()
            .px_2()
            .py_1p5()
            .rounded(RADIUS_CONTROL)
            .border_1()
            .border_color(theme.border)
            .bg(Rgba {
                a: BACKDROP_ALPHA,
                ..theme.raised
            })
            .font_family(fonts::MONO)
            .text_size(TEXT_LABEL)
            .text_color(theme.text)
            .child(Self::line("FPS", format!("{:.1}", self.fps), &theme))
            .child(Self::line("frame", format!("{:.1} ms", self.frame_ms), &theme))
            .child(Self::line("CPU", cpu, &theme))
            .child(Self::line("WS", working_set, &theme))
            .child(Self::line("private", private, &theme))
            .child(
                canvas(|_, _, _| (), |_, _, _, _| frame_painted())
                    .absolute()
                    .size_full(),
            )
    }
}
