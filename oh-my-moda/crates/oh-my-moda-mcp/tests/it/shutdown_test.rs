//! D-036 Redo: MCP server children must not outlive ommd.
//!
//! The fake server runs in "linger" mode (ignores stdin EOF) or "stubborn"
//! mode (linger + ignores SIGTERM) with a `sleep` call still in flight, which
//! is exactly the case where only closing stdin is not enough.
//! `std::process::exit` and SIGTERM are exercised in a re-executed copy of
//! this test binary (D036_SHUTDOWN_CHILD selects the scenario).
#![cfg(unix)]

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/fake_mcp_server.py"
);
const CHILD_ENV: &str = "D036_SHUTDOWN_CHILD";
const DIR_ENV: &str = "D036_SHUTDOWN_DIR";

fn pool(mode: &str, dir: &Path) -> McpClientPool {
    let cfg = json!({"mcpServers": {"t": {
        "command": "python3",
        "args": ["-I", FAKE, mode],
        "env": {
            "FAKE_MCP_PID_FILE": dir.join("pid").to_str().unwrap(),
            "FAKE_MCP_SLEEP_LOG": dir.join("sleep.log").to_str().unwrap(),
            "FAKE_MCP_SLEEP_SECS": "30"
        }
    }}});
    let timeouts = McpTimeouts {
        startup: Duration::from_secs(10),
        request: Duration::from_secs(60),
        tool_call: Duration::from_secs(60),
        ..McpTimeouts::default()
    };
    McpClientPool::new(McpConfig::from_str(&cfg.to_string()).unwrap(), timeouts)
}

fn wait_for_file(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn server_pid(dir: &Path) -> i32 {
    std::fs::read_to_string(dir.join("pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

fn alive(pid: i32) -> bool {
    // SAFETY: signal 0 only checks existence／permission.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Start server `t` with a `sleep` call in flight; returns once it sleeps.
async fn start_lingering_call(
    pool: &std::sync::Arc<McpClientPool>,
    dir: &Path,
) -> tokio::task::JoinHandle<String> {
    let client = pool.client("t").await.unwrap();
    let call = tokio::spawn(async move {
        match client.call_tool("sleep", json!({})).await {
            Ok(v) => format!("ok: {v}"),
            Err(e) => format!("err: {e:#}"),
        }
    });
    let sleep_log = dir.join("sleep.log");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !sleep_log.exists() {
        assert!(Instant::now() < deadline, "sleep tool never started");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    call
}

#[tokio::test]
async fn pool_shutdown_kills_lingering_server_with_call_in_flight() {
    let dir = tempfile::tempdir().unwrap();
    let pool = std::sync::Arc::new(pool("linger", dir.path()));
    let call = start_lingering_call(&pool, dir.path()).await;
    let pid = server_pid(dir.path());
    assert!(alive(pid));
    let started = Instant::now();
    pool.shutdown().await;
    assert!(!alive(pid), "server {pid} must be gone after shutdown()");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "shutdown took {:?}",
        started.elapsed()
    );
    let out = tokio::time::timeout(Duration::from_secs(5), call)
        .await
        .unwrap()
        .unwrap();
    assert!(
        out.starts_with("err:"),
        "in-flight call must fail after shutdown: {out}"
    );
    let again = pool
        .client("t")
        .await
        .unwrap()
        .call_tool("echo", json!({"text": "x"}))
        .await;
    assert!(
        again.is_err(),
        "a shut-down server must not be respawned silently"
    );
}

#[tokio::test]
async fn pool_shutdown_kills_server_that_ignores_sigterm() {
    let dir = tempfile::tempdir().unwrap();
    let pool = std::sync::Arc::new(pool("stubborn", dir.path()));
    let _call = start_lingering_call(&pool, dir.path()).await;
    let pid = server_pid(dir.path());
    pool.shutdown().await;
    assert!(
        !alive(pid),
        "server {pid} must be killed after the grace period"
    );
}

/// Body of the re-executed child: start a lingering call, then leave the way
/// the scenario says, without ever dropping the pool.
fn child_main(scenario: &str, dir: PathBuf) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let mode = if scenario.ends_with("stubborn") {
            "stubborn"
        } else {
            "linger"
        };
        let pool = std::sync::Arc::new(pool(mode, &dir));
        let call = start_lingering_call(&pool, &dir).await;
        std::mem::forget(call);
        std::mem::forget(pool.clone());
        if scenario.starts_with("exit") {
            std::process::exit(0);
        }
        std::fs::write(dir.join("ready"), "").unwrap();
        tokio::time::sleep(Duration::from_secs(60)).await;
    });
}

/// Re-run this test binary as a child for `test_name` in `scenario`.
fn spawn_child(test_name: &str, scenario: &str, dir: &Path) -> std::process::Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture", "--test-threads=1"])
        .env(CHILD_ENV, scenario)
        .env(DIR_ENV, dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap()
}

/// Returns true when running as the re-executed child (the test body is skipped).
fn run_as_child() -> bool {
    let Ok(scenario) = std::env::var(CHILD_ENV) else {
        return false;
    };
    child_main(&scenario, PathBuf::from(std::env::var(DIR_ENV).unwrap()));
    true
}

fn assert_gone_soon(pid: i32, what: &str) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while alive(pid) {
        assert!(
            Instant::now() < deadline,
            "server {pid} still alive 2 s after {what}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn exit_scenario(test_name: &str, scenario: &str) {
    let dir = tempfile::tempdir().unwrap();
    let status = spawn_child(test_name, scenario, dir.path()).wait().unwrap();
    assert!(status.success(), "child exited with {status}");
    assert_gone_soon(server_pid(dir.path()), "std::process::exit(0)");
}

#[test]
fn process_exit_kills_lingering_server() {
    if run_as_child() {
        return;
    }
    exit_scenario("shutdown_test::process_exit_kills_lingering_server", "exit-linger");
}

#[test]
fn process_exit_kills_server_that_ignores_sigterm() {
    if run_as_child() {
        return;
    }
    exit_scenario(
        "shutdown_test::process_exit_kills_server_that_ignores_sigterm",
        "exit-stubborn",
    );
}

#[test]
fn sigterm_kills_lingering_server() {
    if run_as_child() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut child = spawn_child(
        "shutdown_test::sigterm_kills_lingering_server",
        "signal-linger",
        dir.path(),
    );
    wait_for_file(&dir.path().join("ready"));
    let pid = server_pid(dir.path());
    assert!(alive(pid));
    // SAFETY: signalling our own child process.
    unsafe { libc::kill(child.id() as i32, libc::SIGTERM) };
    let status = child.wait().unwrap();
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(
        status.signal(),
        Some(libc::SIGTERM),
        "ommd must still die from SIGTERM: {status}"
    );
    assert_gone_soon(pid, "SIGTERM");
}
