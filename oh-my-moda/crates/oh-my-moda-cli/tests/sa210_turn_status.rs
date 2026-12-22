//! SA-210（REQ-207 FR-207-05／06、REQ-249 FR-249-04）：進度列、完成列與啟動畫面的端到端測試。
//!
//! 以 PTY 驅動真正的 `ommd --interactive`（隔離 HOME），模型是 127.0.0.1 的 SSE stub，
//! 可控制等待、thinking 與輸出的時間。只驗格式，不驗特定動詞。
//! thinking 10／20／30 秒與 1 分鐘以上的寫法由單元測試驗證，這裡只跑短時間案例。
#![cfg(target_os = "linux")]

use regex::Regex;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// 單一等待條件的上限（到時才算失敗，不是同步用的固定等待）。
const STEP: Duration = Duration::from_secs(20);
/// 120x40 時進度列所在的列（底部區 6 列的第一列）。
const PROGRESS_ROW: u16 = 35;
const WAITING: &str = r"^[·✢*✶✻✽] \S+…$";
const RECEIVED: &str = r"^[·✢*✶✻✽] \S+… \((?:\d+m )?\d+s · ↓ (?:\d{1,3}|[1-9]\d*\.\dk) tokens(?: · (?:thinking|still thinking|thinking more|thinking some more|thought for \d+s))?\)$";
const DONE: &str = r"(?m)^✻ \S+ for ((?:\d+m )?\d+s) · done \d{1,2}:\d{2} (?:AM|PM)$";

/// 一則模型回應的腳本。
#[derive(Clone)]
enum Act {
    Wait(u64),
    Event(Value),
    /// 直接以此狀態碼回錯誤（只能是第一個動作）。
    Fail(u16),
}
use Act::{Event, Fail, Wait};

fn message_start() -> Act {
    Event(json!({ "type": "message_start", "message": { "id": "m", "type": "message", "role": "assistant", "model": "stub",
        "content": [], "usage": { "input_tokens": 1, "output_tokens": 0 } } }))
}

fn block(index: u32, content: Value) -> Act {
    Event(json!({ "type": "content_block_start", "index": index, "content_block": content }))
}

fn delta(index: u32, delta: Value) -> Act {
    Event(json!({ "type": "content_block_delta", "index": index, "delta": delta }))
}

fn block_stop(index: u32) -> Act {
    Event(json!({ "type": "content_block_stop", "index": index }))
}

fn finish(reason: &str, output_tokens: u64) -> [Act; 2] {
    [
        Event(json!({ "type": "message_delta", "delta": { "stop_reason": reason }, "usage": { "output_tokens": output_tokens } })),
        Event(json!({ "type": "message_stop" })),
    ]
}

/// 等 `wait` 毫秒後一次回完文字。
fn reply(wait: u64, text: &str) -> Vec<Act> {
    let mut acts = vec![Wait(wait), message_start(), block(0, json!({ "type": "text", "text": "" }))];
    acts.extend([delta(0, json!({ "type": "text_delta", "text": text })), block_stop(0)]);
    acts.extend(finish("end_turn", 7));
    acts
}

fn bash_call(command: &str) -> Vec<Act> {
    let args = json!({ "command": command }).to_string();
    let mut acts = vec![message_start(), block(0, json!({ "type": "tool_use", "id": "t1", "name": "bash", "input": {} }))];
    acts.extend([delta(0, json!({ "type": "input_json_delta", "partial_json": args })), block_stop(0)]);
    acts.extend(finish("tool_use", 640));
    acts
}

/// 第 n 個 POST 依 `script[n]` 回應（最後一則重複使用）；回傳（port, 收到的 POST 數）。
fn start_stub(script: Vec<Vec<Act>>) -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let (posts, script) = (Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(script)));
    let count = posts.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (count, script) = (count.clone(), script.clone());
            std::thread::spawn(move || {
                let _ = serve(stream, &count, &script);
            });
        }
    });
    (port, posts)
}

