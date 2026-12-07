use std::str::FromStr;

use clap::{Args, Subcommand};
use rh_node_core::{Limits, Node, ScheduleWindow};

const BITS_PER_BYTE: f64 = 8.0;
const BITS_PER_MEGABIT: f64 = 1_000_000.0;
const BYTES_PER_GIGABYTE: f64 = 1_000_000_000.0;
const OFF: &str = "off";

#[derive(Subcommand)]
pub enum LimitsAction {
    Show,
    /// Change some limits; the rest stay as they are. A running `rh-node run` picks them up after a restart.
    Set(SetLimits),
}

#[derive(Args)]
pub struct SetLimits {
    /// Megabits per second in each direction, or `off`.
    #[arg(long)]
    max_mbit: Option<Amount>,

    /// Gigabytes per day, both directions together, or `off`.
    #[arg(long)]
    daily_gb: Option<Amount>,

    /// Carry traffic only inside these windows; repeat for several, e.g. `--schedule "mon-fri 09:00-18:00"`.
    /// Replaces the current schedule.
    #[arg(long = "schedule")]
    schedule: Vec<ScheduleWindow>,

    /// Remove the schedule: carry traffic at any time.
    #[arg(long, conflicts_with = "schedule")]
    clear_schedule: bool,

    #[arg(long)]
    pause_on_battery: Option<bool>,

    #[arg(long)]
    pause_on_metered: Option<bool>,

    /// Megabits per second the node uploads, or `off`. 20 unless changed.
    #[arg(long)]
    upload_mbit: Option<WholeAmount>,

    /// Gigabytes per calendar month, both directions together, or `off`. The node pauses when it is used up.
    #[arg(long)]
    monthly_gb: Option<WholeAmount>,

    /// Carry QUIC (UDP 443). Off, browsers use TCP through this node.
    #[arg(long)]
    allow_udp: Option<bool>,

    /// Let your own tasks reach the private networks of this LAN (10/8, 172.16/12, 192.168/16); never loopback.
    #[arg(long)]
    allow_local_network: Option<bool>,
}

/// A positive number, or `off` for no limit.
#[derive(Clone, Copy)]
struct Amount(Option<f64>);

impl FromStr for Amount {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.eq_ignore_ascii_case(OFF) {
            return Ok(Self(None));
        }

        match text.parse::<f64>() {
            Ok(value) if value > 0.0 && value.is_finite() => Ok(Self(Some(value))),
            _ => Err(format!("expected a positive number or `{OFF}`")),
        }
    }
}

/// A whole positive number, or `off` for no limit (and `0` for none, where the setting counts zero as none).
#[derive(Clone, Copy)]
struct WholeAmount(Option<u32>);

impl FromStr for WholeAmount {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.eq_ignore_ascii_case(OFF) {
            return Ok(Self(None));
        }

        match text.parse::<u32>() {
            Ok(value) if value > 0 => Ok(Self(Some(value))),
            _ => Err(format!("expected a whole positive number or `{OFF}`")),
        }
    }
}

pub fn execute(node: &Node, action: LimitsAction) -> anyhow::Result<()> {
    if let LimitsAction::Set(change) = action {
        let mut limits = node.settings().limits;

        apply(&mut limits, change);
        node.set_limits(limits)?;
    }

    print(&node.settings().limits);

    Ok(())
}

fn apply(limits: &mut Limits, change: SetLimits) {
    if let Some(Amount(megabits)) = change.max_mbit {
        limits.max_bytes_per_sec = megabits.map(|value| ((value * BITS_PER_MEGABIT / BITS_PER_BYTE) as u64).max(1));
    }

    if let Some(Amount(gigabytes)) = change.daily_gb {
        limits.daily_cap_bytes = gigabytes.map(|value| ((value * BYTES_PER_GIGABYTE) as u64).max(1));
    }

    if let Some(WholeAmount(megabits)) = change.upload_mbit {
        // `off` is stored as 0, which the node reads as no limit.
        limits.upload_limit_mbps = megabits.unwrap_or(0);
    }

    if let Some(WholeAmount(gigabytes)) = change.monthly_gb {
        limits.monthly_limit_gb = gigabytes;
    }

    if let Some(allow) = change.allow_udp {
        limits.allow_udp = allow;
    }

    if let Some(allow) = change.allow_local_network {
        limits.allow_local_network = allow;
    }

    if change.clear_schedule {
        limits.schedule.clear();
    } else if !change.schedule.is_empty() {
        limits.schedule = change.schedule;
    }

    if let Some(pause) = change.pause_on_battery {
        limits.pause_on_battery = pause;
    }

    if let Some(pause) = change.pause_on_metered {
        limits.pause_on_metered = pause;
    }
}

