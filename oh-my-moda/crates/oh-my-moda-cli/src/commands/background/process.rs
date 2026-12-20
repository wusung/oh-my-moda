//! Process control for background sessions (REQ-104): liveness checks and
//! terminating a session's process group (supervisor + worker).
//! D-071: signals are gated on the record still running and on the pid still
//! being the recorded process (`identity::same_process`).

use super::identity::same_process;
use super::store::BackgroundSessionRecord;
use std::time::{Duration, Instant};

/// True when a process with `pid` exists (EPERM still means it exists).
#[cfg(unix)]
pub(crate) fn alive(pid: i32) -> bool {
    if pid <= 0 {
        return false;
    }
    // SAFETY: signal 0 only performs the existence/permission check.
    if unsafe { libc::kill(pid, 0) } == 0 {
        return true;
    }
    std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(not(unix))]
pub(crate) fn alive(_pid: i32) -> bool {
    false
}

/// Stop the session's processes: SIGTERM to its process group (only when the
/// verified supervisor is still in the recorded group) or to the pid, then SIGKILL after
/// a grace period. Records that are no longer running, or whose pid is now
/// another process, are not signalled. Returns true when a live process was
/// signalled.
#[cfg(unix)]
pub(crate) fn terminate(record: &BackgroundSessionRecord) -> bool {
    if record.status != "running" || record.exit_code.is_some() {
        return false;
    }
    let Some(pid) = record.pid.filter(|p| same_process(*p, record.pid_start)) else {
        return false;
    };
    // SAFETY: getpgrp has no preconditions.
    let own_group = unsafe { libc::getpgrp() };
    // daemonize forks again after setsid, so the supervisor is not the group
    // leader; the group is safe to signal while the verified supervisor is
    // still a member (a live member keeps the pgid number from being reused).
    // SAFETY: getpgid only queries the group of a verified pid.
    let current = unsafe { libc::getpgid(pid) };
    let group = record.pgid.filter(|g| *g == current && *g > 1 && *g != own_group);
    let send = |sig: libc::c_int| match group {
        // SAFETY: plain signal delivery to a verified pid / process group it leads.
        Some(g) => unsafe { libc::killpg(g, sig) },
        None => unsafe { libc::kill(pid, sig) },
    };
    send(libc::SIGTERM);
    if !wait_gone(pid, record.pid_start, Duration::from_secs(3)) {
        send(libc::SIGKILL);
        wait_gone(pid, record.pid_start, Duration::from_secs(2));
    }
    true
}

#[cfg(not(unix))]
pub(crate) fn terminate(_record: &BackgroundSessionRecord) -> bool {
    false
}

/// Wait until `pid` is no longer the recorded process (exited, or reused).
#[cfg(unix)]
fn wait_gone(pid: i32, recorded: Option<u64>, limit: Duration) -> bool {
    wait_until(limit, || !same_process(pid, recorded))
}

/// Wait until `pred` holds or `limit` elapses; returns whether it held.
pub(crate) fn wait_until(limit: Duration, mut pred: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if pred() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    pred()
}
