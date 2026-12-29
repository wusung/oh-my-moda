//! D-181：模型文字、`/resume` 與 `/copy` 選單、信任提示不得把終端控制字元原樣送到終端。
//!
//! 在 PTY 上執行真正的 ommd，檢查終端收到的原始位元組；輸出導向檔案時位元組不變。
//! 模型是 127.0.0.1 stub，HOME、cwd 皆隔離，金鑰是假的；OSC 52 的內容是無害字串。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(30);
const COLS: u16 = 80;
/// 中文、組合 emoji（零寬連接符）、變體選擇符與 Tab：顯示不得改變。
const ORDINARY: &str = "中文 👩\u{200d}👩\u{200d}👧 ❤\u{fe0f} ✅";
/// （名稱, 模型送出的序列, 終端上應留下的文字）
const ATTACKS: [(&str, &str, &str); 9] = [
    ("OSC 0", "\x1b]0;D181\x07", ""),
    ("OSC 52", "\x1b]52;c;RDE4MQ==\x1b\\", ""),
    ("清除畫面", "\x1b[2J\x1b[3J\x1b[H", ""),
    ("DCS", "\x1bP1$qm\x1b\\", ""),
    ("CR", "\r", ""),
    ("BS", "\x08\x08", ""),
    ("C1 CSI", "\u{9b}2J", ""),
    ("C1 OSC", "\u{9d}0;D181\u{9c}", ""),
    ("CRLF", "\r\n", "\n"),
];

/// 每種序列一行，前後夾著 `A`、`Z`。
fn attack_text() -> String {
    ATTACKS.iter().map(|(name, seq, _)| format!("{name} A{seq}Z\n")).collect::<String>() + ORDINARY
}

/// `attack_text()` 在終端上應有的樣子（PTY 把 LF 轉成 CR LF）。
fn shown_text() -> String {
    let text = ATTACKS.iter().map(|(name, _, left)| format!("{name} A{left}Z\n")).collect::<String>() + ORDINARY;
    text.replace('\n', "\r\n")
}

/// 互動模式的回覆每列縮排兩格（D-213，FR-315-06）。
fn indented(shown: &str) -> String {
    format!("  {}", shown.replace("\r\n", "\r\n  "))
}

/// 依序回覆 `replies`（各為一則訊息的 content；字串表示以 HTTP 400 回該字串），用完後一律回文字 `END`。
fn start_stub(replies: Vec<Value>) -> (Arc<Mutex<Vec<Value>>>, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let seen = bodies.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            serve(&mut stream, &replies, &seen);
        }
    });
    (bodies, port)
}

fn serve(stream: &mut TcpStream, replies: &[Value], bodies: &Mutex<Vec<Value>>) {
    let Some((head, body)) = read_request(stream) else { return };
    if !head.starts_with("POST ") {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
        return;
    }
    let mut bodies = bodies.lock().unwrap();
    bodies.push(serde_json::from_str(&body).unwrap());
    let content = replies.get(bodies.len() - 1).cloned().unwrap_or_else(|| text("END"));
    if let Some(error) = content.as_str() {
        let _ = write!(
            stream,
            "HTTP/1.1 400 Bad Request\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{error}",
            error.len()
        );
        return;
    }
    let tool = content.as_array().unwrap().iter().any(|b| b["type"] == "tool_use");
    let reply = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
                       "stop_reason": if tool { "tool_use" } else { "end_turn" },
                       "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, String::from_utf8_lossy(&buf[pos + 4..]).into_owned()));
        }
    }
}

fn text(t: &str) -> Value {
    json!([{"type": "text", "text": t}])
}

struct Sandbox(tempfile::TempDir);

