//! Integration tests for REQ-041 / AC-041-01..03 (`ommd --ide`).
//!
//! Uses a fake `code` binary on PATH that records its invocations to a temp
//! file, so the test asserts a real subprocess call without depending on a
//! real IDE installation. The fallback path is tested with an empty PATH
//! directory.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn tmp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-ide-test-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

/// AC-041-01 / FR-041-03: with an IDE binary on PATH, `--ide --print "test"`
/// must actually invoke it (verified via the fake binary's invocation log).
#[test]
fn ide_flag_invokes_detected_code_binary() {
    let dir = tmp_dir("fake-code");
    let bin_dir = dir.join("bin");
    fs::create_dir_all(&bin_dir).expect("create bin dir");
    let log = dir.join("code-invocations.log");

    let script_path = bin_dir.join("code");
    fs::write(
        &script_path,
        format!("#!/bin/sh\necho \"$@\" >> \"{}\"\nexit 0\n", log.display()),
    )
    .expect("write fake code script");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755))
            .expect("chmod fake code script");
    }

    let output = Command::new(BIN)
        .args(["--ide", "--print", "test"])
        .env("PATH", &bin_dir)
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn ommd");

    assert!(
        output.status.success(),
        "expected exit 0, got {}; stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let log_contents =
        fs::read_to_string(&log).expect("fake `code` was not invoked (no invocation log)");
    assert!(
        !log_contents.trim().is_empty(),
        "fake `code` was invoked but the log is empty"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("test"),
        "stdout should contain the --print text, got: {}",
        stdout
    );
}

/// AC-041-02: with no IDE on PATH, `--ide --print "test"` must print the
/// fallback warning on stderr, still print the text, and exit 0.
#[test]
fn ide_flag_without_ide_falls_back() {
    let dir = tmp_dir("empty-path"); // empty directory: no IDE binaries

    let output = Command::new(BIN)
        .args(["--ide", "--print", "test"])
        .env("PATH", &dir)
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn ommd");

    assert!(
        output.status.success(),
        "expected exit 0, got {}; stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stdout.contains("test"),
        "stdout should contain the --print text, got: {}",
        stdout
    );
    assert!(
        stderr.contains("Falling back to terminal mode"),
        "stderr should contain the fallback warning, got: {}",
        stderr
    );
}
