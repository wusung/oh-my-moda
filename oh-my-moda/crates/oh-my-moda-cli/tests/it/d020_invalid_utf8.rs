//! D-020: on a non-TTY stdin, invalid UTF-8 in interactive input keeps the
//! explicit error (exit 1); it is not silently swallowed. The TTY policy
//! (warn and discard) is covered by the `line_input` unit tests.

use std::io::Write;
use std::process::{Command, Stdio};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

#[test]
fn non_tty_invalid_utf8_exits_with_explicit_error() {
    let sessions_dir = tempfile::Builder::new()
        .prefix("ommd-d020-")
        .tempdir()
        .expect("create sessions dir");
    let mut child = Command::new(BIN)
        .args(["--interactive", "--prompt-suggestions", "false"])
        .env("OMMD_SESSIONS_DIR", sessions_dir.path())
        .env("OMMD_TRUST_WORKSPACE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd");
    // "中" (E4 B8 AD) with its last byte erased, as a TTY without IUTF8 leaves it.
    child.stdin.take().unwrap().write_all(b"\xe4\xb8\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("Error reading input"), "stderr: {stderr}");
    assert!(stderr.contains("valid UTF-8"), "stderr: {stderr}");
}