impl Sandbox {
    fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d181-").tempdir().unwrap();
        for dir in ["home", "proj", "memory", "sessions", "background"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        Self(root)
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    fn cmd(&self, cwd: &Path, port: u16, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(cwd)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_BACKGROUND_SESSIONS_DIR", self.path("background"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .args(args);
        if !args.contains(&"ultrareview") {
            cmd.env("OMMD_TRUST_WORKSPACE", "1"); // ultrareview 的信任詢問要照常出現
        }
        cmd
    }

    fn tui(&self, port: u16, args: &[&str]) -> Tui {
        Tui::spawn(self.cmd(&self.path("proj"), port, args))
    }

    /// stdin、stdout、stderr 都不是終端。
    fn piped(&self, port: u16, args: &[&str]) -> Output {
        self.cmd(&self.path("proj"), port, args).stdin(Stdio::null()).output().unwrap()
    }

    fn write_session(&self, id: &str, used: u64, name: Option<&str>, first: &str) {
        let record = json!({"id": id, "created_unix": used, "last_used_unix": used, "runs": 1, "name": name});
        std::fs::write(self.path(&format!("sessions/{id}.json")), record.to_string()).unwrap();
        let entry = serde_json::to_string(&oh_my_moda_agent::history::HistoryEntry::User { text: first.into() }).unwrap();
        std::fs::write(self.path(&format!("sessions/{id}.messages.jsonl")), entry + "\n").unwrap();
    }
}

/// 在 PTY 上執行的 ommd。
struct Tui {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Tui {
    fn spawn(mut cmd: Command) -> Self {
        let (master, slave) = pty::open(Some((COLS, 40)));
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), out.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        Self { child: cmd.spawn().unwrap(), master, out }
    }

