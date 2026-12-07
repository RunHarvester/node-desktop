//! Number formatting for volumes and speeds. Decimal units, like the website ("5 GB").

const UNIT_STEP: f64 = 1000.0;
const BYTE_UNITS: [&str; 5] = ["B", "kB", "MB", "GB", "TB"];
/// Below this a value keeps one decimal ("1.8 GB"); above it, whole numbers ("140 MB").
const ONE_DECIMAL_BELOW: f64 = 10.0;
const BITS_PER_BYTE: f64 = 8.0;
const BITS_PER_MEGABIT: f64 = 1_000_000.0;

pub const BYTES_PER_MEGABIT_PER_SEC: u64 = 125_000;
pub const BYTES_PER_GIGABYTE: u64 = 1_000_000_000;

pub fn format_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0;

    while value >= UNIT_STEP && unit < BYTE_UNITS.len() - 1 {
        value /= UNIT_STEP;
        unit += 1;
    }

    if unit == 0 {
        return format!("{bytes} {}", BYTE_UNITS[0]);
    }

    format!("{} {}", trim_number(value), BYTE_UNITS[unit])
}

/// Megabits per second as a bare number; the unit is a separate label in the UI.
pub fn format_megabits(bytes_per_sec: u64) -> String {
    format!("{:.1}", bytes_per_sec as f64 * BITS_PER_BYTE / BITS_PER_MEGABIT)
}

pub fn format_speed_limit(bytes_per_sec: u64) -> String {
    format!("{} Mbit/s", bytes_per_sec / BYTES_PER_MEGABIT_PER_SEC)
}

const SECS_PER_MINUTE: u64 = 60;
const MINUTES_PER_HOUR: u64 = 60;
const HOURS_PER_DAY: u64 = 24;

/// How long something has lasted: "under a minute", "35 min", "2 h 14 min", "3 d 4 h".
pub fn format_duration(secs: u64) -> String {
    let minutes = secs / SECS_PER_MINUTE;
    let hours = minutes / MINUTES_PER_HOUR;
    let days = hours / HOURS_PER_DAY;

    match (days, hours, minutes) {
        (0, 0, 0) => "under a minute".to_owned(),
        (0, 0, minutes) => format!("{minutes} min"),
        (0, hours, minutes) => format!("{hours} h {} min", minutes % MINUTES_PER_HOUR),
        (days, hours, _) => format!("{days} d {} h", hours % HOURS_PER_DAY),
    }
}

/// How long ago something happened, coarse on purpose: "just now", "5 min ago", "2 h ago".
pub fn format_ago(secs: u64) -> String {
    match secs / SECS_PER_MINUTE {
        0 => "just now".to_owned(),
        minutes if minutes < MINUTES_PER_HOUR => format!("{minutes} min ago"),
        minutes => format!("{} h ago", minutes / MINUTES_PER_HOUR),
    }
}

fn trim_number(value: f64) -> String {
    if value >= ONE_DECIMAL_BELOW {
        return format!("{value:.0}");
    }

    let text = format!("{value:.1}");

    text.strip_suffix(".0").map(str::to_owned).unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_and_ages_read_naturally() {
        assert_eq!(format_duration(30), "under a minute");
        assert_eq!(format_duration(35 * 60), "35 min");
        assert_eq!(format_duration(2 * 3600 + 14 * 60), "2 h 14 min");
        assert_eq!(format_duration(3 * 86_400 + 4 * 3600), "3 d 4 h");
        assert_eq!(format_ago(20), "just now");
        assert_eq!(format_ago(5 * 60), "5 min ago");
        assert_eq!(format_ago(2 * 3600 + 59 * 60), "2 h ago");
    }

    #[test]
    fn formats_bytes_with_decimal_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(999), "999 B");
        assert_eq!(format_bytes(1_500), "1.5 kB");
        assert_eq!(format_bytes(140_000_000), "140 MB");
        assert_eq!(format_bytes(1_800_000_000), "1.8 GB");
        assert_eq!(format_bytes(5 * BYTES_PER_GIGABYTE), "5 GB");
        assert_eq!(format_bytes(u64::MAX), "18446744 TB");
    }

    #[test]
    fn formats_speeds_in_megabits() {
        assert_eq!(format_megabits(0), "0.0");
        assert_eq!(format_megabits(525_000), "4.2");
        assert_eq!(format_speed_limit(10 * BYTES_PER_MEGABIT_PER_SEC), "10 Mbit/s");
    }
}
