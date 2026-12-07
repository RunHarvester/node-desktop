//! The process's own CPU time and memory, read for the debug overlay (`RH_NODE_DEBUG_OVERLAY=1`). Nothing here runs
//! unless the overlay asks.

use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub struct Usage {
    /// User plus kernel time since the process started.
    pub cpu: Duration,
    pub working_set: u64,
    /// Memory only this process holds (Windows "private bytes").
    pub private: u64,
}

/// `None` where the platform gives no reading: the overlay then shows a dash.
pub fn read() -> Option<Usage> {
    platform::read()
}

/// `utime` and `stime`, fields 14 and 15 of `/proc/self/stat`, which come after the command name in brackets.
#[cfg(any(target_os = "linux", test))]
fn cpu_ticks(stat: &str) -> Option<u32> {
    let mut fields = stat[stat.rfind(')')? + 1..].split_whitespace().skip(11);
    let user: u32 = fields.next()?.parse().ok()?;
    let system: u32 = fields.next()?.parse().ok()?;

    Some(user + system)
}

#[cfg(windows)]
mod platform {
    use std::mem::size_of;

    use windows::Win32::{
        Foundation::FILETIME,
        System::{
            ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX},
            Threading::{GetCurrentProcess, GetProcessTimes},
        },
    };

    use super::Usage;

    /// A `FILETIME` counts 100 ns.
    fn duration(time: FILETIME) -> std::time::Duration {
        std::time::Duration::from_nanos((u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime)) * 100)
    }

    pub fn read() -> Option<Usage> {
        // SAFETY: the pseudo handle of the current process is always valid; every out-pointer is a local that lives
        // through its call.
        unsafe {
            let process = GetCurrentProcess();
            let (mut created, mut exited, mut kernel, mut user) = Default::default();
            let mut memory = PROCESS_MEMORY_COUNTERS_EX::default();

            GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user).ok()?;
            GetProcessMemoryInfo(
                process,
                (&raw mut memory).cast::<PROCESS_MEMORY_COUNTERS>(),
                size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            )
            .ok()?;

            Some(Usage {
                cpu: duration(kernel) + duration(user),
                working_set: memory.WorkingSetSize as u64,
                private: memory.PrivateUsage as u64,
            })
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::{fs, time::Duration};

    use super::Usage;

    /// shortcut: assumes the usual 100 clock ticks a second instead of asking `sysconf`, and 4 KiB pages; upgrade
    /// with `libc` if a build ever runs on a kernel that differs.
    const TICK: Duration = Duration::from_millis(10);
    const PAGE: u64 = 4096;

    pub fn read() -> Option<Usage> {
        let ticks = super::cpu_ticks(&fs::read_to_string("/proc/self/stat").ok()?)?;
        let statm = fs::read_to_string("/proc/self/statm").ok()?;
        let mut pages = statm
            .split_whitespace()
            .skip(1)
            .filter_map(|field| field.parse::<u64>().ok());
        let (resident, shared) = (pages.next()?, pages.next()?);

        Some(Usage {
            cpu: TICK * ticks,
            working_set: resident * PAGE,
            private: resident.saturating_sub(shared) * PAGE,
        })
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use super::Usage;

    // shortcut: no reading on macOS yet, the overlay shows dashes; upgrade with `proc_pidinfo` / `getrusage` there.
    pub fn read() -> Option<Usage> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_cpu_time_is_read_past_a_command_name_with_spaces() {
        let stat = "42 (rh node app) S 1 42 42 0 -1 4194560 100 0 0 0 7 5 0 0 20 0 9 0 1000 1 2 3";

        assert_eq!(cpu_ticks(stat), Some(12));
        assert_eq!(cpu_ticks("garbage"), None);
    }
}
