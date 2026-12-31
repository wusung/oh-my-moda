//! REQ-104 Redo: background sessions are real processes. Drives the real
//! `ommd` binary: `--bg` starts a daemonized supervisor + worker, `agents`
//! shows the live status, `logs` prints the recorded output, `stop`/`kill`
//! terminate the process, `rm` removes stopped sessions, `respawn` restarts
//! the process, `attach` replays output and resumes the conversation.
//! Every test uses its own HOME / session dirs; the model endpoint is a local
//! mock (echo, or a listener that never answers to keep a session running).
//! Error paths (unknown id, empty store) are in `tests/agents.rs`.
//!
//! D-118：`--bg` 與 `-p` 衝突（結束碼 1），所有建立路徑改用 `--bg "<prompt>"`。
//! 啟動輸出為 CC 格式印在 stdout（`backgrounded · <short ID>`），背景行程
//! 不佔用呼叫端 stdout；ID 與管理命令皆在 stdout。

use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;
use crate::common;
struct Env {
    dir: TempDir,
    base_url: String,
    _hang: Option<TcpListener>,
}

impl Env {
    /// Model endpoint echoes the prompt back (sessions finish quickly).
    fn echo() -> Self {
        let port = common::start_echo_mock();
        Self { dir: TempDir::new().unwrap(), base_url: format!("http://127.0.0.1:{port}"), _hang: None }
    }

    /// Model endpoint accepts connections but never answers (sessions keep running).
    fn hanging() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        Self { dir: TempDir::new().unwrap(), base_url: format!("http://127.0.0.1:{port}"), _hang: Some(listener) }
    }

    fn bg_dir(&self) -> PathBuf {
        self.dir.path().join("bg")
    }

    fn cmd(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for var in ["ANTHROPIC_BASE_URL", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY", "ANTHROPIC_MODEL", "OMMD_API_KEY", "OMMD_SETTINGS_FILE", "OMMD_BG_WORKER", "OMMD_BG_RESPAWN", "XDG_STATE_HOME"] {
            cmd.env_remove(var);
        }
        cmd.env("HOME", self.dir.path().join("home"))
            .env("OMMD_SESSIONS_DIR", self.dir.path().join("sessions"))
            .env("OMMD_BACKGROUND_SESSIONS_DIR", self.bg_dir())
            .env("OMMD_BASE_URL", &self.base_url)
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda") // D-064: no implicit default model
            .current_dir(self.dir.path());
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        let mut cmd = self.cmd();
        cmd.args(args);
        assert_cmd::Command::from_std(cmd).timeout(Duration::from_secs(60)).output().unwrap()
    }

    /// Start `ommd --bg <prompt>` and wait until that command returns (stdio not captured).
    fn start_bg(&self, prompt: &str) {
        let mut child = self.cmd().args(["--bg", prompt]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if start.elapsed() > Duration::from_secs(60) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("timed out: --bg did not return");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(status.success());
    }

    /// Start `ommd --bg <prompt>` and wait until the recorded process is alive, then return the record.
    fn start_detached(&self, prompt: &str) -> serde_json::Value {
        self.start_bg(prompt);
        wait_for(|| self.only_record().filter(|r| r["pid"].as_i64().is_some_and(alive)))
    }

    fn only_record(&self) -> Option<serde_json::Value> {
        let entries: Vec<_> = std::fs::read_dir(self.bg_dir()).ok()?.flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json")).collect();
        let raw = std::fs::read_to_string(entries.first()?.path()).ok()?;
        serde_json::from_str(&raw).ok()
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        // Never leave a background process behind, whatever the test outcome.
        if let Some(rec) = self.only_record() {
            let _ = self.run(&["stop", rec["id"].as_str().unwrap_or_default()]);
        }
    }
}

