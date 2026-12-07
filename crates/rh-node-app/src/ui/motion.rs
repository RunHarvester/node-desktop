//! Transitions in the Control Center's timing: 120 ms for controls, 180 ms for state changes, 220 ms for panels,
//! all ease-out. A transition asks for frames only while it runs, so an untouched window draws nothing.

use std::time::{Duration, Instant};

use gpui::{App, ElementId, Entity, Rgba, Window};

pub const FAST: Duration = Duration::from_millis(120);
pub const DEFAULT: Duration = Duration::from_millis(180);
pub const PANEL: Duration = Duration::from_millis(220);
/// Hourly bars and meters move slower so a jump in volume reads as growth, not a flicker.
pub const DATA: Duration = Duration::from_millis(480);

/// `cubic-bezier(0.2, 0, 0, 1)` is close enough to a cubic ease-out at these durations.
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

pub fn mix(from: Rgba, to: Rgba, t: f32) -> Rgba {
    Rgba {
        r: lerp(from.r, to.r, t),
        g: lerp(from.g, to.g, t),
        b: lerp(from.b, to.b, t),
        a: lerp(from.a, to.a, t),
    }
}

/// A value that glides to its target.
pub struct Tween {
    from: f32,
    to: f32,
    started: Option<Instant>,
    duration: Duration,
}

impl Tween {
    pub fn new(value: f32, duration: Duration) -> Self {
        Self {
            from: value,
            to: value,
            started: None,
            duration,
        }
    }

    /// Starts gliding from wherever the value is now; `false` when the target did not change.
    pub fn set(&mut self, to: f32) -> bool {
        if to == self.to {
            return false;
        }

        self.from = self.value_at(Instant::now());
        self.to = to;
        self.started = Some(Instant::now());
        true
    }

    /// Restarts from `from`, used when the target stays the same but the content moved (a chart scroll).
    pub fn replay(&mut self, from: f32, to: f32) {
        self.from = from;
        self.to = to;
        self.started = Some(Instant::now());
    }

    fn progress(&self, now: Instant) -> f32 {
        match self.started {
            Some(started) => {
                (now.saturating_duration_since(started).as_secs_f32() / self.duration.as_secs_f32()).min(1.0)
            }
            None => 1.0,
        }
    }

    fn value_at(&self, now: Instant) -> f32 {
        lerp(self.from, self.to, ease_out(self.progress(now)))
    }

    /// The current value; keeps frames coming until the glide ends.
    pub fn sample(&self, window: &mut Window) -> f32 {
        let now = Instant::now();

        if self.progress(now) < 1.0 {
            window.request_animation_frame();
        }

        self.value_at(now)
    }
}

/// A tween that lives with an element across frames, keyed by `id` within the current view.
pub fn tween(
    id: impl Into<ElementId>,
    initial: f32,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Tween> {
    window.use_keyed_state(id, cx, |_, _| Tween::new(initial, duration))
}

/// Glides toward `target` and returns the value to draw this frame.
pub fn animated(id: impl Into<ElementId>, target: f32, duration: Duration, window: &mut Window, cx: &mut App) -> f32 {
    let state = tween(id, target, duration, window, cx);

    state.update(cx, |tween, _| tween.set(target));
    state.read(cx).sample(window)
}

/// Hover progress (0 → 1) for one element. Attach [`Hover::listener`] with `on_hover` on the same element.
pub struct Hover {
    pub t: f32,
    state: Entity<Tween>,
}

impl Hover {
    pub fn new(id: impl Into<ElementId>, duration: Duration, window: &mut Window, cx: &mut App) -> Self {
        let state = tween(id, 0.0, duration, window, cx);
        let t = state.read(cx).sample(window);

        Self { t, state }
    }

    pub fn listener(&self) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        let state = self.state.clone();

        move |hovered, _, cx| {
            state.update(cx, |tween, cx| {
                if tween.set(if *hovered { 1.0 } else { 0.0 }) {
                    cx.notify();
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_starts_and_ends_on_target() {
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
        assert!(ease_out(0.5) > 0.5);
    }

    #[test]
    fn retargeting_starts_from_the_current_value() {
        let mut tween = Tween::new(0.0, DEFAULT);

        assert!(tween.set(1.0));
        assert!(!tween.set(1.0));
        assert!(tween.value_at(Instant::now()) < 1.0);
        assert_eq!(tween.value_at(Instant::now() + DEFAULT), 1.0);
    }

    #[test]
    fn colours_mix_per_channel() {
        let mixed = mix(gpui::rgb(0x000000), gpui::rgb(0xffffff), 0.5);

        assert!((mixed.r - 0.5).abs() < f32::EPSILON);
    }
}