fn serve(stream: TcpStream, posts: &AtomicUsize, script: &Mutex<Vec<Vec<Act>>>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(STEP))?;
    let mut reader = BufReader::new(stream);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut len = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        if let Some(v) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    reader.read_exact(&mut vec![0u8; len])?;
    let out = reader.get_mut();
    if !request.starts_with("POST ") {
        return write!(out, "HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}");
    }
    let n = posts.fetch_add(1, Ordering::SeqCst);
    let acts = {
        let script = script.lock().unwrap();
        script[n.min(script.len() - 1)].clone()
    };
    let mut started = false;
    for act in acts {
        match act {
            Wait(ms) => std::thread::sleep(Duration::from_millis(ms)),
            Fail(code) => {
                let body = json!({ "type": "error", "error": { "type": "invalid_request_error", "message": "stub-failure" } }).to_string();
                return write!(out, "HTTP/1.1 {code} Error\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            }
            Event(event) => {
                if !std::mem::replace(&mut started, true) {
                    write!(out, "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n")?;
                }
                write!(out, "event: {}\ndata: {event}\n\n", event["type"].as_str().unwrap())?;
                out.flush()?;
            }
        }
    }
    Ok(())
}

/// 開一組 PTY，回傳 (master, slave)；兩端都設 `O_CLOEXEC`，並行測試的子行程不會繼承。
fn open_pty(cols: u16, rows: u16) -> (File, File) {
    unsafe {
        let fd = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(fd >= 0, "posix_openpt failed");
        let master = OwnedFd::from_raw_fd(fd);
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0, "ptsname_r failed");
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0, "open pty slave failed");
        let size = libc::winsize { ws_row: rows, ws_col: cols, ws_xpixel: 0, ws_ypixel: 0 };
        assert_eq!(libc::ioctl(slave, libc::TIOCSWINSZ, &size), 0, "TIOCSWINSZ failed");
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (File::from(master), File::from_raw_fd(slave))
    }
}

fn command(root: &TempDir, port: u16, settings: &Value) -> Command {
    let (home, proj) = (root.path().join("home"), root.path().join("proj"));
    std::fs::create_dir_all(home.join(".ommd")).unwrap();
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(home.join(".ommd/settings.json"), settings.to_string()).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.args(["--interactive", "--permission-mode", "bypassPermissions"])
        .current_dir(&proj)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", &home)
        .env("OMMD_SESSIONS_DIR", root.path().join("sessions"))
        .env("OMMD_MEMORY_DIR", root.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "stub")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("LC_ALL", "C.UTF-8")
        .env("TERM", "xterm-256color")
        .env("NO_COLOR", "1");
    cmd
}

fn temp_root() -> TempDir {
    tempfile::Builder::new().prefix("ommd-sa210-").tempdir().unwrap()
}

struct Session {
    master: File,
    child: Child,
    out: Vec<u8>,
    posts: Arc<AtomicUsize>,
    _root: TempDir,
}

impl Session {
    fn start(script: Vec<Vec<Act>>) -> Self {
        Self::launch(script, json!({}), (120, 40))
    }

    fn launch(script: Vec<Vec<Act>>, settings: Value, (cols, rows): (u16, u16)) -> Self {
        let (port, posts) = start_stub(script);
        let root = temp_root();
        let (master, slave) = open_pty(cols, rows);
        let mut cmd = command(&root, port, &settings);
        cmd.stdin(Stdio::from(slave.try_clone().unwrap()))
            .stdout(Stdio::from(slave.try_clone().unwrap()))
            .stderr(Stdio::from(slave));
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().expect("spawn ommd");
        let mut s = Session { master, child, out: Vec::new(), posts, _root: root };
        s.wait("提示列", |s| s.text(0).contains("❯ "));
        s
    }

    fn drain(&mut self) {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = self.master.read(&mut buf) {
            self.out.extend_from_slice(&buf[..n]);
        }
    }

