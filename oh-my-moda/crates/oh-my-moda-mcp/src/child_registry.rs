//! Process-wide registry of live stdio MCP server children.
//!
//! `kill_on_drop` only works when the `Child` is dropped, but ommd leaves via
//! `std::process::exit` on many paths (e.g. `-p` success) and dies from
//! SIGINT／SIGTERM／SIGHUP without running destructors. Every spawned server
//! is therefore recorded here (pid + stdin fd), and on process exit (`atexit`)
//! or on a terminating signal each one is shut down the MCP way: close its
//! stdin, wait a grace period, SIGTERM, wait, SIGKILL, reap.
//!
//! The table is a fixed array of atomics so the signal handler only touches
//! async-signal-safe state and calls (`open`, `dup2`, `close`, `kill`, `waitpid`, `nanosleep`).

use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::Duration;

const SLOTS: usize = 64;
/// Slot reserved while its fd is being written; never acted upon.
const RESERVED: i32 = -1;
/// Time a server gets to exit after its stdin closes, and again after SIGTERM.
pub(crate) const GRACE: Duration = Duration::from_millis(500);

struct Slot {
    pid: AtomicI32,
    stdin_fd: AtomicI32,
}

#[allow(clippy::declare_interior_mutable_const)]
const EMPTY: Slot = Slot {
    pid: AtomicI32::new(0),
    stdin_fd: AtomicI32::new(-1),
};
static TABLE: [Slot; SLOTS] = [EMPTY; SLOTS];
static INSTALL: Once = Once::new();
/// ommd is leaving; servers may still be connecting on other threads.
static EXITING: AtomicBool = AtomicBool::new(false);

/// Whether ommd is leaving: failures of servers it has just stopped are not worth reporting.
pub fn is_exiting() -> bool {
    EXITING.load(Ordering::SeqCst)
}

/// Record a live child. Installs the exit／signal hooks on first use. When the
/// table is full the child is simply not tracked (kill_on_drop still applies).
pub(crate) fn register(pid: u32, stdin_fd: i32) {
    INSTALL.call_once(install_hooks);
    let Ok(pid) = i32::try_from(pid) else { return };
    for slot in TABLE.iter() {
        if slot
            .pid
            .compare_exchange(0, RESERVED, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            slot.stdin_fd.store(stdin_fd, Ordering::SeqCst);
            slot.pid.store(pid, Ordering::SeqCst);
            // Started while `shutdown_all` was already going through the table.
            if is_exiting() {
                // SAFETY: pid is a child we have just spawned and not reaped.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
            return;
        }
    }
}

/// Stop tracking a child's stdin fd (its owner is closing it) but keep the
/// pid, so a later exit／signal still kills the child.
pub(crate) fn forget_stdin(pid: Option<u32>) {
    let Some(pid) = pid.and_then(|p| i32::try_from(p).ok()) else {
        return;
    };
    for slot in TABLE.iter() {
        if slot.pid.load(Ordering::SeqCst) == pid {
            slot.stdin_fd.store(-1, Ordering::SeqCst);
        }
    }
}

/// Forget a child: it was reaped, or its owner is about to drop it.
pub(crate) fn unregister(pid: Option<u32>) {
    let Some(pid) = pid.and_then(|p| i32::try_from(p).ok()) else {
        return;
    };
    for slot in TABLE.iter() {
        if slot.pid.load(Ordering::SeqCst) == pid {
            slot.stdin_fd.store(-1, Ordering::SeqCst);
            slot.pid.store(0, Ordering::SeqCst);
        }
    }
}

/// Synchronously shut down every registered child: close stdin, wait
/// `GRACE`, SIGTERM, wait `GRACE`, SIGKILL, reap. Called from `atexit` and
/// from the signal handler; safe to call more than once.
pub fn shutdown_all() {
    EXITING.store(true, Ordering::SeqCst);
    let mut live = [0i32; SLOTS];
    // SAFETY: open with a constant, NUL-terminated path.
    let null = unsafe { libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC) };
    for (i, slot) in TABLE.iter().enumerate() {
        let pid = slot.pid.load(Ordering::SeqCst);
        if pid <= 0
            || slot
                .pid
                .compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst)
                .is_err()
        {
            continue;
        }
        let fd = slot.stdin_fd.swap(-1, Ordering::SeqCst);
        if fd >= 0 && null >= 0 {
            // SAFETY: `fd` is the child's stdin pipe. Replacing it closes the pipe but keeps the
            // number valid: a task still running on another thread owns it and closes it once.
            unsafe { libc::dup2(null, fd) };
        }
        live[i] = pid;
    }
    if null >= 0 {
        // SAFETY: opened above and used nowhere else.
        unsafe { libc::close(null) };
    }
    if wait_all(&mut live, GRACE) {
        return;
    }
    signal_all(&live, libc::SIGTERM);
    if wait_all(&mut live, GRACE) {
        return;
    }
    signal_all(&live, libc::SIGKILL);
    wait_all(&mut live, GRACE);
}

fn signal_all(live: &[i32], sig: i32) {
    for &pid in live.iter().filter(|p| **p > 0) {
        // SAFETY: pid is a child we spawned and have not reaped yet.
        unsafe { libc::kill(pid, sig) };
    }
}

/// Reap children until all are gone or `limit` elapses. Returns true when
/// none is left. A pid that is no longer our child (ECHILD) counts as gone.
fn wait_all(live: &mut [i32], limit: Duration) -> bool {
    let step = Duration::from_millis(10);
    let mut waited = Duration::ZERO;
    loop {
        for pid in live.iter_mut().filter(|p| **p > 0) {
            // SAFETY: plain waitpid on our own child pid.
            let r = unsafe { libc::waitpid(*pid, std::ptr::null_mut(), libc::WNOHANG) };
            if r == *pid || r < 0 {
                *pid = 0;
            }
        }
        if live.iter().all(|p| *p <= 0) {
            return true;
        }
        if waited >= limit {
            return false;
        }
        let ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: step.as_nanos() as libc::c_long,
        };
        // SAFETY: nanosleep is async-signal-safe; remaining time is not needed.
        unsafe { libc::nanosleep(&ts, std::ptr::null_mut()) };
        waited += step;
    }
}

extern "C" fn on_exit() {
    shutdown_all();
}

extern "C" fn on_signal(sig: libc::c_int) {
    shutdown_all();
    // SAFETY: restore the default action and re-raise so ommd still dies
    // from the signal (same exit status as before this handler existed).
    unsafe {
        libc::signal(sig, libc::SIG_DFL);
        libc::raise(sig);
    }
}

fn install_hooks() {
    // SAFETY: registering a plain extern "C" fn with atexit.
    unsafe { libc::atexit(on_exit) };
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        install_signal(sig);
    }
}

/// Install `on_signal` only where the action is still the default, so a
/// handler someone else installed (or an inherited SIG_IGN) is left alone.
fn install_signal(sig: libc::c_int) {
    // SAFETY: sigaction query then install with a zeroed, filled-in struct.
    unsafe {
        let mut old: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(sig, std::ptr::null(), &mut old) != 0
            || old.sa_sigaction != libc::SIG_DFL
        {
            return;
        }
        let mut new: libc::sigaction = std::mem::zeroed();
        new.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        libc::sigemptyset(&mut new.sa_mask);
        libc::sigaction(sig, &new, std::ptr::null_mut());
    }
}
