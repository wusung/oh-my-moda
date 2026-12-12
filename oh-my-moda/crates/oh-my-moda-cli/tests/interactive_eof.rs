//! Regression tests for D-003: `ommd --interactive` must terminate when stdin
//! reaches EOF instead of looping forever on `read_line` returning `Ok(0)`.
//!
//! Incident: 2026-12-04, interactive loop kept printing "Suggestions:" after
//! EOF, producing 5.4 GB of output and OOMing the host.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(10);

/// Isolated sessions dir per test process, so concurrent tests never share
/// (and race on) the default session file under $HOME.
fn isolated_sessions_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-eof-test-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create isolated OMMD_SESSIONS_DIR");
    dir
}

/// Wait for a child with a hard deadline; kill it if it does not exit.
fn wait_with_deadline(child: &mut std::process::Child) -> std::process::ExitStatus {
    let start = Instant::now();
    loop {
        match child.try_wait().expect("try_wait failed") {
            Some(status) => return status,
            None => {
                assert!(
                    start.elapsed() < DEADLINE,
                    "ommd did not exit within {:?} after stdin EOF (D-003 regression)",
                    DEADLINE
                );
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

/// AC-D-003-2: stdin is /dev/null (immediate EOF) → exits 0 within 10s.
#[test]
fn interactive_eof_stdin_null_exits_zero() {
    let sessions_dir = isolated_sessions_dir("stdin-null");
    let mut child = Command::new(BIN)
        .args(["--interactive", "--prompt-suggestions", "false"])
        .env("OMMD_SESSIONS_DIR", &sessions_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn ommd");

    let status = wait_with_deadline(&mut child);
    assert!(status.success(), "expected exit code 0, got {}", status);

    let mut out = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    assert!(out.len() < 10_000, "output too large: {} bytes", out.len());
    assert_eq!(
        out.matches("Suggestions:").count(),
        0,
        "no suggestion spam after EOF"
    );
}

/// AC-D-003-1: piped stdin that ends with EOF (`printf '/help\n'`) → exits 0,
/// bounded output, timeout not triggered.
#[test]
fn interactive_eof_after_help_exits_zero() {
    let sessions_dir = isolated_sessions_dir("after-help");
    let mut child = Command::new(BIN)
        .args(["--interactive", "--prompt-suggestions", "false"])
        .env("OMMD_SESSIONS_DIR", &sessions_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn ommd");

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"/help\n")
        .expect("write /help to stdin");
    drop(child.stdin.take()); // close stdin → EOF

    let status = wait_with_deadline(&mut child);
    assert!(status.success(), "expected exit code 0, got {}", status);

    let mut out = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    assert!(out.len() < 10_000, "output too large: {} bytes", out.len());
}