pub fn print(limits: &Limits) {
    let speed = limits.max_bytes_per_sec.map_or(OFF.to_owned(), |bytes| {
        format!("{:.1} Mbit/s", bytes as f64 * BITS_PER_BYTE / BITS_PER_MEGABIT)
    });
    let daily = limits.daily_cap_bytes.map_or(OFF.to_owned(), |bytes| {
        format!("{:.1} GB", bytes as f64 / BYTES_PER_GIGABYTE)
    });
    let upload = match limits.upload_limit_mbps {
        0 => OFF.to_owned(),
        megabits => format!("{megabits} Mbit/s"),
    };
    let monthly = limits
        .monthly_limit_gb
        .map_or(OFF.to_owned(), |gigabytes| format!("{gigabytes} GB"));
    let schedule = if limits.schedule.is_empty() {
        "any time".to_owned()
    } else {
        limits
            .schedule
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ")
    };

    println!("  Max speed:        {speed} each way");
    println!("  Upload limit:     {upload}");
    println!("  Daily cap:        {daily}");
    println!("  Monthly cap:      {monthly}");
    println!("  Schedule:         {schedule}");
    println!("  Pause on battery: {}", limits.pause_on_battery);
    println!("  Pause on metered: {}", limits.pause_on_metered);
    println!("  UDP (QUIC):       {}", on_off(limits.allow_udp));
    println!("  Local network:    {}", on_off(limits.allow_local_network));
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Parser)]
    struct Harness {
        #[command(flatten)]
        set: SetLimits,
    }

    fn applied(arguments: &[&str]) -> Limits {
        let mut limits = Limits::default();

        apply(
            &mut limits,
            Harness::parse_from(std::iter::once("test").chain(arguments.iter().copied())).set,
        );
        limits
    }

    #[test]
    fn converts_units_and_parses_schedules() {
        let limits = applied(&[
            "--max-mbit",
            "8",
            "--daily-gb",
            "5",
            "--schedule",
            "mon-fri 09:00-18:00",
        ]);

        assert_eq!(limits.max_bytes_per_sec, Some(1_000_000));
        assert_eq!(limits.daily_cap_bytes, Some(5_000_000_000));
        assert_eq!(limits.schedule.len(), 1);
    }

    #[test]
    fn the_owner_switches_and_volume_limits_are_set_and_off_clears_them() {
        let limits = applied(&[
            "--upload-mbit",
            "5",
            "--monthly-gb",
            "300",
            "--allow-udp",
            "false",
            "--allow-local-network",
            "true",
        ]);

        assert_eq!(
            (
                limits.upload_limit_mbps,
                limits.monthly_limit_gb,
                limits.allow_udp,
                limits.allow_local_network
            ),
            (5, Some(300), false, true)
        );

        let mut limits = limits;

        apply(
            &mut limits,
            Harness::parse_from(["test", "--upload-mbit", "off", "--monthly-gb", "off"]).set,
        );

        assert_eq!((limits.upload_limit_mbps, limits.monthly_limit_gb), (0, None));
        assert!(Harness::try_parse_from(["test", "--monthly-gb", "0"]).is_err());
    }

    #[test]
    fn off_removes_a_limit_and_flags_toggle_pauses() {
        let mut limits = Limits {
            max_bytes_per_sec: Some(1),
            ..Limits::default()
        };

        apply(
            &mut limits,
            Harness::parse_from(["test", "--max-mbit", "off", "--pause-on-battery", "false"]).set,
        );

        assert_eq!(limits.max_bytes_per_sec, None);
        assert!(!limits.pause_on_battery);
        assert!(Harness::try_parse_from(["test", "--daily-gb", "-1"]).is_err());
    }
}
