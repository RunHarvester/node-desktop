//! Limits tab helpers: slider stops for speed and daily cap, and the weekly hour grid ↔ schedule windows.

use chrono::{NaiveDate, NaiveTime, Weekday};
use rh_node_core::{ScheduleWindow, state::HOURS_PER_DAY};

use rh_node_core::Limits;

use super::format::{BYTES_PER_GIGABYTE, BYTES_PER_MEGABIT_PER_SEC, format_bytes, format_speed_limit};
use crate::strings as s;

pub const DAYS_PER_WEEK: usize = 7;
pub const SPEED_PRESETS_MBIT: [u64; 7] = [1, 2, 5, 10, 20, 50, 100];
pub const CAP_PRESETS_GB: [u64; 7] = [1, 2, 5, 10, 20, 50, 100];
pub const UPLOAD_PRESETS_MBIT: [u64; 6] = [1, 5, 10, 20, 50, 100];
pub const MONTHLY_PRESETS_GB: [u64; 7] = [10, 50, 100, 250, 500, 1000, 2000];

/// Monday first, like the grid rows.
pub type WeekGrid = [[bool; HOURS_PER_DAY]; DAYS_PER_WEEK];

/// A Monday; any week works because windows only look at weekday and time.
const REFERENCE_MONDAY: Option<NaiveDate> = NaiveDate::from_ymd_opt(2024, 1, 1);

/// One line for the left pane: "20 Mbit/s · 10 GB a day · on a schedule", or "None".
pub fn limits_summary(limits: &Limits) -> String {
    let parts: Vec<String> = [
        limits.max_bytes_per_sec.map(format_speed_limit),
        limits.daily_cap_bytes.map(|cap| s::per_day(&format_bytes(cap))),
        limits
            .monthly_limit_gb
            .map(|gb| s::per_month(&format_gigabytes(gb.into()))),
        (!limits.schedule.is_empty()).then(|| s::LIMITS_ON_SCHEDULE.to_owned()),
        limits.allow_local_network.then(|| s::LIMITS_LAN_ON.to_owned()),
    ]
    .into_iter()
    .flatten()
    .collect();

    if parts.is_empty() {
        s::LIMITS_NONE.to_owned()
    } else {
        parts.join(" · ")
    }
}

pub fn speed_presets() -> Vec<u64> {
    SPEED_PRESETS_MBIT
        .iter()
        .map(|mbit| mbit * BYTES_PER_MEGABIT_PER_SEC)
        .collect()
}

pub fn cap_presets() -> Vec<u64> {
    CAP_PRESETS_GB.iter().map(|gb| gb * BYTES_PER_GIGABYTE).collect()
}

/// Upload speed stops, in Mbit/s as the core stores them; the last stop is "no limit" (0).
pub fn upload_presets() -> Vec<u64> {
    UPLOAD_PRESETS_MBIT.to_vec()
}

pub fn monthly_presets() -> Vec<u64> {
    MONTHLY_PRESETS_GB.to_vec()
}

/// What a slider stop means for a core field stored as a whole number.
pub fn narrow(limit: Option<u64>) -> Option<u32> {
    limit.and_then(|value| u32::try_from(value).ok())
}

pub fn format_upload(mbit: u64) -> String {
    format_speed_limit(mbit * BYTES_PER_MEGABIT_PER_SEC)
}

pub fn format_gigabytes(gb: u64) -> String {
    format_bytes(gb * BYTES_PER_GIGABYTE)
}

/// Slider stops: every preset, then "no limit" as the last stop.
pub fn stop_count(presets: &[u64]) -> usize {
    presets.len() + 1
}

/// The stop for a stored limit; a value between presets shows at the nearest preset below it.
pub fn stop_for(current: Option<u64>, presets: &[u64]) -> usize {
    match current {
        None => presets.len(),
        Some(value) => presets.iter().rposition(|preset| *preset <= value).unwrap_or(0),
    }
}

pub fn limit_at(stop: usize, presets: &[u64]) -> Option<u64> {
    presets.get(stop).copied()
}

/// An empty schedule means "always", so it shows as every hour on.
pub fn grid_from_schedule(schedule: &[ScheduleWindow]) -> WeekGrid {
    let mut grid = [[true; HOURS_PER_DAY]; DAYS_PER_WEEK];

    if schedule.is_empty() {
        return grid;
    }

    let Some(monday) = REFERENCE_MONDAY else {
        return grid;
    };

    for (offset, row) in grid.iter_mut().enumerate() {
        let date = monday + chrono::Days::new(offset as u64);

        for (hour, cell) in row.iter_mut().enumerate() {
            let at = date.and_time(hour_time(hour));

            *cell = schedule.iter().any(|window| window.contains(at));
        }
    }

    grid
}