fn alive(pid: i64) -> bool {
    Command::new("kill").args(["-0", &pid.to_string()]).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

#[track_caller]
fn wait_for<T>(mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "timed out waiting");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn text(out: &Output) -> (String, String) {
    (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// AC-104-01／03／02: a finished `--bg` session is listed as exited, `logs`
/// prints its real output, and `attach` replays it then resumes the conversation.
#[test]
fn bg_session_records_output_and_attach_resumes() {
    let env = Env::echo();
    let out = env.run(&["--bg", "hello-from-bg"]);
    let (stdout, stderr) = text(&out);
    assert!(out.status.success(), "stderr: {stderr}");
    // CC 格式：stdout 第一行是 `backgrounded · <short ID>`；不含 "Background mode started"。
    assert!(stdout.contains("backgrounded · "), "{stdout}");
    assert!(!stdout.contains("Background mode started"), "{stdout}");
    let rec = wait_for(|| env.only_record().filter(|r| r["exit_code"].is_i64()));
    let short = rec["short_id"].as_str().unwrap().to_string();
    assert_eq!(rec["exit_code"], 0);

    let (stdout, _) = text(&env.run(&["agents"]));
    assert!(stdout.contains(&format!("ID: {short}")) && stdout.contains("Status: exited"), "{stdout}");

    let out = env.run(&["logs", &short]);
    assert!(out.status.success());
    assert!(text(&out).0.contains("hello-from-bg"), "logs: {:?}", text(&out));

    let conv = rec["conversation_id"].as_str().expect("conversation recorded").to_string();
    let out = env.run(&["attach", &short]);
    let (stdout, stderr) = text(&out);
    assert!(out.status.success(), "attach stderr: {stderr}");
    assert!(stdout.contains("hello-from-bg"), "attach replays output: {stdout}");
    assert!(stdout.contains(&format!("Session {conv} resumed")), "attach resumes: {stdout}");
}

/// AC-104-04／05／06: a running session has a live process; rm refuses it,
/// stop terminates it, respawn restarts it, kill stops it again, rm removes it.
#[test]
fn running_session_stop_respawn_kill_rm() {
    let env = Env::hanging();
    let rec = env.start_detached("keep-running");
    let short = rec["short_id"].as_str().unwrap().to_string();
    let pid = rec["pid"].as_i64().unwrap();

    let (stdout, _) = text(&env.run(&["agents"]));
    assert!(stdout.contains("Status: running") && stdout.contains(&format!("PID: {pid}")), "{stdout}");

    let out = env.run(&["rm", &short]);
    assert!(!out.status.success() && text(&out).1.contains("stop it first"), "{:?}", text(&out));

    let out = env.run(&["stop", &short]);
    assert!(out.status.success() && text(&out).0.contains(&format!("Stopped session {short}")), "{:?}", text(&out));
    assert!(!alive(pid), "stop must terminate the process");
    assert!(text(&env.run(&["agents"])).0.contains("Status: stopped"));

    let out = env.run(&["respawn", &short]);
    assert!(out.status.success(), "respawn: {:?}", text(&out));
    let new_pid = env.only_record().unwrap()["pid"].as_i64().unwrap();
    assert_ne!(new_pid, pid);
    assert!(alive(new_pid), "respawn must start a new process");
    assert!(text(&env.run(&["agents"])).0.contains("Status: running"));

    let out = env.run(&["kill", &short]);
    assert!(out.status.success(), "kill: {:?}", text(&out));
    assert!(!alive(new_pid), "kill must terminate the process");

    let out = env.run(&["rm", &short]);
    assert!(out.status.success() && text(&out).0.contains(&format!("Removed session {short}")), "{:?}", text(&out));
    assert!(env.only_record().is_none(), "record removed");
    assert!(!env.bg_dir().join(format!("{}.log", rec["id"].as_str().unwrap())).exists(), "log removed");
}

/// AC-104-06: `respawn` without an id restarts the newest session.
#[test]
fn respawn_without_id_restarts_newest() {
    let env = Env::hanging();
    let rec = env.start_detached("newest");
    let short = rec["short_id"].as_str().unwrap();
    assert!(env.run(&["stop", short]).status.success());
    let out = env.run(&["respawn"]);
    assert!(out.status.success() && text(&out).0.contains(&format!("Respawned session {short}")), "{:?}", text(&out));
    assert!(alive(env.only_record().unwrap()["pid"].as_i64().unwrap()));
}

/// D-187: daemonizing changes the pid, so the supervisor registers its own
/// working directory for the cleanup tools and removes the entry on exit.
#[cfg(target_os = "linux")]
#[test]
fn the_supervisor_registers_its_working_directory() {
    let active = |env: &Env| env.dir.path().join("home/.local/state/oh-my-moda/active");
    let env = Env::hanging();
    let entry = active(&env).join(env.start_detached("hi")["pid"].to_string());
    let text = wait_for(|| std::fs::read_to_string(&entry).ok().filter(|t| t.ends_with('\n')));
    let cwd = env.dir.path().canonicalize().unwrap();
    assert!(text.lines().any(|row| row.split_once('\t').is_some_and(|(_, path)| path == cwd.to_str().unwrap())), "{text}");

    let env = Env::echo();
    // 背景行程回覆後立刻結束，不等它存活（否則可能在檢查之間就已結束，逾時）。
    env.start_bg("hi");
    wait_for(|| env.only_record().filter(|r| r["status"] == "exited"));
    // 登記檔與本行程建立的空目錄都已刪除（目錄不存在或為空皆可）。
    wait_for(|| std::fs::read_dir(active(&env)).map_or(true, |mut d| d.next().is_none()).then_some(()));
}
