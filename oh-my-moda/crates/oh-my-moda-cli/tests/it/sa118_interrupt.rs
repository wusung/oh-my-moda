//! SA-118（REQ-109）：`Interrupt` hook 接上 turn 中斷路徑的黑箱測試。
//!
//! 以實際 `ommd --print` 二進位對 127.0.0.1 的 stub 端點執行；stub 第一次回
//! Bash tool_use（`sleep 3 && touch marker`），之後的請求一律掛住不回，
//! 使 turn 停在進行中，再分別以逾時、`ommd stop <id>`、SIGINT 中斷。
//! - AC-109-01：SIGINT → source=user、via=terminal
//! - AC-109-02：另一個行程 `ommd stop <id>` → source=session、ommd_source_session=要求方
//! - AC-109-03：`OMMD_TURN_TIMEOUT_SECS` → source=system、ommd_reason=timeout
//! - AC-109-04：正常完成的 turn 不觸發
//! - AC-109-05：hook exit 1 時 turn 仍中斷，進行中的 Bash 子程序被終止（marker 不出現）

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

struct Fixture {
    _root: tempfile::TempDir,
    home: PathBuf,
    work: PathBuf,
    interrupt_dir: PathBuf,
    payload: PathBuf,
}

fn fixture(hook_tail: &str) -> Fixture {
    let root = tempfile::Builder::new().prefix("ommd-sa118-").tempdir().unwrap();
    let home = root.path().join("home");
    let work = root.path().join("work");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::create_dir_all(&work).unwrap();
    let payload = root.path().join("interrupt.json");
    let command = format!("cat > {}{hook_tail}", payload.display());
    let settings = serde_json::json!({
        "hooks": {"Interrupt": [{"matcher": "*", "hooks": [{"type": "command", "command": command}]}]}
    });
    std::fs::write(home.join(".claude/settings.json"), settings.to_string()).unwrap();
    let interrupt_dir = root.path().join("interrupts");
    Fixture { _root: root, home, work, interrupt_dir, payload }
}

/// 回傳是否為 GET（D-060）。
fn read_request(stream: &mut std::net::TcpStream) -> bool {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf);
        if let Some(pos) = text.find("\r\n\r\n") {
            let cl = text[..pos]
                .lines()
                .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().to_string()))
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            if buf.len() >= pos + 4 + cl {
                break;
            }
        }
    }
    buf.starts_with(b"GET ")
}

/// stub：第 1 個請求回 `first`（None＝也掛住），之後的請求掛住 30 秒不回。
fn start_stub(first: Option<String>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut held = Vec::new();
        let mut i = 0usize; // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
        for stream in listener.incoming().take(10) {
            let Ok(mut stream) = stream else { break };
            if read_request(&mut stream) {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            i += 1;
            match (i - 1, &first) {
                (0, Some(body)) => {
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                }
                _ => held.push(stream),
            }
        }
        std::thread::sleep(Duration::from_secs(30));
    });
    port
}

