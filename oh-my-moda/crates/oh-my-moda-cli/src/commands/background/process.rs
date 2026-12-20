//! Process control for background sessions (REQ-104): liveness checks and
//! terminating a session's process group (supervisor + worker).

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

/// Stop the session's processes: SIGTERM to its process group (or the pid when
/// no safe group is known), then SIGKILL after a grace period. Returns true when
/// a live process was signalled.
#[cfg(unix)]
pub(crate) fn terminate(record: &BackgroundSessionRecord) -> bool {
    let Some(pid) = record.pid.filter(|p| alive(*p)) else {
        return false;
    };
    // SAFETY: getpgrp has no preconditions.
    let own_group = unsafe { libc::getpgrp() };
    let group = record.pgid.filter(|g| *g > 1 && *g != own_group);
    let send = |sig: libc::c_int| match group {
        // SAFETY: plain signal delivery to a pid / process group we recorded.
        Some(g) => unsafe { libc::killpg(g, sig) },
        None => unsafe { libc::kill(pid, sig) },
    };
    send(libc::SIGTERM);
    if !wait_gone(pid, Duration::from_secs(3)) {
        send(libc::SIGKILL);
        wait_gone(pid, Duration::from_secs(2));
    }
    true
}

#[cfg(not(unix))]
pub(crate) fn terminate(_record: &BackgroundSessionRecord) -> bool {
    false
}

#[cfg(unix)]
fn wait_gone(pid: i32, limit: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if !alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    !alive(pid)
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
