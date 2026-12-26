//! REQ-208 / SA-212: `--remote-control-client <ADDR>` end-to-end tests.
//!
//! A fake in-process remote-control server (same line protocol as
//! `ommd --remote-control`: `AUTH <key>` → `OK <session>` | `UNAUTHORIZED`)
//! stands in for the real one, so no model endpoint is needed.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Output;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use assert_cmd::Command;

const KEY: &str = "sa212-test-key";

/// Start a fake server accepting one connection. It answers the handshake,
/// echoes `echo: <line>` plus the end-of-reply line (`\x04`) for each received
/// line, and reports what it read.
fn fake_server() -> (u16, mpsc::Receiver<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept");
        stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        tx.send(serve(stream)).ok();
    });
    (port, rx)
}

fn serve(stream: TcpStream) -> Vec<String> {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut writer = stream;
    let mut seen = Vec::new();
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return seen;
    }
    seen.push(line.trim_end().to_string());
    if line.trim_end() != format!("AUTH {KEY}") {
        let _ = writer.write_all(b"UNAUTHORIZED\n");
        return seen;
    }
    writer.write_all(b"OK sa212-session\n").unwrap();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return seen,
            Ok(_) => {
                let input = line.trim_end().to_string();
                writer.write_all(format!("echo: {input}\n\u{4}\n").as_bytes()).unwrap();
                seen.push(input);
            }
        }
    }
}

fn ommd(home: &std::path::Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home)
        .env_remove("OMMD_REMOTE_KEY")
        .env_remove("OMD_REMOTE_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env("OMMD_BASE_URL", "http://127.0.0.1:1")
        .timeout(Duration::from_secs(60));
    cmd
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn run_print(port: u16, key: Option<&str>) -> Output {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = ommd(home.path());
    if let Some(k) = key {
        cmd.env("OMMD_REMOTE_KEY", k);
    }
    cmd.args(["--remote-control-client", &format!("localhost:{port}"), "--print", "test"])
        .write_stdin("")
        .output()
        .unwrap()
}

/// AC-208-01 + AC-208-04: with $OMMD_REMOTE_KEY set the client connects,
/// sends the prompt over the protocol and prints the server's reply.
#[test]
fn ac_208_01_04_connects_and_relays_prompt() {
    let (port, rx) = fake_server();
    let out = run_print(port, Some(KEY));
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "stdout={stdout} stderr={}", text(&out.stderr));
    assert!(stdout.contains("Connected to remote control session: sa212-session"), "{stdout}");
    assert!(stdout.contains("echo: test"), "{stdout}");
    let seen = rx.recv_timeout(Duration::from_secs(20)).unwrap();
    assert_eq!(seen, vec![format!("AUTH {KEY}"), "test".to_string()]);
}

/// AC-208-02: unreachable / unresolvable host → connection-failure error.
#[test]
fn ac_208_02_invalid_host_reports_connection_failure() {
    let home = tempfile::tempdir().unwrap();
    let out = ommd(home.path())
        .args(["--remote-control-client", "invalid-host.invalid:15001", "--print", "test"])
        .write_stdin("")
        .output()
        .unwrap();
    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("Remote control client error"), "{stderr}");
    assert!(stderr.contains("Failed to connect to invalid-host.invalid:15001"), "{stderr}");
}

/// AC-208-02: refused port (nothing listening) → connection-failure error.
#[test]
fn ac_208_02_refused_port_reports_connection_failure() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let home = tempfile::tempdir().unwrap();
    let out = ommd(home.path())
        .args(["--remote-control-client", &format!("127.0.0.1:{port}"), "--print", "test"])
        .write_stdin("")
        .output()
        .unwrap();
    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains(&format!("Failed to connect to 127.0.0.1:{port}")), "{stderr}");
}

/// AC-208-03: without $OMMD_REMOTE_KEY the client still attempts the
/// handshake (empty key) and reports the server's rejection.
#[test]
fn ac_208_03_missing_key_is_rejected() {
    let (port, rx) = fake_server();
    let out = run_print(port, None);
    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("authentication failed"), "{stderr}");
    assert!(stderr.contains("UNAUTHORIZED"), "{stderr}");
    assert!(stderr.contains("OMMD_REMOTE_KEY is not set"), "{stderr}");
    let seen = rx.recv_timeout(Duration::from_secs(20)).unwrap();
    assert_eq!(seen, vec!["AUTH".to_string()]);
}

/// FR-208-05: a wrong key is rejected with an authentication error.
#[test]
fn fr_208_05_wrong_key_is_rejected() {
    let (port, _rx) = fake_server();
    let out = run_print(port, Some("wrong"));
    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("authentication failed: server rejected the key (UNAUTHORIZED)"), "{stderr}");
    assert!(!stderr.contains("not set"), "{stderr}");
}

/// FR-208-01: malformed ADDR is rejected before any connection attempt.
#[test]
fn fr_208_01_malformed_addr_rejected() {
    let home = tempfile::tempdir().unwrap();
    let out = ommd(home.path())
        .args(["--remote-control-client", "localhost:notaport", "--print", "test"])
        .write_stdin("")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("Error: --remote-control-client: invalid port"));
}