fn bash_tool_use(command: &str) -> String {
    serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {"command": command}}],
        "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text_reply(text: &str) -> String {
    serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn ommd(fx: &Fixture, port: u16) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.current_dir(&fx.work)
        .env("HOME", &fx.home)
        .env("OMMD_MEMORY_DIR", fx.home.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_INTERRUPT_DIR", &fx.interrupt_dir)
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_SESSION_ID")
        .env_remove("OMMD_TURN_TIMEOUT_SECS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn spawn_print(fx: &Fixture, port: u16, timeout_secs: Option<&str>) -> Child {
    let mut cmd = ommd(fx, port);
    if let Some(t) = timeout_secs {
        cmd.env("OMMD_TURN_TIMEOUT_SECS", t);
    }
    cmd.args(["--permission-prompts", "auto", "--print", "run the command"]);
    cmd.spawn().expect("spawn ommd")
}

fn wait_exit(mut child: Child, limit: Duration) -> std::process::Output {
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd did not finish within {limit:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    child.wait_with_output().unwrap()
}

/// 等到 turn 登記出現，回傳 session id。
fn wait_running(dir: &Path) -> String {
    let start = Instant::now();
    loop {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if let Some(id) = name.strip_suffix(".running") {
                    return id.to_string();
                }
            }
        }
        assert!(start.elapsed() < Duration::from_secs(20), "turn registration never appeared");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn payload(fx: &Fixture) -> serde_json::Value {
    let text = std::fs::read_to_string(&fx.payload).expect("Interrupt hook was not called");
    serde_json::from_str(&text).expect("payload json")
}

/// AC-109-03＋AC-109-05：逾時中斷進行中的 Bash；hook 失敗不影響；子程序被終止。
#[test]
fn timeout_interrupt_fires_system_hook_and_kills_tool() {
    let fx = fixture("; echo hook-broke >&2; exit 1");
    let marker = fx.work.join("marker");
    let port = start_stub(Some(bash_tool_use(&format!("sleep 3 && touch {}", marker.display()))));
    let out = wait_exit(spawn_print(&fx, port, Some("1")), Duration::from_secs(20));
    assert!(!out.status.success(), "interrupted -p run must not report success");
    let p = payload(&fx);
    assert_eq!(p["hook_event_name"], "Interrupt");
    assert_eq!(p["source"], "system");
    assert_eq!(p["reason"], "other");
    assert_eq!(p["ommd_reason"], "timeout");
    std::thread::sleep(Duration::from_secs(3));
    assert!(!marker.exists(), "interrupted Bash process group must be terminated");
}

/// FR-109-07：hook 失敗只出現在偵錯日誌，不顯示在畫面。
#[test]
fn failed_hook_is_reported_only_in_the_debug_log() {
    for debug in [false, true] {
        let fx = fixture("; echo hook-broke >&2; exit 1");
        let mut cmd = ommd(&fx, start_stub(None));
        cmd.env("OMMD_TURN_TIMEOUT_SECS", "1");
        cmd.args(["--permission-prompts", "auto", "--print", "hello"]);
        if debug {
            cmd.arg("--debug");
        }
        let out = wait_exit(cmd.spawn().expect("spawn ommd"), Duration::from_secs(20));
        assert_eq!(payload(&fx)["source"], "system", "hook 應執行");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(stderr.contains("Interrupt hook failed"), debug, "{stderr}");
        assert_eq!(stderr.contains("hook-broke"), debug, "{stderr}");
    }
}

/// AC-109-02：另一個行程以 `ommd stop <id>` 停止進行中的 turn。
#[test]
fn stop_from_other_session_fires_session_hook() {
    let fx = fixture("");
    let port = start_stub(None);
    let child = spawn_print(&fx, port, None);
    let id = wait_running(&fx.interrupt_dir);
    let stop = ommd(&fx, port)
        .env("OMMD_SESSION_ID", "requester-session")
        .args(["stop", &id])
        .output()
        .unwrap();
    assert!(stop.status.success(), "stop: {}", String::from_utf8_lossy(&stop.stderr));
    assert!(String::from_utf8_lossy(&stop.stdout).contains("Interrupt requested for session"));
    let out = wait_exit(child, Duration::from_secs(20));
    assert!(!out.status.success());
    let p = payload(&fx);
    assert_eq!(p["session_id"], id.as_str());
    assert_eq!(p["source"], "session");
    assert_eq!(p["ommd_source_session"], "requester-session");
}

/// AC-109-01（訊號管道）：SIGINT 中斷 turn，source=user、via=terminal。
#[cfg(unix)]
#[test]
fn sigint_fires_person_hook() {
    let fx = fixture("");
    let port = start_stub(None);
    let child = spawn_print(&fx, port, None);
    wait_running(&fx.interrupt_dir);
    std::thread::sleep(Duration::from_millis(300));
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) };
    let out = wait_exit(child, Duration::from_secs(20));
    assert!(!out.status.success());
    let p = payload(&fx);
    assert_eq!(p["source"], "user");
    assert_eq!(p["via"], "terminal");
}

/// D-112：hook 的子程序把 pid 寫入 `pid_file` 後 `sleep 5`。
#[cfg(unix)]
fn sleeping_hook(pid_file: &Path) -> String {
    format!("sh -c 'echo $$ > {}; exec sleep 5'; true", pid_file.display())
}