    fn raw(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn wait_for(&self, needle: &str) {
        let start = Instant::now();
        while !self.raw().contains(needle) {
            assert!(start.elapsed() < STEP, "等不到 {needle:?}；輸出：\n{:?}", self.raw());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 等到 `end` 出現，回傳第一個 `start` 之後、`end` 之前的原始輸出。
    fn between(&self, start: &str, end: &str) -> String {
        self.wait_for(end);
        let raw = self.raw();
        let from = raw.find(start).unwrap_or_else(|| panic!("沒有 {start:?}：{raw:?}")) + start.len();
        let to = raw[from..].find(end).unwrap_or_else(|| panic!("{start:?} 之後沒有 {end:?}：{raw:?}"));
        raw[from..from + to].to_string()
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 除了換行（PTY 轉成 CR LF）與 Tab，不得有控制字元。
fn assert_clean(shown: &str) {
    let text = shown.replace("\r\n", "\n");
    assert!(!text.contains(|c: char| c.is_control() && c != '\n' && c != '\t'), "含有控制字元：{shown:?}");
}

/// 模型文字以 `OMSG` 開頭、`ORDINARY` 結尾；回傳終端收到的這一段。
fn message(tui: &Tui) -> String {
    tui.between("OMSG\r\n", ORDINARY) + ORDINARY
}

fn attack_message() -> String {
    format!("OMSG\n{}", attack_text())
}

#[test]
fn interactive_answer_has_no_terminal_controls() {
    let (bodies, port) = start_stub(vec![text(&attack_message())]);
    let sb = Sandbox::new();
    let mut tui = sb.tui(port, &["--interactive"]);
    tui.wait_for("❯ ");
    tui.send("go\r");
    let shown = message(&tui);
    assert_clean(&shown);
    assert_eq!(shown, indented(&shown_text()));
    // 會話紀錄與送回模型的內容維持原文。
    tui.send("again\r");
    tui.wait_for("END");
    let sent = bodies.lock().unwrap()[1]["messages"].to_string();
    assert!(sent.contains(&json!(attack_message()).to_string()), "{sent}");
}

/// 工具呼叫之前的中間文字走另一條輸出路徑。
#[test]
fn interactive_text_before_a_tool_call_has_no_terminal_controls() {
    let reply = json!([
        {"type": "text", "text": attack_message()},
        {"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "true"}}
    ]);
    let (_bodies, port) = start_stub(vec![reply]);
    let sb = Sandbox::new();
    let mut tui = sb.tui(port, &["--interactive"]);
    tui.wait_for("❯ ");
    tui.send("go\r");
    let shown = message(&tui);
    assert_clean(&shown);
    assert_eq!(shown, indented(&shown_text()));
}

/// 工具標頭的隱形與雙向字元寫法與核准提示相同；中文與 emoji 不變。
#[test]
fn tool_header_shows_invisible_characters() {
    let command = "touch 中文 ✅ ❤\u{fe0f} A\u{200b}B\u{202e}C";
    let reply = json!([{"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": command}}]);
    let (_bodies, port) = start_stub(vec![reply]);
    let sb = Sandbox::new();
    let mut tui = sb.tui(port, &["--interactive"]);
    tui.wait_for("❯ ");
    tui.send("go\r");
    tui.wait_for(" esc to cancel");
    let raw = tui.raw();
    assert!(raw.contains("Bash\x1b[0m(touch 中文 ✅ ❤\u{fe0f} A\\u{200b}B\\u{202e}C)\r\n"), "{raw:?}");
    assert!(!raw.contains(['\u{200b}', '\u{202e}']), "{raw:?}");
}

#[test]
fn print_to_a_terminal_has_no_terminal_controls() {
    let (_bodies, port) = start_stub(vec![text(&attack_message())]);
    let sb = Sandbox::new();
    let shown = message(&sb.tui(port, &["-p", "go"]));
    assert_clean(&shown);
    assert_eq!(shown, shown_text());
}

/// 序列切在兩個文字區塊之間。
#[test]
fn a_sequence_split_in_two_is_removed() {
    let split = json!([{"type": "text", "text": "OMSG\nA\x1b]0;D1"}, {"type": "text", "text": "81\x07Z\x1b[2"}, {"type": "text", "text": format!("JY{ORDINARY}")}]);
    for args in [&["--interactive", "go"][..], &["-p", "go"]] {
        let (_bodies, port) = start_stub(vec![split.clone()]);
        let sb = Sandbox::new();
        let want = format!("AZY{ORDINARY}");
        let want = if args[0] == "-p" { want } else { indented(&want) };
        assert_eq!(message(&sb.tui(port, args)), want, "{args:?}");
    }
}

#[test]
fn output_that_is_not_a_terminal_is_unchanged() {
    let answer = attack_message();
    let (_bodies, port) = start_stub(vec![text(&answer), text(&answer), text(&answer)]);
    let sb = Sandbox::new();
    let out = sb.piped(port, &["-p", "go"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("{answer}\n"));
    for format in ["json", "stream-json"] {
        let out = sb.piped(port, &["-p", "--output-format", format, "go"]);
        let stdout = String::from_utf8(out.stdout).unwrap();
        let last: Value = serde_json::from_str(stdout.lines().last().unwrap()).unwrap();
        assert_eq!(last["result"], json!(answer), "{format}");
    }
}

/// `/resume` 選單：名稱與首則訊息以看得見的寫法顯示，一個 session 一行。
#[test]
fn resume_menu_shows_one_safe_line_per_session() {
    let sb = Sandbox::new();
    let evil = "N\x1b]0;D181\x07\x1b[2J\r\u{9b}2K\n  [9] forged";
    sb.write_session("11111111-1111-4111-8111-111111111111", 300, Some(evil), "x");
    sb.write_session("22222222-2222-4222-8222-222222222222", 200, None, "M\x1b]52;c;RDE4MQ==\x07\x08Z");
    sb.write_session("33333333-3333-4333-8333-333333333333", 100, Some(&"長".repeat(60)), "x");
    let (_bodies, port) = start_stub(vec![]);
    let shown = sb.tui(port, &["--resume"]).between("Resume which session?\r\n", "\r\nEnter number");
    assert_clean(&shown);
    let lines: Vec<&str> = shown.split("\r\n").collect();
    assert_eq!(lines.len(), 3, "{shown:?}");
    assert!(lines[0].starts_with("  [1] 11111111  ") && lines[0].contains(r"N\x1b]0;D181\x07"), "{shown:?}");
    assert!(lines[1].starts_with("  [2] 22222222  ") && lines[1].contains(r"M\x1b]52;c;"), "{shown:?}");
    assert!(lines[2].starts_with("  [3] 33333333  ") && lines[2].contains("長長"), "{shown:?}");
    for line in lines {
        let width: usize = line.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum();
        assert!(width <= COLS as usize, "{line:?} 會被終端自動換行");
    }
}

/// `/copy` 選單的語言標記以看得見的寫法顯示；寫出的內容維持原文。
#[test]
fn copy_menu_is_safe_and_copies_the_original() {
    let answer = "OMSG\n```py\x1b]0;D181\x07\u{9b}2J\nco\x1b[31mde\n```\nEND1";
    let (_bodies, port) = start_stub(vec![text(answer)]);
    let sb = Sandbox::new();
    let mut tui = sb.tui(port, &["--interactive"]);
    tui.wait_for("❯ ");
    tui.send("go\r");
    tui.wait_for("END1");
    tui.send("/copy\r");
    let shown = tui.between("請選擇要複製的內容：\r\n", "輸入編號後");
    assert_clean(&shown);
    assert!(shown.contains(r"  [1] 區塊 1（py\x1b]0;D181\x07\x9b2J）"), "{shown:?}");
    tui.send("w 2 full.txt\r");
    tui.wait_for("寫入檔案：");
    assert_eq!(std::fs::read_to_string(sb.path("proj/full.txt")).unwrap(), answer);
}

/// 資料夾信任提示，以及 stdin 不是終端時的錯誤訊息。
#[test]
fn folder_trust_messages_are_safe() {
    let sb = Sandbox::new();
    let dir = sb.path("p\x1b]0;D181\x07\u{9b}2J");
    std::fs::create_dir(&dir).unwrap();
    let visible = r"p\x1b]0;D181\x07\x9b2J";
    let (_bodies, port) = start_stub(vec![]);
    let shown = Tui::spawn(sb.cmd(&dir, port, &["ultrareview"])).between("Do you trust the files in ", "[y/N] ");
    assert_clean(&shown);
    assert!(shown.replace("\r\n    ", "").contains(visible), "{shown:?}");

    let out = sb.cmd(&dir, port, &["ultrareview"]).stdin(Stdio::null()).output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_clean(&err);
    assert!(err.contains(visible) && err.contains("is not trusted and stdin is not a terminal"), "{err:?}");
}

/// 背景工作階段的 log 存的是原文；顯示到終端時過濾，導向檔案時不變。
#[test]
fn background_log_is_filtered_only_on_a_terminal() {
    let sb = Sandbox::new();
    let id = "44444444-4444-4444-8444-444444444444";
    let log = sb.path("background/x.log");
    let record = json!({"id": id, "short_id": "44444444", "name": null, "status": "stopped", "created_unix": 1,
                        "cwd": null, "agent_type": "default", "log_path": log});
    std::fs::write(sb.path(&format!("background/{id}.json")), record.to_string()).unwrap();
    std::fs::write(&log, attack_message()).unwrap();
    let (_bodies, port) = start_stub(vec![]);
    for command in ["logs", "attach"] {
        assert_eq!(message(&sb.tui(port, &[command, "44444444"])), shown_text(), "{command}");
        let out = sb.piped(port, &[command, "44444444"]);
        assert_eq!(String::from_utf8(out.stdout).unwrap(), attack_message(), "{command}");
    }
}

/// D-186：端點錯誤的本文會印在錯誤訊息中。
const ERROR: &str = "ERR\\x1b]52;c;RDE4Ng==\\x07\\x1b]0;D186\\x07\\x1b[2J\\u{9b}2JEND";

#[test]
fn endpoint_errors_have_no_terminal_controls() {
    for args in [&["--interactive", "go"][..], &["-p", "go"]] {
        let (_bodies, port) = start_stub(vec![json!(ERROR)]);
        let sb = Sandbox::new();
        assert_eq!(sb.tui(port, args).between("returned HTTP 400: ", "END"), "ERR", "{args:?}");
    }
    let (_bodies, port) = start_stub(vec![json!(ERROR)]);
    let stderr = String::from_utf8(Sandbox::new().piped(port, &["-p", "go"]).stderr).unwrap();
    assert!(stderr.contains(ERROR), "{stderr:?}");
}

/// `auto-mode critique` 印出的模型回覆：終端上過濾，導向檔案時不變。
#[test]
fn critique_is_filtered_only_on_a_terminal() {
    let (_bodies, port) = start_stub(vec![text(&attack_message()), text(&attack_message())]);
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), r#"{"autoMode":{"allow":["run tests"]}}"#).unwrap();
    assert_eq!(message(&sb.tui(port, &["auto-mode", "critique"])), shown_text());
    let out = sb.piped(port, &["auto-mode", "critique"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("{}\\n", attack_message()));
}
