//! SA-056 redo (REQ-056, revised 2026-12-05): integration tests for the
//! revised acceptance criteria.
//!
//! - AC-056-01 (revised): interactive prompt shows the `--name` name — verified
//!   under a real pty (`script(1)`), not a pipe.
//! - AC-056-02 (revised): after `ommd --name X --session-id <uuid>`, the session
//!   store record's `name` field is `X` (verified by reading the store directly).
//! - AC-056-03: terminal title escape (OSC 0) contains the name.
//! - AC-056-04: remote-control ("cloud") mode passes `--name` to the remote
//!   session naming. Verified against a local mock: the test spawns
//!   `ommd --remote-control --name <name>` bound to 127.0.0.1, connects as a
//!   client, and asserts the handshake carries the name. No real/remote
//!   endpoint is ever contacted.
//!
//! All model traffic goes to local mock endpoints; HOME and OMD_SESSIONS_DIR
//! are isolated per test.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use assert_cmd::Command as AssertCommand;
use predicates::prelude::*;

mod common;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-sa056-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create isolated dir");
    dir
}

fn ommd(sessions_dir: &Path) -> AssertCommand {
    let mut cmd = AssertCommand::cargo_bin("ommd").unwrap();
    cmd.env("OMD_SESSIONS_DIR", sessions_dir);
    common::with_mock_env(&mut cmd);
    cmd
}

// AC-056-01 (revised): the interactive prompt renders the `--name` name.
// Runs under a real pty via util-linux `script -qec`.
#[test]
fn ac_056_01_interactive_prompt_shows_name_under_pty() {
    let home = isolated_dir("pty-home");
    let sessions = isolated_dir("pty-sessions");
    let output = Command::new("script")
        .arg("-qec")
        .arg(format!("{BIN} --name mysession --interactive"))
        .arg("/dev/null")
        .env("HOME", &home)
        .env("OMD_SESSIONS_DIR", &sessions)
        .env("ANTHROPIC_BASE_URL", "http://127.0.0.1:1") // never reached: /exit before any model call
        .env("ANTHROPIC_AUTH_TOKEN", "test-fake-token")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("OMD_SETTINGS_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child.stdin.take().unwrap().write_all(b"/exit\n")?;
            child.wait_with_output()
        })
        .expect("run ommd under a pty via script(1)");
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(
        out.contains("[mysession] > "),
        "interactive prompt must show the session name, got: {out:?}"
    );
}

// AC-056-03: terminal title carries the name (OSC 0 ... ST).
// Checked on the --session-id path, which prints the escape before any model call.
#[test]
fn ac_056_03_terminal_title_contains_name() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440200";
    ommd(dir.path())
        .args(["--name", "mysession", "--session-id", uuid, "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\x1b]0;mysession\x1b\\"));
}

// AC-056-02 (revised): the session store record's `name` field equals --name.
#[test]
fn ac_056_02_session_store_name_persisted() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440201";
    ommd(dir.path())
        .args(["--name", "mysession", "--session-id", uuid, "--print", "test"])
        .assert()
        .success();

    let raw = std::fs::read_to_string(dir.path().join(format!("{uuid}.json")))
        .expect("session store file must exist");
    let record: serde_json::Value = serde_json::from_str(&raw).expect("store file must be valid JSON");
    assert_eq!(
        record.get("name").and_then(|v| v.as_str()),
        Some("mysession"),
        "store record name must equal --name, got: {raw}"
    );
}

// AC-056-04: remote-control ("cloud") mode names the session after --name.
// Mock endpoint only: a local TCP client handshakes with the spawned
// `ommd --remote-control` server and reads the session name off the wire.
#[test]
fn ac_056_04_remote_control_session_named_via_handshake() {
    // Reserve an ephemeral port, then release it for the server to bind.
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("bind ephemeral port")
        .local_addr()
        .expect("local addr")
        .port();

    let home = isolated_dir("rc-home");
    let sessions = isolated_dir("rc-sessions");
    let mut child = Command::new(BIN)
        .arg("--remote-control")
        .arg("--name")
        .arg("mysession")
        .env("HOME", &home)
        .env("OMD_SESSIONS_DIR", &sessions)
        .env("OMD_REMOTE_KEYS", "test-key")
        .env("OMD_REMOTE_BIND", format!("127.0.0.1:{port}"))
        .env("ANTHROPIC_BASE_URL", "http://127.0.0.1:1") // no model call expected
        .env("ANTHROPIC_AUTH_TOKEN", "test-fake-token")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("OMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd --remote-control");

    // Wait for the server to accept connections (deadline 15s).
    let deadline = Instant::now() + Duration::from_secs(15);
    let stream = loop {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(s) => break s,
            Err(_) => {
                assert!(Instant::now() < deadline, "remote-control server did not start within 15s");
                if let Some(status) = child.try_wait().expect("try_wait") {
                    panic!("ommd --remote-control exited early with {status}");
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    };

    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    let mut writer = stream;
    writer.write_all(b"AUTH test-key\n").expect("send auth");
    writer.flush().expect("flush auth");
    let mut line = String::new();
    reader.read_line(&mut line).expect("read handshake response");

    let _ = child.kill();
    let _ = child.wait();

    assert_eq!(
        line.trim(),
        "OK mysession",
        "remote-control handshake must carry the --name session name, got: {line:?}"
    );
}
