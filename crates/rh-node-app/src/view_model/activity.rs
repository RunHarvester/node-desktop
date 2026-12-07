//! `NodeStats` → the Activity tab. Built only from volume counters: there is no field a host could come from
//! and the tests below guard that no text ever looks like one.

use rh_node_core::{NodeStats, state::HOURS_PER_DAY};

use super::format::{format_bytes, format_megabits};
use crate::strings as s;

/// One sample per second: the live chart covers the last 30 seconds.
pub const LIVE_SAMPLES: usize = 30;
/// The chart also keeps the sample that is sliding out on the left, so the line leaves the frame instead of
/// leaving a gap that closes in.
pub const LIVE_HISTORY: usize = LIVE_SAMPLES + 1;
/// The live chart never zooms in below 1 Mbit/s, so idle noise stays flat.
const LIVE_SCALE_FLOOR: u64 = 125_000;

#[derive(Debug, Clone, PartialEq)]
pub struct HourBar {
    /// 0..=1 of the busiest hour today.
    pub fraction: f32,
    pub tooltip: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActivityView {
    pub download: String,
    pub upload: String,
    pub today: String,
    pub today_caption: String,
    /// Share of the daily cap used, when there is one.
    pub cap_fraction: Option<f32>,
    pub open_sessions: String,
    pub sessions_today: String,
    pub hours: Vec<HourBar>,
    pub has_hourly: bool,
    /// Download and upload speed for the last [`LIVE_SAMPLES`] seconds, 0..=1 of [`Self::live_top`]; both series
    /// share one scale so their heights compare.
    pub live_down: Vec<f32>,
    pub live_up: Vec<f32>,
    /// The chart's full scale in Mbit/s.
    pub live_top: String,
}

pub fn activity_view(stats: &NodeStats, daily_cap: Option<u64>, down: &[u64], up: &[u64]) -> ActivityView {
    let today = stats.bytes_today();
    let top = live_top(down).max(live_top(up));

    ActivityView {
        download: format_megabits(stats.speed_down_bytes_per_sec),
        upload: format_megabits(stats.speed_up_bytes_per_sec),
        today: format_bytes(today),
        today_caption: daily_cap.map_or_else(|| s::TODAY.to_owned(), |cap| s::of_cap_today(&format_bytes(cap))),
        cap_fraction: daily_cap.map(|cap| fraction(today, cap)),
        open_sessions: stats.active_sessions.to_string(),
        sessions_today: stats.sessions_today.to_string(),
        hours: hour_bars(&stats.hourly_bytes),
        has_hourly: stats.hourly_bytes.iter().any(|bytes| *bytes > 0),
        live_down: live_bars(down, top),
        live_up: live_bars(up, top),
        live_top: format_megabits(top),
    }
}

pub fn hour_fractions(hourly: &[u64; HOURS_PER_DAY]) -> [f32; HOURS_PER_DAY] {
    let busiest = hourly.iter().copied().max().unwrap_or(0);

    hourly.map(|bytes| fraction(bytes, busiest))
}

fn hour_bars(hourly: &[u64; HOURS_PER_DAY]) -> Vec<HourBar> {
    hour_fractions(hourly)
        .into_iter()
        .zip(hourly)
        .enumerate()
        .map(|(hour, (fraction, bytes))| HourBar {
            fraction,
            tooltip: format!("{hour:02}:00 · {}", format_bytes(*bytes)),
        })
        .collect()
}

fn live_top(samples: &[u64]) -> u64 {
    samples.iter().copied().max().unwrap_or(0).max(LIVE_SCALE_FLOOR)
}

fn live_bars(samples: &[u64], top: u64) -> Vec<f32> {
    samples.iter().map(|sample| fraction(*sample, top)).collect()
}

fn fraction(part: u64, whole: u64) -> f32 {
    if whole == 0 {
        return 0.0;
    }

    (part as f64 / whole as f64).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn busy_stats() -> NodeStats {
        let mut hourly = [0; HOURS_PER_DAY];

        hourly[2] = 210_000_000;
        hourly[13] = 105_000_000;

        NodeStats {
            speed_up_bytes_per_sec: 84_000,
            speed_down_bytes_per_sec: 525_000,
            bytes_today_up: 300_000_000,
            bytes_today_down: 1_500_000_000,
            sessions_today: 41,
            active_sessions: 7,
            hourly_bytes: hourly,
            last_session_at: None,
        }
    }

    #[test]
    fn scales_hourly_bars_to_the_busiest_hour() {
        let fractions = hour_fractions(&busy_stats().hourly_bytes);

        assert_eq!(fractions[2], 1.0);
        assert_eq!(fractions[13], 0.5);
        assert_eq!(fractions[0], 0.0);
        assert_eq!(hour_fractions(&[0; HOURS_PER_DAY]), [0.0; HOURS_PER_DAY]);
    }

    #[test]
    fn shows_speeds_volume_sessions_and_cap() {
        let view = activity_view(
            &busy_stats(),
            Some(5_000_000_000),
            &[0, 250_000, 500_000],
            &[0, 125_000, 0],
        );

        assert_eq!(view.download, "4.2");
        assert_eq!(view.upload, "0.7");
        assert_eq!(view.today, "1.8 GB");
        assert_eq!(view.today_caption, "Traffic today, of 5 GB");
        assert_eq!(view.cap_fraction, Some(0.36));
        assert_eq!((view.open_sessions.as_str(), view.sessions_today.as_str()), ("7", "41"));
        assert_eq!(view.hours[13].tooltip, "13:00 · 105 MB");
        assert_eq!(view.live_down, vec![0.0, 0.5, 1.0]);
        assert_eq!(view.live_up, vec![0.0, 0.25, 0.0]);
        assert_eq!(view.live_top, "4.0");
        assert!(view.has_hourly);
    }

    #[test]
    fn live_chart_does_not_magnify_idle_noise() {
        assert_eq!(live_bars(&[1_250, 0], live_top(&[1_250, 0])), vec![0.01, 0.0]);
    }

    /// Whatever the counters hold, the view carries volumes only.
    #[test]
    fn view_model_never_contains_hosts() {
        let view = activity_view(
            &busy_stats(),
            Some(5_000_000_000),
            &[525_000; LIVE_SAMPLES],
            &[0; LIVE_SAMPLES],
        );
        let text = format!("{view:?}");

        assert!(!super::super::looks_like_host(&text), "{text}");
    }
}
