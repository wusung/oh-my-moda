//! SA-201: pty integration tests for paste collapsing (REQ-201 AC-201-01/05/06).
//!
//! Drives a real `ommd --interactive` over a pty and feeds bracketed /
//! non-bracketed paste through stdin, then asserts the model receives the
//! pasted content exactly once and in full.
// pty harness 使用 POSIX libc，僅 unix 編譯（D-040）。
#![cfg(unix)]

use std::fs::File;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::fd::AsRawFd;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;
#[path = "common/pty.rs"]
mod pty;

use std::env;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(25);

const PASTE_START: &str = "\x1b[200~";
const PASTE_END: &str = "\x1b[201~";

/// Mock Anthropic Messages API: captures every request body, answers with a
/// fixed assistant text so the interactive loop prints `MOCK_ANSWER`.
fn start_capture_mock() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let bodies: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let bodies_clone = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                            let headers = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            let content_length: usize = headers
                                .lines()
                                .find_map(|l| l.strip_prefix("content-length:"))
                                .and_then(|v| v.trim().parse().ok())
                                .unwrap_or(0);
                            if buf.len() >= pos + 4 + content_length {
                                break;
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            if buf.starts_with(b"GET ") {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            bodies_clone.lock().expect("lock").push(String::from_utf8_lossy(&buf).into_owned());
            let body = r#"{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"MOCK_ANSWER"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, bodies)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// A live pty session running `ommd <args>`. Stderr is merged into stdout
/// (both dup2'd to the slave), so the paste-cache-lost notice is observable.
struct PtySession {
    master: File,
    _slave: File,
    child: pty::PtyChild,
    out: Vec<u8>,
    _home: TempDir,
    _sessions: TempDir,
}

impl PtySession {
    fn spawn(tag: &str, args: &[&str], extra_env: &[(&str, String)]) -> Self {
        Self::spawn_sized(tag, args, extra_env, None)
    }

    /// `size` 為 (欄, 列)；給了大小且 `TERM` 可用時啟用固定底部區。
    fn spawn_sized(tag: &str, args: &[&str], extra_env: &[(&str, String)], size: Option<(u16, u16)>) -> Self {
        let home = tempfile::Builder::new()
            .prefix(&format!("ommd-sa201-home-{tag}-"))
            .tempdir()
            .expect("create isolated HOME");
        let sessions = tempfile::Builder::new()
            .prefix(&format!("ommd-sa201-sessions-{tag}-"))
            .tempdir()
            .expect("create isolated sessions dir");

        let mut envs: Vec<(String, String)> = vec![
            ("HOME".into(), home.path().to_string_lossy().into_owned()),
            ("OMD_SESSIONS_DIR".into(), sessions.path().to_string_lossy().into_owned()),
            ("OMMD_AUTH_TOKEN".into(), "test-fake-token".into()),
            ("OMMD_MODEL".into(), "moda".into()),
            ("OMMD_TRUST_WORKSPACE".into(), "1".into()),
            ("NO_COLOR".into(), "1".into()),
        ];
        if let Ok(path) = env::var("PATH") {
            envs.push(("PATH".into(), path));
        }
        for (k, v) in extra_env {
            envs.push((k.to_string(), v.clone()));
        }

        let (master, slave) = pty::open(size);
        pty::set_nonblocking(&master);
        let mut cmd = Command::new(BIN);
        cmd.args(args).env_clear().envs(envs);
        PtySession {
            child: pty::spawn(cmd, &slave),
            master,
            _slave: slave,
            out: Vec::new(),
            _home: home,
            _sessions: sessions,
        }
    }

    fn drain(&mut self) {
        let mut buf = [0u8; 4096];
        loop {
            let n = unsafe { libc::read(self.master.as_raw_fd(), buf.as_mut_ptr() as *mut _, buf.len()) };
            if n > 0 {
                self.out.extend_from_slice(&buf[..n as usize]);
            } else {
                break;
            }
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    /// Poll until `needle` appears in the captured output or timeout elapses.
    fn wait_for(&mut self, needle: &str, timeout: Duration) -> bool {
        let start = Instant::now();
        loop {
            self.drain();
            if self.text().contains(needle) {
                return true;
            }
            if start.elapsed() > timeout {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn write_all(&mut self, bytes: &[u8]) {
        let mut written = 0usize;
        while written < bytes.len() {
            let n = unsafe {
                libc::write(
                    self.master.as_raw_fd(),
                    bytes[written..].as_ptr() as *const _,
                    bytes.len() - written,
                )
            };
            if n > 0 {
                written += n as usize;
            } else {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// Drain until the child exits; returns (exit_code, collected text).
    fn finish(mut self) -> (i32, String) {
        let start = Instant::now();
        loop {
            self.drain();
            if let Some(status) = self.child.try_wait().expect("try_wait") {
                loop {
                    let mut buf = [0u8; 4096];
                    let n =
                        unsafe { libc::read(self.master.as_raw_fd(), buf.as_mut_ptr() as *mut _, buf.len()) };
                    if n > 0 {
                        self.out.extend_from_slice(&buf[..n as usize]);
                    } else {
                        break;
                    }
                }
                return (status.code().unwrap_or(-1), self.text());
            }
            if start.elapsed() > DEADLINE {
                panic!(
                    "ommd did not exit within {DEADLINE:?}; output so far: {:?}",
                    self.text()
                );
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn mock_env(base_url: &str) -> Vec<(&'static str, String)> {
    vec![("OMMD_BASE_URL".into(), base_url.to_string())]
}

fn ten_lines() -> String {
    (1..=10).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n") + "\n"
}

fn five_lines() -> String {
    (1..=5).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n") + "\n"
}

/// AC-201-01: bracketed paste 10 行 → model 收到完整 10 行，不含 `[Pasted text`，
/// 僅提交一次。
#[test]
fn sa201_bracketed_paste_10_lines_submitted_once_in_full() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let _cache_dir = tempfile::Builder::new()
        .prefix("ommd-sa201-cache-")
        .tempdir()
        .expect("create paste cache dir");
    let cache_arg = _cache_dir.path().to_string_lossy().into_owned();
    let mut session = PtySession::spawn(
        "sa201-ac01",
        &["--interactive", "--paste-cache-dir", cache_arg.as_str()],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("❯ ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // Bracketed paste of 10 lines, delivered in one write (kernel may split read_line,
    // but 200~/201~ bracket the whole paste so it merges into a single input unit).
    let mut paste = PASTE_START.to_string();
    paste.push_str(&ten_lines());
    paste.push_str(PASTE_END);
    paste.push('\n');
    session.write_all(paste.as_bytes());
    assert!(
        session.wait_for("MOCK_ANSWER", Duration::from_secs(15)),
        "model answer never arrived; output: {:?}",
        session.text()
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert_eq!(bodies.len(), 1, "expected exactly one model submission, got {}: {:?}", bodies.len(), bodies);
    let body = &bodies[0];
    for i in 1..=10 {
        assert!(
            body.contains(&format!("line{i}")),
            "body must contain full paste line line{i}, got: {body}"
        );
    }
    assert!(
        !body.contains("[Pasted text"),
        "body must not contain the placeholder, got: {body}"
    );
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

/// AC-201-05: non-bracketed paste 5 行 on an interactive TTY → submitted once,
/// content contains all 5 rows (FR-201-02 heuristic: ≥2 newlines in one stdin block).
#[test]
fn sa201_non_bracketed_paste_5_lines_submitted_once() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let _cache_dir = tempfile::Builder::new()
        .prefix("ommd-sa201-cache-")
        .tempdir()
        .expect("create paste cache dir");
    let cache_arg = _cache_dir.path().to_string_lossy().into_owned();
    let mut session = PtySession::spawn(
        "sa201-ac05",
        &["--interactive", "--paste-cache-dir", cache_arg.as_str()],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("❯ ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // No bracketed markers: 5 newlines in one stdin block → one paste unit.
    session.write_all(five_lines().as_bytes());
    assert!(
        session.wait_for("MOCK_ANSWER", Duration::from_secs(15)),
        "model answer never arrived; output: {:?}",
        session.text()
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert_eq!(bodies.len(), 1, "expected exactly one model submission, got {}: {:?}", bodies.len(), bodies);
    let body = &bodies[0];
    for i in 1..=5 {
        assert!(
            body.contains(&format!("line{i}")),
            "body must contain all 5 paste lines (line{i}), got: {body}"
        );
    }
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

// AC-201-06 general path: placeholder whose id is absent from the paste cache
// (cache lost) → placeholder removed, one-line notice printed, rest of text
// still submitted to the model.
#[test]
fn sa201_cache_lost_placeholder_removed_and_notified() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let mut session = PtySession::spawn(
        "sa201-ac06",
        &["--interactive"],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("❯ ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    // id 999 is never stored → paste cache lost for this placeholder.
    session.write_all(b"[Pasted text #999 +2 lines] keep this text\n");
    assert!(
        session.wait_for("MOCK_ANSWER", Duration::from_secs(15)),
        "model answer never arrived; output: {:?}",
        session.text()
    );
    let output = session.text();
    assert!(
        output.contains("paste cache lost"),
        "expected a paste-cache-lost notice on stderr, got: {output:?}"
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert_eq!(bodies.len(), 1, "expected exactly one model submission, got {}: {:?}", bodies.len(), bodies);
    let body = &bodies[0];
    assert!(
        body.contains("keep this text"),
        "body must contain the non-placeholder text, got: {body}"
    );
    assert!(
        !body.contains("[Pasted text #999"),
        "placeholder must be removed from submitted body, got: {body}"
    );
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

// AC-201-06 slash-command path: placeholder whose id is absent from the cache
// inside a `/` command → submission cancelled, model never called, placeholder
// removed + notice printed.
#[test]
fn sa201_cache_lost_slash_command_cancelled() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let mut session = PtySession::spawn(
        "sa201-ac06-slash",
        &["--interactive"],
        &mock_env(&url),
    );
    assert!(
        session.wait_for("❯ ", Duration::from_secs(10)),
        "prompt never appeared; output: {:?}",
        session.text()
    );
    session.write_all(b"/help [Pasted text #999 +2 lines]\n");
    // 佔位符快取遺失：loop 印出通知到 stderr（與 stdout 合併於 pty），並不呼叫模型。
    assert!(
        session.wait_for("paste cache lost", Duration::from_secs(10)),
        "expected a paste-cache-lost notice, got: {:?}",
        session.text()
    );
    let bodies = bodies.lock().expect("lock").clone();
    assert!(
        bodies.is_empty(),
        "slash command with lost placeholder must not reach the model, got {} submissions: {:?}",
        bodies.len(),
        bodies
    );
    let output = session.text();
    // B.2（FR-201-06）：命令不得執行，原文保留在輸入列，並顯示取消訊息。
    assert!(
        output.contains("命令未執行"),
        "slash command must be cancelled with a notice, got: {output:?}"
    );
    assert!(
        output.contains("paste cache lost"),
        "expected a paste-cache-lost notice, got: {output:?}"
    );
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

/// AC-201-06 整行模式（沒有固定底部區）：通知恰好 1 次並印出原文，下一行 `/exit` 正常結束。
#[test]
fn sa201_line_mode_cache_lost_command_notified_once() {
    for (tag, term) in [("dumb", Some("dumb")), ("noterm", None)] {
        let (port, bodies) = start_capture_mock();
        let mut env = mock_env(&format!("http://127.0.0.1:{port}"));
        env.extend(term.map(|t| ("TERM", t.to_string())));
        let mut session = PtySession::spawn(&format!("sa201-line-{tag}"), &["--interactive"], &env);
        assert!(session.wait_for("❯ ", Duration::from_secs(10)), "{tag}: no prompt: {:?}", session.text());
        session.write_all(b"/help [Pasted text #999 +2 lines]\n");
        assert!(session.wait_for("命令未執行", Duration::from_secs(10)), "{tag}: no notice: {:?}", session.text());
        std::thread::sleep(Duration::from_secs(1)); // 重複的通知會在這段時間出現
        session.drain();
        let output = session.text();
        assert_eq!(output.matches("命令未執行").count(), 1, "{tag}: {output:?}");
        assert_eq!(output.matches("paste cache lost").count(), 1, "{tag}: {output:?}");
        assert!(output.contains("命令未執行\n/help [Pasted text #999 +2 lines]"), "{tag}: {output:?}");
        assert!(bodies.lock().expect("lock").is_empty(), "{tag}: command must not reach the model");
        session.write_all(b"/exit\n");
        let (code, _out) = session.finish();
        assert_eq!(code, 0, "{tag}: session must exit cleanly");
    }
}

/// 有固定底部區：按一次 Enter 通知 1 次，原文留在輸入列。
#[test]
fn sa201_bar_cache_lost_command_stays_in_input() {
    let (port, bodies) = start_capture_mock();
    let mut env = mock_env(&format!("http://127.0.0.1:{port}"));
    env.push(("TERM", "xterm-256color".to_string()));
    let mut session = PtySession::spawn_sized("sa201-bar", &["--interactive"], &env, Some((100, 30)));
    assert!(session.wait_for("❯ ", Duration::from_secs(10)), "no prompt: {:?}", session.text());
    session.write_all(b"/help [Pasted text #999 +2 lines]");
    assert!(session.wait_for("#999 +2 lines]", Duration::from_secs(10)), "not typed: {:?}", session.text());
    session.write_all(b"\r");
    assert!(session.wait_for("原文保留在輸入列", Duration::from_secs(10)), "no notice: {:?}", session.text());
    std::thread::sleep(Duration::from_secs(1));
    session.drain();
    let output = session.text();
    assert_eq!(output.matches("命令未執行").count(), 1, "{output:?}");
    let after = output.split("原文保留在輸入列").nth(1).unwrap_or_default();
    assert!(after.contains("❯ /help [Pasted text #999 +2 lines]"), "draft must be redrawn: {output:?}");
    assert!(bodies.lock().expect("lock").is_empty(), "command must not reach the model");
    session.write_all(b"\x03"); // 清掉留下的草稿
    std::thread::sleep(Duration::from_millis(300));
    session.write_all(b"/exit\r");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

/// AC-201-01（B.3）：貼上後等待 1 秒，按 Enter 之前 0 次請求；按 Enter 後恰好 1 次。
#[test]
fn sa201_ac01_no_request_before_enter() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let cache = tempfile::Builder::new().prefix("ommd-sa201-ac01-").tempdir().expect("cache dir");
    let cache_arg = cache.path().to_string_lossy().into_owned();
    let mut session = PtySession::spawn("sa201-ac01", &["--interactive", "--paste-cache-dir", cache_arg.as_str()], &mock_env(&url));
    assert!(session.wait_for("❯ ", Duration::from_secs(10)), "prompt never appeared; output: {:?}", session.text());
    session.write_all(format!("{PASTE_START}{}{PASTE_END}", ten_lines()).as_bytes());
    std::thread::sleep(Duration::from_secs(1));
    assert!(bodies.lock().expect("lock").is_empty(), "貼上後、Enter 之前不得送出任何請求");
    session.write_all(b"\n");
    assert!(session.wait_for("MOCK_ANSWER", Duration::from_secs(15)), "model answer never arrived; output: {:?}", session.text());
    assert_eq!(bodies.lock().expect("lock").len(), 1, "Enter 後恰好 1 次請求");
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

/// AC-201-08（B.3）：sessions 目錄 0700；transcript 含貼上全文、不含佔位符；以 0600 建立（NFR-201-01）。
#[test]
fn sa201_ac08_sessions_dir_private_and_transcript_full_text() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let cache = tempfile::Builder::new().prefix("ommd-sa201-ac08-").tempdir().expect("cache dir");
    let cache_arg = cache.path().to_string_lossy().into_owned();
    let mut session = PtySession::spawn("sa201-ac08", &["--interactive", "--paste-cache-dir", cache_arg.as_str()], &mock_env(&url));
    assert!(session.wait_for("❯ ", Duration::from_secs(10)), "prompt never appeared; output: {:?}", session.text());
    session.write_all(format!("{PASTE_START}{}{PASTE_END}\n", ten_lines()).as_bytes());
    assert!(session.wait_for("MOCK_ANSWER", Duration::from_secs(15)), "model answer never arrived; output: {:?}", session.text());
    assert_eq!(bodies.lock().expect("lock").len(), 1);
    // 檢查在結束前進行：finish() 會消耗 session 並刪除 sessions 暫存目錄。
    let dir = session._sessions.path().to_path_buf();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&dir).expect("sessions dir").permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "sessions dir must be 0700, got {mode:o}");
    }
    let transcript = std::fs::read_dir(&dir)
        .expect("read sessions dir")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.to_string_lossy().ends_with(".messages.jsonl"))
        .expect("transcript file must exist");
    let text = std::fs::read_to_string(&transcript).expect("read transcript");
    assert!(text.contains("line10"), "transcript must keep the full paste text (FR-201-04): {text}");
    assert!(!text.contains("[Pasted text"), "transcript must not store the placeholder as the message: {text}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&transcript).expect("transcript").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "transcript must be 0600, got {mode:o}");
    }
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

/// AC-201-08（B.3）：刪除 paste cache 後以 `--resume` 續接，下一則請求的歷史含貼上全文，且沒有快取遺失通知。
#[test]
fn sa201_ac08_resume_after_cache_deleted_keeps_full_paste() {
    let cache = tempfile::Builder::new().prefix("ommd-sa201-ac08r-").tempdir().expect("cache dir");
    let cache_arg = cache.path().to_string_lossy().into_owned();
    // 兩次 session 共用同一個 sessions 目錄（測試持有，finish() 不會刪除）。
    let shared = tempfile::Builder::new().prefix("ommd-sa201-ac08-shared-").tempdir().expect("shared sessions");
    let shared_env = ("OMD_SESSIONS_DIR", shared.path().to_string_lossy().into_owned());
    let (port1, _bodies1) = start_capture_mock();
    let mut first = PtySession::spawn(
        "sa201-ac08r1",
        &["--interactive", "--paste-cache-dir", cache_arg.as_str()],
        &[mock_env(&format!("http://127.0.0.1:{port1}")), vec![shared_env.clone()]].concat(),
    );
    assert!(first.wait_for("❯ ", Duration::from_secs(10)), "prompt never appeared; output: {:?}", first.text());
    first.write_all(format!("{PASTE_START}{}{PASTE_END}\n", ten_lines()).as_bytes());
    assert!(first.wait_for("MOCK_ANSWER", Duration::from_secs(15)), "model answer never arrived; output: {:?}", first.text());
    let sessions = shared.path().to_path_buf();
    first.write_all(b"/exit\n");
    let (code, _out) = first.finish();
    assert_eq!(code, 0, "first session must exit cleanly");

    let id = std::fs::read_dir(&sessions)
        .expect("read sessions dir")
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".messages.jsonl").map(str::to_string))
        .next()
        .expect("session id from transcript file name");
    // 刪除快取（FR-201-06 的情境：快取遺失；transcript 仍是全文，不依賴快取）。
    for entry in std::fs::read_dir(cache.path()).expect("cache dir").flatten() {
        let _ = std::fs::remove_file(entry.path());
    }

    let (port2, bodies2) = start_capture_mock();
    let mut second = PtySession::spawn(
        "sa201-ac08r2",
        &["--interactive", "--resume", id.as_str(), "--paste-cache-dir", cache_arg.as_str()],
        &[mock_env(&format!("http://127.0.0.1:{port2}")), vec![shared_env]].concat(),
    );
    assert!(second.wait_for("❯ ", Duration::from_secs(10)), "prompt never appeared; output: {:?}", second.text());
    second.write_all(b"next-question\n");
    // 畫面會重播上一段的 MOCK_ANSWER（SA-335），所以等請求而不是等文字。
    let start = Instant::now();
    while bodies2.lock().expect("lock").is_empty() {
        assert!(start.elapsed() < Duration::from_secs(15), "resumed request never arrived; output: {:?}", second.text());
        std::thread::sleep(Duration::from_millis(20));
    }
    let bodies = bodies2.lock().expect("lock").clone();
    let body = bodies.last().expect("resumed request");
    assert!(body.contains("line10"), "resumed history must carry the full paste (AC-201-08): {body}");
    assert!(!second.text().contains("paste cache lost"), "no cache-lost notice when the transcript holds the full text");
    second.write_all(b"/exit\n");
    let (code, _out) = second.finish();
    assert_eq!(code, 0, "resumed session must exit cleanly");
}

/// AC-201-08（B.3）：開啟除錯輸出（OMMD_DEBUG，stderr 與 PTY 合併）時，輸出不含貼上全文（標記字串）。
#[test]
fn sa201_ac08_debug_output_has_no_paste_marker() {
    let (port, _bodies) = start_capture_mock();
    let cache = tempfile::Builder::new().prefix("ommd-sa201-ac08d-").tempdir().expect("cache dir");
    let cache_arg = cache.path().to_string_lossy().into_owned();
    let mut env = mock_env(&format!("http://127.0.0.1:{port}"));
    env.push(("OMMD_DEBUG", "1".to_string()));
    let mut session = PtySession::spawn("sa201-ac08d", &["--interactive", "--debug", "--paste-cache-dir", cache_arg.as_str()], &env);
    assert!(session.wait_for("❯ ", Duration::from_secs(10)), "prompt never appeared; output: {:?}", session.text());
    session.write_all(format!("{PASTE_START}{}{PASTE_END}\n", ten_lines()).as_bytes());
    assert!(session.wait_for("MOCK_ANSWER", Duration::from_secs(15)), "model answer never arrived; output: {:?}", session.text());
    // 只檢查 debug log 行（`[DEBUG]`／`ommd:` 開頭）。line 模式（無 TERM）下核心 ECHO 會回顯原始
    // 貼上位元組，那不是 log，見交接單的已知缺陷紀錄。
    let out = session.text();
    let log_lines: Vec<&str> = out.lines().filter(|l| l.contains("[DEBUG]") || l.starts_with("ommd:")).collect();
    assert!(!log_lines.is_empty(), "expected debug log lines; output: {out}");
    assert!(log_lines.iter().all(|l| !l.contains("line10")), "debug log must not contain the paste marker: {log_lines:?}");
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}

/// AC-201-03（B.3）：貼上後接著輸入其他文字並提交 → 模型收到「完整貼上內容＋該文字」，且只一次請求。
#[test]
fn sa201_ac03_text_after_paste_submitted_with_paste() {
    let (port, bodies) = start_capture_mock();
    let url = format!("http://127.0.0.1:{port}");
    let cache = tempfile::Builder::new().prefix("ommd-sa201-ac03-").tempdir().expect("cache dir");
    let cache_arg = cache.path().to_string_lossy().into_owned();
    let mut session = PtySession::spawn("sa201-ac03", &["--interactive", "--paste-cache-dir", cache_arg.as_str()], &mock_env(&url));
    assert!(session.wait_for("❯ ", Duration::from_secs(10)), "prompt never appeared; output: {:?}", session.text());
    session.write_all(format!("{PASTE_START}{}{PASTE_END}tail-xyz\n", ten_lines()).as_bytes());
    assert!(session.wait_for("MOCK_ANSWER", Duration::from_secs(15)), "model answer never arrived; output: {:?}", session.text());
    let bodies = bodies.lock().expect("lock").clone();
    assert_eq!(bodies.len(), 1, "expected exactly one model submission, got {}: {:?}", bodies.len(), bodies);
    assert!(bodies[0].contains("line10") && bodies[0].contains("tail-xyz"), "body must hold the full paste and the trailing text: {}", bodies[0]);
    assert!(!bodies[0].contains("[Pasted text"), "placeholder must not reach the model: {}", bodies[0]);
    session.write_all(b"/exit\n");
    let (code, _out) = session.finish();
    assert_eq!(code, 0, "session must exit cleanly");
}