#[cfg(unix)]
fn wait_pid(pid_file: &Path) -> String {
    let start = Instant::now();
    loop {
        let pid = std::fs::read_to_string(pid_file).unwrap_or_default();
        if pid.ends_with('\n') {
            return pid.trim().to_string();
        }
        assert!(start.elapsed() < Duration::from_secs(20), "hook child never started");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(unix)]
fn assert_gone(pid: &str) {
    let start = Instant::now();
    loop {
        let out = Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
        let stat = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if stat.is_empty() || stat.starts_with('Z') {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(1), "hook child {pid} still running");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// D-112：PreToolUse hook 執行中按 Ctrl+C → turn 中斷、hook 子程序不殘留、工具不執行。
#[cfg(unix)]
#[test]
fn sigint_during_pre_tool_hook_kills_hook_tree() {
    let fx = fixture("");
    let pid_file = fx.work.join("pid");
    let settings = serde_json::json!({"hooks": {
        "PreToolUse": [{"hooks": [{"type": "command", "command": sleeping_hook(&pid_file)}]}],
        "Interrupt": [{"hooks": [{"type": "command", "command": format!("cat > {}", fx.payload.display())}]}]
    }});
    std::fs::write(fx.home.join(".claude/settings.json"), settings.to_string()).unwrap();
    let marker = fx.work.join("marker");
    let port = start_stub(Some(bash_tool_use(&format!("touch {}", marker.display()))));
    let child = spawn_print(&fx, port, None);
    let pid = wait_pid(&pid_file);
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) };
    let out = wait_exit(child, Duration::from_secs(4));
    assert!(!out.status.success());
    assert_gone(&pid);
    assert_eq!(payload(&fx)["source"], "user");
    assert!(!marker.exists(), "tool must not run after the turn was interrupted");
}

/// Interrupt hook 執行中送第二個訊號 `second`：ommd 須被該訊號結束，hook 子程序不殘留。
/// `ignored`：ommd 啟動時該訊號的處置為忽略，等同在非互動 shell 以 `ommd … &` 啟動。
#[cfg(unix)]
fn assert_second_signal_ends_process(second: libc::c_int, ignored: bool) {
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    let root = tempfile::tempdir().unwrap();
    let pid_file = root.path().join("pid");
    let fx = fixture(&format!("; {}", sleeping_hook(&pid_file)));
    let port = start_stub(None);
    let mut cmd = ommd(&fx, port);
    cmd.args(["--permission-prompts", "auto", "--print", "run the command"]);
    if ignored {
        // SAFETY: fork 後、exec 前只呼叫 async-signal-safe 的 signal。
        unsafe {
            cmd.pre_exec(move || match libc::signal(second, libc::SIG_IGN) {
                libc::SIG_ERR => Err(std::io::Error::last_os_error()),
                _ => Ok(()),
            });
        }
    }
    let child = cmd.spawn().expect("spawn ommd");
    wait_running(&fx.interrupt_dir);
    std::thread::sleep(Duration::from_millis(300));
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) };
    let pid = wait_pid(&pid_file);
    unsafe { libc::kill(child.id() as libc::pid_t, second) };
    let out = wait_exit(child, Duration::from_secs(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.signal(), Some(second), "{}; stderr: {stderr}", out.status);
    assert_gone(&pid);
}

/// D-112：Interrupt hook 執行中再按 Ctrl+C → ommd 照舊被訊號結束，hook 子程序不殘留。
#[cfg(unix)]
#[test]
fn second_sigint_ends_process_and_kills_interrupt_hook() {
    assert_second_signal_ends_process(libc::SIGINT, false);
}

/// D-156：啟動時 SIGINT 已被忽略（shell 的 `&`），第二次 Ctrl+C 仍以 SIGINT 結束。
#[cfg(unix)]
#[test]
fn second_sigint_ends_process_when_sigint_was_ignored_at_start() {
    assert_second_signal_ends_process(libc::SIGINT, true);
}

/// D-156：第二個訊號是 SIGTERM 時比照處理。
#[cfg(unix)]
#[test]
fn second_sigterm_ends_process_and_kills_interrupt_hook() {
    assert_second_signal_ends_process(libc::SIGTERM, false);
}

/// D-156：啟動時 SIGTERM 已被忽略，第二個訊號 SIGTERM 仍以 SIGTERM 結束。
#[cfg(unix)]
#[test]
fn second_sigterm_ends_process_when_sigterm_was_ignored_at_start() {
    assert_second_signal_ends_process(libc::SIGTERM, true);
}

/// AC-109-04：正常完成的 turn 不觸發 Interrupt，也不留登記檔。
#[test]
fn completed_turn_does_not_fire_hook() {
    let fx = fixture("");
    let port = start_stub(Some(text_reply("done")));
    let out = wait_exit(spawn_print(&fx, port, Some("10")), Duration::from_secs(20));
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("done"));
    assert!(!fx.payload.exists(), "Interrupt hook must not run for a completed turn");
    let leftovers = std::fs::read_dir(&fx.interrupt_dir).map(|d| d.count()).unwrap_or(0);
    assert_eq!(leftovers, 0);
}

/// `ommd stop` 對不存在且未執行的 session 維持原錯誤（REQ-062／NFR-104-02）。
#[test]
fn stop_unknown_session_still_errors() {
    let fx = fixture("");
    let out = ommd(&fx, 1)
        .args(["stop", "00000000-0000-0000-0000-000000000000"])
        .env("OMMD_BACKGROUND_SESSIONS_DIR", fx.home.join("bg"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not found"));
}
