//! Process identity checks for background sessions (D-071).
//!
//! A recorded pid/pgid may be reused by an unrelated process once the session
//! has ended. Before signalling or reporting a session as running, verify the
//! pid still belongs to the process the supervisor recorded:
//! - Linux: the kernel start time (`/proc/<pid>/stat` field 22, `starttime`)
//!   must equal the recorded `pid_start`; records without `pid_start` (older
//!   records) fall back to `/proc/<pid>/exe` being this same ommd binary.
//!   That link is unreadable for an ommd that hides itself (D-187), which then
//!   counts as another process: every such version also records `pid_start`,
//!   so a record without it can only belong to an older, readable ommd.
//! - Other platforms: no portable start time is read, so only liveness is
//!   checked (limitation: pid reuse cannot be detected there).

use super::process::alive;

/// `starttime` (field 22, clock ticks since boot) parsed from a
/// `/proc/<pid>/stat` line. The comm field (2) is parenthesised and may itself
/// contain spaces and `)`, so fields are split after the last `)`.
pub(crate) fn parse_starttime(stat: &str) -> Option<u64> {
    let rest = &stat[stat.rfind(')')? + 1..];
    // `rest` starts at field 3 (state); starttime is field 22.
    rest.split_whitespace().nth(19)?.parse().ok()
}

/// Start time of `pid` in clock ticks since boot; None when unavailable.
#[cfg(target_os = "linux")]
pub(crate) fn start_ticks(pid: i32) -> Option<u64> {
    if pid <= 0 {
        return None;
    }
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    parse_starttime(&stat)
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn start_ticks(_pid: i32) -> Option<u64> {
    None
}

/// True when `pid` is alive and is still the recorded process.
pub(crate) fn same_process(pid: i32, recorded: Option<u64>) -> bool {
    if !alive(pid) {
        return false;
    }
    match recorded {
        Some(ticks) => start_ticks(pid) == Some(ticks),
        None => same_executable(pid),
    }
}

/// Fallback for records without `pid_start`: `pid` runs this same ommd binary.
#[cfg(target_os = "linux")]
fn same_executable(pid: i32) -> bool {
    let theirs = std::fs::canonicalize(format!("/proc/{pid}/exe"));
    let ours = std::env::current_exe().and_then(std::fs::canonicalize);
    matches!((theirs, ours), (Ok(a), Ok(b)) if a == b)
}

/// Non-Linux limitation: no executable/start-time check, liveness only.
#[cfg(not(target_os = "linux"))]
fn same_executable(_pid: i32) -> bool {
    true
}

#[cfg(test)]
mod tests;
