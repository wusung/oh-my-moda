//! SA-347（REQ-310 批次 3）互動模式：上下文超限後的壓縮重送、自動壓縮關閉時的訊息，以及 `/goal` 的處置。
//!
//! 在 PTY 上執行真正的 ommd，模型是本機 stub；以收到的請求與畫面判定。
#![cfg(target_os = "linux")]

use crate::d214_support::{flat, idle, Term};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SIZE: (u16, u16) = (120, 40);
const SUMMARY_MARK: &str = "CRITICAL: Respond with TEXT ONLY";
const EVALUATOR_MARK: &str = "Goal 完成條件評估器";
const OVERFLOW: &str = "prompt is too long: 250000 tokens > 200000 maximum";
const CLEARED: &str = "Goal cleared after an unrecoverable error";

/// 主請求的回覆。
#[derive(Clone, Copy)]
pub(crate) enum Main {
    Text(&'static str),
    Overflow,
}

/// 收到的請求。
#[derive(Default)]
struct Seen {
    main: Vec<Value>,
    summaries: usize,
    last_summary: String,
    evaluations: usize,
}

#[derive(Default)]
pub(crate) struct Stub {
    main: Vec<Main>,
    verdicts: Vec<&'static str>,
    seen: Mutex<Seen>,
    /// 為真時，收到的摘要請求（主請求）等到放行才回覆。
    pub(crate) hold_summary: AtomicBool,
    pub(crate) hold_main: AtomicBool,
    /// 第一個主請求回報的輸入用量；0 視為 1。
    pub(crate) first_usage: AtomicU64,
    /// 摘要請求的回覆；`None` 為 `SUMMARY-I`。
    pub(crate) summary: Mutex<Option<&'static str>>,
}

impl Stub {
    /// 主請求依序回覆 `main`，用完後回 `END`；goal 評估依序回覆 `verdicts`，用完後為 Met。
    pub(crate) fn start(main: Vec<Main>, verdicts: Vec<&'static str>) -> (Arc<Self>, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Self { main, verdicts, ..Self::default() });
        let shared = stub.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = shared.clone();
                std::thread::spawn(move || shared.serve(stream));
            }
        });
        (stub, port)
    }

    fn serve(&self, mut stream: TcpStream) {
        let (status, body) = match read_body(&mut stream) {
            Some(request) => {
                let held = if request.to_string().contains(SUMMARY_MARK) { &self.hold_summary } else { &self.hold_main };
                let reply = self.reply(request);
                while held.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(5));
                }
                reply
            }
            None => ("404 Not Found", json!({})),
        };
        let body = body.to_string();
        let len = body.len();
        let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}");
    }

    fn reply(&self, request: Value) -> (&'static str, Value) {
        let raw = request.to_string();
        let mut seen = self.seen.lock().unwrap();
        let mut input_tokens = 1;
        let said = if raw.contains(SUMMARY_MARK) {
            seen.summaries += 1;
            seen.last_summary = raw;
            self.summary.lock().unwrap().unwrap_or("<summary>SUMMARY-I</summary>")
        } else if raw.contains(EVALUATOR_MARK) {
            seen.evaluations += 1;
            self.verdicts.get(seen.evaluations - 1).copied().unwrap_or("Met：完成")
        } else {
            seen.main.push(request);
            if seen.main.len() == 1 {
                input_tokens = self.first_usage.load(Ordering::SeqCst).max(1);
            }
            match self.main.get(seen.main.len() - 1).copied().unwrap_or(Main::Text("END")) {
                Main::Text(said) => said,
                Main::Overflow => {
                    let error = json!({"type": "error", "error": {"type": "invalid_request_error", "message": OVERFLOW}});
                    return ("400 Bad Request", error);
                }
            }
        };
        let message = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub",
            "content": [{"type": "text", "text": said}], "stop_reason": "end_turn",
            "usage": {"input_tokens": input_tokens, "output_tokens": 1}});
        ("200 OK", message)
    }

    /// 主請求、摘要請求、goal 評估各幾次。
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        let seen = self.seen.lock().unwrap();
        (seen.main.len(), seen.summaries, seen.evaluations)
    }

    /// 第 `n` 個主請求（1 起算）的全文。
    pub(crate) fn main_request(&self, n: usize) -> String {
        self.seen.lock().unwrap().main[n - 1].to_string()
    }

    /// 最近一次摘要請求的全文。
    pub(crate) fn last_summary(&self) -> String {
        self.seen.lock().unwrap().last_summary.clone()
    }
}