/// One window per run of hours per day. `None` when no hour is on: the core has no "never" schedule.
pub fn schedule_from_grid(grid: &WeekGrid) -> Option<Vec<ScheduleWindow>> {
    let cells = grid.iter().flatten();

    if cells.clone().all(|on| *on) {
        return Some(Vec::new());
    }

    if !cells.clone().any(|on| *on) {
        return None;
    }

    let mut windows = Vec::new();

    for (offset, row) in grid.iter().enumerate() {
        let weekday = weekday_at(offset);
        let mut hour = 0;

        while hour < HOURS_PER_DAY {
            if !row[hour] {
                hour += 1;
                continue;
            }

            let start = hour;

            while hour < HOURS_PER_DAY && row[hour] {
                hour += 1;
            }

            windows.push(ScheduleWindow {
                days: vec![weekday],
                start: hour_time(start),
                // 24:00 is written as 00:00; `end <= start` reads as "until midnight".
                end: hour_time(hour % HOURS_PER_DAY),
            });
        }
    }

    Some(windows)
}

fn weekday_at(offset: usize) -> Weekday {
    (0..offset).fold(Weekday::Mon, |day, _| day.succ())
}

fn hour_time(hour: usize) -> NaiveTime {
    NaiveTime::from_hms_opt((hour % HOURS_PER_DAY) as u32, 0, 0).unwrap_or(NaiveTime::MIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_lists_only_the_limits_that_are_set() {
        assert_eq!(limits_summary(&Limits::default()), "None");

        let limits = Limits {
            max_bytes_per_sec: Some(20 * BYTES_PER_MEGABIT_PER_SEC),
            daily_cap_bytes: Some(10 * BYTES_PER_GIGABYTE),
            ..Limits::default()
        };

        assert_eq!(limits_summary(&limits), "20 Mbit/s · 10 GB a day");
    }

    #[test]
    fn summary_shows_the_monthly_volume_and_an_open_local_network() {
        let limits = Limits {
            monthly_limit_gb: Some(500),
            allow_local_network: true,
            ..Limits::default()
        };

        assert_eq!(limits_summary(&limits), "500 GB a month · local network on");
    }

    #[test]
    fn upload_and_monthly_stops_map_to_whole_core_values() {
        let upload = upload_presets();
        let monthly = monthly_presets();

        assert_eq!(narrow(limit_at(stop_for(Some(20), &upload), &upload)), Some(20));
        assert_eq!(narrow(limit_at(stop_count(&upload) - 1, &upload)), None);
        assert_eq!(stop_for(Some(300), &monthly), 3);
        assert_eq!(narrow(Some(u64::MAX)), None);
        assert_eq!(format_upload(20), "20 Mbit/s");
        assert_eq!(format_gigabytes(500), format_bytes(500 * BYTES_PER_GIGABYTE));
    }

    #[test]
    fn slider_stops_cover_presets_and_no_limit() {
        let presets = speed_presets();
        let ten = 10 * BYTES_PER_MEGABIT_PER_SEC;

        assert_eq!(stop_count(&presets), 8);
        assert_eq!(stop_for(None, &presets), 7);
        assert_eq!(limit_at(7, &presets), None);
        assert_eq!(stop_for(Some(ten), &presets), 3);
        assert_eq!(limit_at(3, &presets), Some(ten));
        assert_eq!(stop_for(Some(ten + 1), &presets), 3);
        assert_eq!(stop_for(Some(1), &presets), 0);
    }

    #[test]
    fn empty_schedule_is_every_hour_and_back() {
        let grid = grid_from_schedule(&[]);

        assert!(grid.iter().flatten().all(|on| *on));
        assert_eq!(schedule_from_grid(&grid), Some(Vec::new()));
    }

    #[test]
    fn grid_round_trips_through_schedule_windows() {
        let mut grid = [[false; HOURS_PER_DAY]; DAYS_PER_WEEK];

        for row in grid.iter_mut().take(5) {
            row[9..18].fill(true);
        }

        grid[5][22..].fill(true);
        grid[6][..7].fill(true);

        let windows = schedule_from_grid(&grid).unwrap();

        assert_eq!(windows.len(), 7);
        assert_eq!(grid_from_schedule(&windows), grid);
        assert_eq!(windows[5].end, hour_time(0));
    }

    #[test]
    fn reads_overnight_windows_from_the_cli_format() {
        let window: ScheduleWindow = "daily 23:00-07:00".parse().unwrap();
        let grid = grid_from_schedule(&[window]);

        assert!(grid[2][23] && grid[2][0] && grid[2][6]);
        assert!(!grid[2][7] && !grid[2][22]);
    }

    #[test]
    fn refuses_a_schedule_with_no_hours() {
        assert_eq!(schedule_from_grid(&[[false; HOURS_PER_DAY]; DAYS_PER_WEEK]), None);
    }

    #[test]
    fn weekdays_follow_grid_rows() {
        assert_eq!(weekday_at(0), Weekday::Mon);
        assert_eq!(weekday_at(6).num_days_from_monday(), 6);
    }
}
