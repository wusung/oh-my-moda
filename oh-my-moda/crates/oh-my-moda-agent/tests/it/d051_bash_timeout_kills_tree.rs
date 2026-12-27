// D-051 regression tests: on timeout BashTool must kill the whole process
// tree (Claude Code parity), not only the `sh` child. Grandchildren such as
// `cargo test` used to survive as orphans after the timeout fired.
#![cfg(unix)]

use oh_my_moda_agent::tool::{BashTool, Tool};
use serde_json::json;
use std::time::{Duration, Instant};
use crate::tool;

/// Both tests set the same value, so the shared env var never races.
fn set_one_second_timeout() {
    // SAFETY: every test in this binary writes the same value "1".
    unsafe { std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "1") };
}

fn alive(pid: libc::pid_t) -> bool {
    // SAFETY: signal 0 only checks existence/permission; nothing is sent.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Kills the grandchild on test exit if it is still alive, so a failing
/// assertion never leaves an orphan `sleep 300` behind.
struct Cleanup(Option<libc::pid_t>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        if let Some(pid) = self.0 {
            if alive(pid) {
                // SAFETY: pid was read from the pid file this test wrote.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
    }
}

#[tokio::test]
async fn timeout_kills_grandchild() {
    crate::isolated::isolated!();
    set_one_second_timeout();
    let tmp = tempfile::tempdir().unwrap();
    let pid_file = tmp.path().join("pid");
    let cmd = format!("sleep 300 & echo $! > {}; wait", pid_file.display());

    let start = Instant::now();
    let result = BashTool::new().invoke(json!({ "command": cmd })).await;
    assert!(result.is_err(), "expected timeout error, got: {result:?}");
    assert!(start.elapsed() < Duration::from_secs(10), "elapsed: {:?}", start.elapsed());

    let pid: libc::pid_t = std::fs::read_to_string(&pid_file)
        .expect("pid file written before timeout")
        .trim()
        .parse()
        .expect("pid file holds a pid");
    let mut cleanup = Cleanup(Some(pid));

    // The grandchild may briefly linger as a zombie until init reaps it.
    let deadline = Instant::now() + Duration::from_secs(3);
    while alive(pid) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let gone = !alive(pid);
    let errno = std::io::Error::last_os_error().raw_os_error();
    assert!(gone, "grandchild pid {pid} still alive after timeout");
    assert_eq!(errno, Some(libc::ESRCH), "kill(pid, 0) should fail with ESRCH");
    cleanup.0 = None;
}

#[tokio::test]
async fn normal_command_output_and_status_unchanged() {
    crate::isolated::isolated!();
    set_one_second_timeout();
    let out = BashTool::new()
        .invoke(json!({ "command": "echo out; echo err >&2; exit 3" }))
        .await
        .expect("quick command must not time out");
    assert_eq!(out["stdout"], "out\n");
    assert_eq!(out["stderr"], "err\n");
    assert_eq!(out["status"], 3);

    let ok = BashTool::new()
        .invoke(json!({ "command": "printf 'a|b' | tr '|' '-'" }))
        .await
        .unwrap();
    assert_eq!(ok["stdout"], "a-b");
    assert_eq!(ok["status"], 0);
}