/// POST 的 JSON 本文；其他請求為 `None`。
fn read_body(stream: &mut TcpStream) -> Option<Value> {
    let (mut buf, mut chunk) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut chunk).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&chunk[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if !buf.starts_with(b"POST ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok())?;
        if buf.len() >= end + 4 + len {
            return serde_json::from_slice(&buf[end + 4..end + 4 + len]).ok();
        }
    }
}

/// 啟動並完成第一回合，讓之後有內容可以壓縮。
fn after_first_turn(sb: &Sandbox, port: u16, env: &[(&str, &str)]) -> Term {
    let mut cmd = sb.command(port, &["--interactive"]);
    cmd.envs(env.iter().copied());
    let mut term = Term::spawn(cmd, SIZE);
    term.send("first-question\r");
    term.wait_done(1);
    term
}

fn shows(term: &Term, text: &str) -> bool {
    let want: String = text.split_whitespace().collect();
    flat(&term.screen().all()).contains(&want)
}

/// 等到畫面出現 `text`，而且回合已結束。
fn wait_shown(term: &Term, text: &str) {
    let want: String = text.split_whitespace().collect();
    term.wait(text, |s| flat(&s.all()).contains(&want) && idle(s));
}

/// 自動壓縮關閉時：不壓縮，顯示原因，之後可以繼續輸入。
#[test]
fn overflow_with_auto_compact_disabled_keeps_the_session() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Main::Text("A1"), Main::Overflow, Main::Text("A3")], vec![]);
    let mut term = after_first_turn(&sb, port, &[("DISABLE_AUTO_COMPACT", "1")]);
    term.send("second-question\r");
    wait_shown(&term, "Context limit reached · /compact or /clear to continue");
    assert_eq!(stub.counts(), (2, 0, 0), "不送摘要請求，也不重送");
    term.send("third-question\r");
    term.wait_done(2);
    assert!(shows(&term, "A3"));
    assert_eq!(stub.counts(), (3, 0, 0));
    assert!(stub.main_request(3).contains("third-question"));
}

/// 對照：自動壓縮開啟時，同樣的錯誤會壓縮並重送，不顯示上述訊息。
#[test]
fn overflow_compacts_and_resends() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Main::Text("A1"), Main::Overflow, Main::Text("A2")], vec![]);
    let mut term = after_first_turn(&sb, port, &[]);
    term.send("second-question\r");
    term.wait_done(2);
    assert!(shows(&term, "A2") && !shows(&term, "Context limit reached"));
    assert_eq!(stub.counts(), (3, 1, 0));
    let resent = stub.main_request(3);
    assert!(resent.contains("SUMMARY-I") && resent.contains("second-question") && !resent.contains("first-question"), "{resent}");
}

/// goal 執行中，壓縮後仍然超限：清除 goal，不重試。
#[test]
fn goal_is_cleared_when_the_resent_request_overflows() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Main::Text("A1"), Main::Overflow, Main::Overflow], vec![]);
    let mut term = after_first_turn(&sb, port, &[]);
    term.send("/goal reach-it\r");
    wait_shown(&term, CLEARED);
    std::thread::sleep(Duration::from_secs(2)); // 重試會立刻送出新的主請求
    assert_eq!(stub.counts(), (3, 1, 0), "主請求、摘要、重送各一次，之後沒有新的請求");
    assert!(!shows(&term, "Retrying"));
    term.send("/goal\r");
    wait_shown(&term, "No goal set.");
}

/// 對照：壓縮後成功，goal 照常評估並自動接續。
#[test]
fn goal_continues_when_the_resent_request_succeeds() {
    let sb = Sandbox::new();
    let main = vec![Main::Text("A1"), Main::Overflow, Main::Text("A2"), Main::Text("A3")];
    let (stub, port) = Stub::start(main, vec!["Not yet met：還差一步", "Met：完成"]);
    let mut term = after_first_turn(&sb, port, &[]);
    term.send("/goal reach-it\r");
    wait_shown(&term, "Goal achieved: reach-it");
    assert!(!shows(&term, CLEARED));
    assert_eq!(stub.counts(), (4, 1, 2));
    assert!(stub.main_request(3).contains("SUMMARY-I"));
    assert!(stub.main_request(4).contains("目標尚未達成"), "未達成時自動開下一回合");
}