    fn raw(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.out[from..]).into_owned()
    }

    /// 去掉控制序列後的輸出。
    fn text(&self, from: usize) -> String {
        let csi = Regex::new(r"\x1b(?:\[[0-9;?]*[A-Za-z]|[78DM])").unwrap();
        csi.replace_all(&self.raw(from), "").replace('\r', "")
    }

    fn wait(&mut self, what: &str, mut done: impl FnMut(&Self) -> bool) {
        let start = Instant::now();
        loop {
            self.drain();
            if done(self) {
                return;
            }
            assert!(start.elapsed() < STEP, "等不到「{what}」：{:?}", self.text(0));
            let mut pfd = libc::pollfd { fd: self.master.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            unsafe { libc::poll(&mut pfd, 1, 20) };
        }
    }

    /// 再讀 `ms` 毫秒的輸出（確認「沒有」後續輸出時用）。
    fn settle(&mut self, ms: u64) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(ms) {
            self.drain();
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 送出按鍵，回傳送出前的輸出位置。
    fn send(&mut self, keys: &str) -> usize {
        self.drain();
        let mark = self.out.len();
        self.master.write_all(keys.as_bytes()).expect("write pty");
        mark
    }

    /// 依時間順序，進度列每次重畫的內容（空字串＝清掉）。
    fn progress(&self, from: usize) -> Vec<String> {
        let row = Regex::new(&format!(r"\x1b\[{PROGRESS_ROW};1H\x1b\[0m\x1b\[2K([^\x1b]*)\x1b")).unwrap();
        row.captures_iter(&self.raw(from)).map(|c| c[1].to_string()).collect()
    }

    /// 送一行，等回合結束（進度列出現後又清掉），回傳送出前的位置與經過時間。
    fn turn(&mut self, line: &str) -> (usize, Duration) {
        let started = Instant::now();
        let mark = self.send(&format!("{line}\r"));
        self.wait("回合結束", |s| {
            let rows = s.progress(mark);
            rows.iter().any(|r| !r.is_empty()) && rows.last().is_some_and(String::is_empty)
        });
        let took = started.elapsed();
        self.settle(400); // 完成列與多印的內容都要收進來
        (mark, took)
    }

    /// `from` 之後的完成列，回傳各列的秒數。
    fn done_secs(&self, from: usize) -> Vec<u64> {
        let text = self.text(from);
        let secs = |t: &str| t.split(' ').fold(0, |acc, p| match p.strip_suffix('m') {
            Some(m) => acc + m.parse::<u64>().unwrap() * 60,
            None => acc + p.trim_end_matches('s').parse::<u64>().unwrap(),
        });
        Regex::new(DONE).unwrap().captures_iter(&text).map(|c| secs(&c[1])).collect()
    }

    /// 恰好印一列完成列，秒數與實際相差不超過 1 秒。
    fn assert_done(&self, from: usize, took: Duration) {
        let secs = self.done_secs(from);
        assert_eq!(secs.len(), 1, "完成列應恰好一列：{:?}", self.text(from));
        assert!(secs[0].abs_diff(took.as_secs()) <= 1, "顯示 {}s，實際 {took:?}", secs[0]);
        assert!(!self.text(0).contains("Completed in"));
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 進度列的 token 數（`3.2k` → 3200）。
fn tokens(row: &str) -> Option<u64> {
    let shown = row.split("↓ ").nth(1)?.split(" tokens").next()?;
    Some(match shown.strip_suffix('k') {
        Some(k) => (k.parse::<f64>().unwrap() * 1000.0).round() as u64,
        None => shown.parse().unwrap(),
    })
}

fn verb(row: &str) -> &str {
    row.split(' ').nth(1).unwrap_or_default().trim_end_matches('…')
}

/// 每一列都符合兩種格式之一，且同一回合動詞不變、token 數不變小；回傳非空的列。
fn check_rows(rows: &[String]) -> Vec<String> {
    let (waiting, received) = (Regex::new(WAITING).unwrap(), Regex::new(RECEIVED).unwrap());
    let rows: Vec<String> = rows.iter().filter(|r| !r.is_empty()).cloned().collect();
    assert!(!rows.is_empty(), "沒有進度列");
    for row in &rows {
        assert!(waiting.is_match(row) || received.is_match(row), "進度列格式不符：{row:?}");
        assert_eq!(verb(row), verb(&rows[0]), "同一回合動詞不可變：{rows:?}");
    }
    let shown: Vec<u64> = rows.iter().filter_map(|r| tokens(r)).collect();
    assert!(shown.is_sorted(), "token 數不可變小：{shown:?}");
    // 收到回應後不會退回沒有括號的寫法。
    let first = rows.iter().position(|r| received.is_match(r)).unwrap_or(rows.len());
    assert!(rows[first..].iter().all(|r| received.is_match(r)), "{rows:?}");
    rows
}

/// AC-207-05：收到前後的格式、符號輪替、token 寫法、結束後消失。
#[test]
fn progress_row_follows_the_stream() {
    let text = |chars: usize| delta(0, json!({ "type": "text_delta", "text": "x".repeat(chars) }));
    let mut acts = vec![Wait(1000), message_start(), block(0, json!({ "type": "text", "text": "" })), text(400)];
    acts.extend([Wait(800), text(7600), Wait(800), block_stop(0)]);
    acts.push(Event(json!({ "type": "message_delta", "delta": { "stop_reason": "end_turn" }, "usage": { "output_tokens": 3210 } })));
    acts.extend([Wait(500), Event(json!({ "type": "message_stop" }))]);
    let mut s = Session::start(vec![acts]);
    let (mark, took) = s.turn("go");
    let rows = check_rows(&s.progress(mark));
    assert!(Regex::new(WAITING).unwrap().is_match(&rows[0]), "收到前不顯示括號：{rows:?}");
    let shown: Vec<u64> = rows.iter().filter_map(|r| tokens(r)).collect();
    assert!(shown.iter().any(|t| (1..1000).contains(t)), "串流中應有估算值：{rows:?}");
    assert!(rows.iter().any(|r| r.contains("↓ 2.0k tokens")), "{rows:?}");
    assert!(rows.last().unwrap().contains("↓ 3.2k tokens"), "最後改用實際值：{rows:?}");
    let mut symbols: Vec<char> = rows.iter().filter_map(|r| r.chars().next()).collect();
    symbols.sort_unstable();
    symbols.dedup();
    assert!(symbols.len() >= 3, "符號應輪替：{symbols:?}");
    assert!(!s.text(0).contains("k k tokens"));
    s.assert_done(mark, took);
}

/// AC-207-05：thinking 期間與結束後的加註；結束約 2 秒後移除。
#[test]
fn thinking_note_appears_and_expires() {
    let mut acts = vec![message_start(), Wait(300), block(0, json!({ "type": "thinking", "thinking": "" }))];
    acts.extend([delta(0, json!({ "type": "thinking_delta", "thinking": "hmm ".repeat(80) })), Wait(2200), block_stop(0)]);
    acts.extend([block(1, json!({ "type": "text", "text": "" })), delta(1, json!({ "type": "text_delta", "text": "ok" })), Wait(3000), block_stop(1)]);
    acts.extend(finish("end_turn", 90));
    let mut s = Session::start(vec![acts]);
    let (mark, _) = s.turn("go");
    let rows = check_rows(&s.progress(mark));
    let at = |what: &str| rows.iter().position(|r| r.contains(what)).unwrap_or_else(|| panic!("沒有「{what}」：{rows:?}"));
    let (thinking, thought) = (at("tokens · thinking)"), at("tokens · thought for "));
    assert!(thinking < thought, "{rows:?}");
    let secs: u64 = rows[thought].split("thought for ").nth(1).unwrap().trim_end_matches("s)").parse().unwrap();
    assert!((1..=3).contains(&secs), "{:?}", rows[thought]);
    assert!(rows.last().unwrap().ends_with(" tokens)"), "加註應已移除：{rows:?}");
}

/// AC-207-06：立即完成與 3 秒的回合各印一列。
#[test]
fn done_line_for_instant_and_short_turns() {
    let mut s = Session::start(vec![reply(0, "FAST"), reply(3000, "SLOW")]);
    let (mark, took) = s.turn("one");
    s.assert_done(mark, took);
    let text = s.text(mark);
    assert!(text.find("● FAST").unwrap() < text.find(" · done ").unwrap(), "完成列在回答之後：{text:?}");
    let (mark, took) = s.turn("two");
    assert!(took >= Duration::from_secs(3));
    s.assert_done(mark, took);
}

/// AC-207-06：含工具的回合只印一列，時間含工具執行；工具執行中進度列保留（FR-207-05）。
#[test]
fn tool_turn_keeps_progress_and_prints_one_done_line() {
    let mut s = Session::start(vec![bash_call("sleep 2; echo TOOL_$((40+2))"), reply(0, "END")]);
    let (mark, took) = s.turn("go");
    assert!(took >= Duration::from_secs(2), "{took:?}");
    let rows = check_rows(&s.progress(mark));
    assert!(rows.iter().filter(|r| r.contains("↓ 640 tokens")).count() >= 5, "工具執行中保留：{rows:?}");
    assert!(s.text(mark).contains("TOOL_42"));
    s.assert_done(mark, took);
}

/// Lead 裁決 6：`/goal` 自動接續的多次模型呼叫（含評估）是同一回合，只印一列、動詞不變。
#[test]
fn goal_rounds_count_as_one_turn() {
    let script = vec![reply(700, "round-one"), reply(700, "Not yet met: more"), bash_call("echo X"), reply(700, "round-two"), reply(700, "Met: fine")];
    let mut s = Session::start(script);
    let started = Instant::now();
    let mark = s.send("/goal finish it\r");
    s.wait("goal 達成與完成列", |s| s.text(mark).contains("Goal achieved") && !s.done_secs(mark).is_empty());
    let took = started.elapsed();
    s.settle(500);
    assert_eq!(s.posts.load(Ordering::SeqCst), 5);
    s.assert_done(mark, took);
    check_rows(&s.progress(mark));
}

/// v0.10.0 沒有 D-106：`/goal` 評估期間沒有 Esc 監看器畫出按鍵，也沒有接管 SIGINT，
/// 因此 ECHO 必須開著。啟動一個評估請求延遲 `hold` 毫秒的 session，等到評估進行中。
fn goal_evaluating(hold: u64) -> (Session, usize, Instant) {
    let mut s = Session::start(vec![reply(0, "round-one"), reply(hold, "Met: fine"), reply(0, "AFTER-GOAL")]);
    let started = Instant::now();
    let mark = s.send("/goal finish it\r");
    s.wait("評估請求", |s| s.posts.load(Ordering::SeqCst) == 2);
    s.settle(300);
    (s, mark, started)
}

fn echo_on(s: &Session) -> bool {
    // SAFETY: tcgetattr 只寫入該結構；PTY 主控端回報的是從端的設定。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(s.master.as_raw_fd(), &mut t), 0, "tcgetattr failed");
        t.c_lflag & libc::ECHO != 0
    }
}

fn wait_exit(s: &mut Session) -> std::process::ExitStatus {
    let start = Instant::now();
    loop {
        if let Some(status) = s.child.try_wait().unwrap() {
            return status;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "行程應結束：{:?}", s.text(0));
        s.settle(50);
    }
}

/// 評估期間輸入的字立即可見，評估後留在輸入列；完成列只印一列，時間含評估。
/// 之後按 Enter 照常送出並收到回覆，輸入列仍可用，`/exit` 正常離開。
#[test]
fn typing_during_goal_evaluation_is_visible() {
    let (mut s, mark, started) = goal_evaluating(3000);
    let echo = echo_on(&s);
    let typed = s.send("hello");
    s.settle(1000);
    let during = s.text(typed);
    assert!(!during.contains("Goal achieved"), "評估應仍在進行：{during:?}");
    assert!(echo && during.contains("hello"), "評估期間 ECHO={echo}，輸入 hello 後的輸出：{during:?}");
    s.wait("goal 達成與完成列", |s| s.text(mark).contains("Goal achieved") && !s.done_secs(mark).is_empty());
    let took = started.elapsed();
    s.settle(500);
    assert!(took >= Duration::from_secs(3), "{took:?}");
    s.assert_done(mark, took);
    let text = s.text(mark);
    assert!(text.split("Goal achieved").nth(1).unwrap().contains("❯ hello"), "評估後應留在輸入列：{text:?}");
    assert_eq!(s.posts.load(Ordering::SeqCst), 2, "按 Enter 之前不可送出");

    let sent = s.send("\r");
    s.wait("hello 的回覆與完成列", |s| s.text(sent).contains("● AFTER-GOAL") && !s.done_secs(sent).is_empty());
    s.settle(500);
    assert_eq!(s.posts.load(Ordering::SeqCst), 3);
    assert!(s.text(sent).contains("> hello"), "送出的訊息應為 hello：{:?}", s.text(sent));
    let next = s.send("/exit");
    s.wait("輸入列可再次輸入", |s| s.text(next).contains("❯ /exit"));
    s.send("\r");
    let status = wait_exit(&mut s);
    assert!(status.success() && echo_on(&s), "/exit 後應正常結束並恢復 ECHO：{status:?}");
    assert_eq!(s.posts.load(Ordering::SeqCst), 3, "不應有多餘的請求");
}

/// 評估期間按 Ctrl+C：行程結束，終端的 ECHO 仍開著。
#[test]
fn ctrl_c_during_goal_evaluation_leaves_echo_on() {
    let (mut s, _, _) = goal_evaluating(15_000);
    s.send("\x03");
    wait_exit(&mut s);
    assert!(echo_on(&s), "行程結束後 ECHO 應開著");
}

/// AC-207-06：Esc 中斷與 HTTP 400 的回合都不印；下一個正常回合照印，時間重新起算。
#[test]
fn interrupted_and_failed_turns_print_no_done_line() {
    let mut s = Session::start(vec![reply(15_000, "NEVER"), vec![Fail(400)], reply(0, "GOOD")]);
    let mark = s.send("one\r");
    s.wait("第一個請求", |s| s.posts.load(Ordering::SeqCst) == 1 && s.progress(mark).iter().any(|r| !r.is_empty()));
    s.settle(1500);
    s.send("\x1b");
    s.wait("中斷訊息", |s| s.text(mark).contains("Interrupted"));
    s.settle(500);
    assert_eq!(s.done_secs(mark), [0u64; 0], "{:?}", s.text(mark));
    assert_eq!(s.progress(mark).last().map(String::as_str), Some(""), "中斷後進度列消失");
    let (mark, _) = s.turn("two");
    assert!(s.text(mark).contains("stub-failure"), "{:?}", s.text(mark));
    assert_eq!(s.done_secs(mark), [0u64; 0], "{:?}", s.text(mark));
    let (mark, took) = s.turn("three");
    s.assert_done(mark, took);
}

/// AC-207-06：`showTurnDuration: false` 不印，進度列照常。
#[test]
fn show_turn_duration_false_hides_the_line() {
    let mut s = Session::launch(vec![reply(300, "ANSWER")], json!({ "showTurnDuration": false }), (120, 40));
    let (mark, _) = s.turn("go");
    assert!(s.text(mark).contains("● ANSWER"));
    assert!(!s.text(mark).contains(" · done "), "{:?}", s.text(mark));
    check_rows(&s.progress(mark));
}

/// Lead 裁決 5：放不下底部區而逐行輸出時，完成列仍要印。
#[test]
fn small_terminal_still_prints_the_done_line() {
    let mut s = Session::launch(vec![reply(0, "TINY")], json!({}), (60, 7));
    let started = Instant::now();
    let mark = s.send("go\r");
    s.wait("完成列", |s| !s.done_secs(mark).is_empty());
    let took = started.elapsed();
    s.settle(300);
    s.assert_done(mark, took);
}

/// Lead 裁決 5：stdin 不是終端時輸出不變。
#[test]
fn piped_input_prints_no_done_line() {
    let (port, _) = start_stub(vec![reply(0, "PIPED")]);
    let root = temp_root();
    let mut child = command(&root, port, &json!({}))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"go\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(all.contains("PIPED"), "{all}");
    assert!(!all.contains(" · done ") && !all.contains('✻') && !all.contains("Suggestions"), "{all}");
}

/// AC-249-04、AC-207-07：啟動時與空 Enter 後都沒有建議清單；空 Enter 不在對話區輸出任何內容。
#[test]
fn no_suggestion_list_at_startup_or_after_empty_enter() {
    let mut s = Session::start(vec![reply(0, "ok")]);
    s.settle(500);
    let item = Regex::new(r"(?m)^\s*(?:\d+[.)] |/help$|/exit$|/clear$|/config$)").unwrap();
    let startup = s.text(0);
    assert!(startup.contains("Welcome to") && startup.contains("Type /help for available commands"), "{startup:?}");
    assert!(!startup.contains("Suggestions") && !item.is_match(&startup), "啟動時不得列出建議：{startup:?}");
    let mark = s.send("\r");
    s.settle(800);
    let after = s.text(mark);
    assert!(!after.contains("Suggestions") && !item.is_match(&after), "空 Enter 後不得列出建議：{after:?}");
    assert!(!after.contains("> \n") && !after.contains(" · done "), "空 Enter 不產生輸出：{after:?}");
    assert_eq!(s.posts.load(Ordering::SeqCst), 0);
}
