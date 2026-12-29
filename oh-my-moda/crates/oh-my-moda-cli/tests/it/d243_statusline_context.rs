//! D-243（REQ-076 FR-076-08、AC-076-07～09）：狀態列的 `context_window` 以主對話最近一次回應計算。
//!
//! 隔離 HOME、假金鑰、127.0.0.1 stub；以 pty 執行互動模式，讀取 statusLine 命令收到的 JSON。
#![cfg(unix)]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(40);
const ID: &str = "d2430000-0000-4000-8000-000000000001";
const SUBAGENT_PROMPT: &str = "D243-SUBAGENT-PROMPT";

/// stub 對一個請求的回應：content、stop_reason 與 usage（`None` 為端點不回報）。
struct Reply {
    content: Value,
    stop: &'static str,
    usage: Option<Value>,
}

fn usage(input: u64, creation: u64, read: u64, output: u64) -> Value {
    json!({
        "input_tokens": input, "cache_creation_input_tokens": creation,
        "cache_read_input_tokens": read, "output_tokens": output,
    })
}

fn say(usage: impl Into<Option<Value>>) -> Option<Reply> {
    Some(Reply { content: json!({"type": "text", "text": "stub reply"}), stop: "end_turn", usage: usage.into() })
}

fn call(name: &str, input: Value, usage: Value) -> Option<Reply> {
    let content = json!({"type": "tool_use", "id": format!("toolu_{name}"), "name": name, "input": input});
    Some(Reply { content, stop: "tool_use", usage: Some(usage) })
}

fn read_request(stream: &mut TcpStream) -> Option<(bool, Value)> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            let body = serde_json::from_slice(&buf[pos + 4..]).unwrap_or_default();
            return Some((head.starts_with("get "), body));
        }
    }
    None
}

/// 把回應編成 SSE：輸入與快取在 `message_start`，輸出在 `message_delta`。
fn sse(reply: &Reply) -> String {
    let mut start = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": []});
    let mut delta = json!({"type": "message_delta", "delta": {"stop_reason": reply.stop}});
    if let Some(usage) = &reply.usage {
        start["usage"] = usage.clone();
        start["usage"]["output_tokens"] = json!(1);
        delta["usage"] = json!({"output_tokens": usage["output_tokens"]});
    }
    let mut block = reply.content.clone();
    let part = if block["type"] == "text" {
        let text = std::mem::replace(&mut block["text"], json!(""));
        json!({"type": "text_delta", "text": text})
    } else {
        let input = std::mem::replace(&mut block["input"], json!({}));
        json!({"type": "input_json_delta", "partial_json": input.to_string()})
    };
    let events = [
        json!({"type": "message_start", "message": start}),
        json!({"type": "content_block_start", "index": 0, "content_block": block}),
        json!({"type": "content_block_delta", "index": 0, "delta": part}),
        json!({"type": "content_block_stop", "index": 0}),
        delta,
        json!({"type": "message_stop"}),
    ];
    events.iter().map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap())).collect()
}

fn serve(mut stream: TcpStream, script: &Mutex<std::vec::IntoIter<Option<Reply>>>, stream_reply: bool) {
    let Some((get, body)) = read_request(&mut stream) else { return };
    let (status, kind, out) = if get {
        let list = json!({"data": [{"id": "claude-sonnet-4", "context_window": 400_000}]});
        ("200 OK", "application/json", list.to_string())
    } else if body["messages"][0].to_string().contains(SUBAGENT_PROMPT) {
        let reply = json!({"id": "sub", "type": "message", "role": "assistant", "model": "stub", "stop_reason": "end_turn",
            "content": [{"type": "text", "text": "sub done"}], "usage": usage(150_000, 0, 0, 7)});
        ("200 OK", "application/json", reply.to_string())
    } else {
        match script.lock().unwrap().next().flatten() {
            Some(reply) if stream_reply => ("200 OK", "text/event-stream", sse(&reply)),
            Some(reply) => {
                let mut message = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub",
                    "content": [reply.content], "stop_reason": reply.stop});
                if let Some(usage) = reply.usage {
                    message["usage"] = usage;
                }
                ("200 OK", "application/json", message.to_string())
            }
            None => {
                let error = json!({"type": "error", "error": {"type": "invalid_request_error", "message": "stub refused"}});
                ("400 Bad Request", "application/json", error.to_string())
            }
        }
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}",
        out.len()
    );
}

/// 隔離環境；`script` 依序回覆主對話請求，`None` 或用完時回 400。
struct Env {
    root: tempfile::TempDir,
    port: u16,
}

impl Env {
    fn new(stream_reply: bool, script: Vec<Option<Reply>>) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d243-").tempdir().unwrap();
        for dir in ["home/.claude", "work", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let status = root.path().join("status.json");
        let command = format!("cat > '{0}.new' && mv '{0}.new' '{0}'", status.display());
        let settings = json!({"statusLine": {"type": "command", "command": command}});
        std::fs::write(root.path().join("home/.claude/settings.json"), settings.to_string()).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let script = Arc::new(Mutex::new(script.into_iter()));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let script = Arc::clone(&script);
                std::thread::spawn(move || serve(stream, &script, stream_reply));
            }
        });
        Self { root, port }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.path().join(rel)
    }

    fn transcript(&self) -> PathBuf {
        self.path(&format!("sessions/{ID}.messages.jsonl"))
    }

    /// 隔離環境下的 `ommd`。
    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path("work"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("TMPDIR", self.path("tmp"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "claude-sonnet-4")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1");
        cmd
    }

    /// 啟動互動模式，回傳會話與第一次的狀態列 JSON。
    fn start(&self, args: &[&str]) -> (Session<'_>, Value) {
        let _ = std::fs::remove_file(self.path("status.json"));
        let mut cmd = self.command();
        cmd.args(["--permission-mode", "bypassPermissions"]).args(args);
        let (master, slave) = pty::open(Some((0, 0)));
        let child = pty::spawn(cmd, &slave);
        drop(slave);
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let session = Session { env: self, _child: child, master, out };
        let first = session.next_status();
        (session, first)
    }
}

struct Session<'a> {
    env: &'a Env,
    _child: pty::PtyChild,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Session<'_> {
    /// 等狀態列命令寫出新的 JSON 並取走。
    fn next_status(&self) -> Value {
        let (path, start) = (self.env.path("status.json"), Instant::now());
        loop {
            if let Ok(text) = std::fs::read_to_string(&path) {
                std::fs::remove_file(&path).unwrap();
                return serde_json::from_str(&text).unwrap();
            }
            let screen = || String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned();
            assert!(start.elapsed() < DEADLINE, "狀態列沒有更新；畫面：\n{}", screen());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 送出一則訊息，回傳回合結束後的狀態列 JSON。
    fn turn(&mut self, line: &str) -> Value {
        self.master.write_all(format!("{line}\n").as_bytes()).unwrap();
        self.next_status()
    }
}

fn assert_totals(status: &Value, input: u64, output: u64) {
    let context = &status["context_window"];
    assert_eq!((&context["total_input_tokens"], &context["total_output_tokens"]), (&json!(input), &json!(output)), "{status}");
}

/// 第一次回應前，以及壓縮後到下一次回應前。
fn assert_no_usage(status: &Value) {
    assert_totals(status, 0, 0);
    for key in ["current_usage", "used_percentage", "remaining_percentage"] {
        assert_eq!(status["context_window"].get(key), Some(&Value::Null), "{key}：{status}");
    }
    assert_eq!(status["exceeds_200k_tokens"], false, "{status}");
}

/// AC-076-07：兩輪都是單次回應的用量。
fn two_rounds(stream: bool) {
    let env = Env::new(stream, vec![say(usage(1000, 200, 500, 20)), say(usage(1000, 200, 500, 20))]);
    let (mut session, _) = env.start(&["--session-id", ID]);
    for prompt in ["one", "two"] {
        let status = session.turn(prompt);
        assert_totals(&status, 1700, 20);
        assert_eq!(status["context_window"]["current_usage"], usage(1000, 200, 500, 20), "{status}");
    }
    let transcript = std::fs::read_to_string(env.transcript()).unwrap();
    let saved: Vec<Value> = transcript.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let replies: Vec<&Value> = saved.iter().filter(|l| l["type"] == "assistant").map(|l| &l["usage"]).collect();
    assert_eq!(replies.len(), 2);
    for got in &replies {
        assert_eq!(got["input_tokens"], 1000);
        assert_eq!(got["cache_creation_input_tokens"], 200);
        assert_eq!(got["cache_read_input_tokens"], 500);
        assert_eq!(got["output_tokens"], 20);
        assert!(got["api_duration_ms"].is_u64(), "transcript usage 應含 api_duration_ms");
    }
}

#[test]
fn c1_two_rounds_streaming() {
    two_rounds(true);
}

#[test]
fn c1_two_rounds_json() {
    two_rounds(false);
}

/// 一輪內兩次工具往返：取最後一次回應。
fn tool_round_trips(stream: bool) {
    let bash = |n: u64| call("bash", json!({"command": format!("echo {n}")}), usage(n, 10, 20, 5));
    let env = Env::new(stream, vec![bash(1000), bash(2000), say(usage(3000, 30, 40, 6))]);
    let (mut session, _) = env.start(&[]);
    let status = session.turn("go");
    assert_totals(&status, 3070, 6);
    assert_eq!(status["context_window"]["current_usage"], usage(3000, 30, 40, 6), "{status}");
}

#[test]
fn c1_last_tool_round_trip_streaming() {
    tool_round_trips(true);
}

#[test]
fn c1_last_tool_round_trip_json() {
    tool_round_trips(false);
}

/// AC-076-08：分母是自動壓縮視窗，關閉時是端點通告的上下文。
#[test]
fn c2_percentage_of_the_compact_window() {
    for (window, used) in [("200000", 50), ("0", 25)] {
        let env = Env::new(true, vec![say(usage(60_000, 10_000, 30_000, 20))]);
        let (mut session, _) = env.start(&["--autocompact", window]);
        let context = session.turn("hi")["context_window"].take();
        assert_eq!(context["context_window_size"], 400_000, "{window}：{context}");
        assert_eq!(context["used_percentage"], used, "{window}：{context}");
        assert_eq!(context["remaining_percentage"], 100 - used, "{window}：{context}");
    }
}

#[test]
fn c2_no_usage_before_the_first_reply() {
    let env = Env::new(true, vec![None]);
    let (mut session, first) = env.start(&[]);
    assert_no_usage(&first);
    assert_no_usage(&session.turn("refused"));
}

/// AC-076-09：三輪各 90,000 不累加；單次 200,001（含快取與輸出）才超過。
#[test]
fn c3_exceeds_200k_looks_at_one_reply() {
    let mut script: Vec<_> = (0..3).map(|_| say(usage(90_000, 0, 0, 20))).collect();
    script.push(say(usage(100_000, 50_000, 49_900, 100)));
    script.push(say(usage(100_000, 50_000, 49_900, 101)));
    let env = Env::new(true, script);
    let (mut session, _) = env.start(&[]);
    let seen: Vec<Value> = (0..5).map(|n| session.turn(&format!("m{n}"))["exceeds_200k_tokens"].take()).collect();
    assert_eq!(seen, [false, false, false, false, true]);
}

/// REQ-310 裁決 7：狀態列分母是有效視窗，不是觸發門檻。`auto`（預設）＝整個端點窗口 400,000；
/// `50%` ＝ 有效視窗 200,000。同樣的用量 100,000：`auto` → 25%，`50%` → 50%。
#[test]
fn c2_auto_window_is_the_whole_endpoint_window() {
    for (window, used) in [("auto", 25), ("50%", 50)] {
        let env = Env::new(true, vec![say(usage(60_000, 10_000, 30_000, 20))]);
        let (mut session, _) = env.start(&["--autocompact", window]);
        let context = session.turn("hi")["context_window"].take();
        assert_eq!(context["used_percentage"], used, "{window}：{context}");
    }
}

/// D-243（REQ-076 AC-076-07）回歸：自動壓縮後主請求被拒，狀態列沒有用量；下一次回應後恢復。
#[test]
fn c3_no_usage_between_compaction_and_the_next_reply() {
    // 第二回合：門檻 70,000 達到 → 摘要成功 → 主請求被拒（None）→ 沒有用量。
    // 第三回合：只含新的回應用量 3,000／9。
    let summary = Some(Reply { content: json!({"type": "text", "text": "<summary>S</summary>"}), stop: "end_turn", usage: Some(usage(0, 0, 0, 0)) });
    let env = Env::new(true, vec![say(usage(90_000, 0, 0, 20)), summary, None, say(usage(3000, 0, 0, 9))]);
    let (mut session, _) = env.start(&["--autocompact", "100000"]);
    assert_totals(&session.turn("a prompt long enough to reach the window"), 90_000, 20);
    assert_no_usage(&session.turn("refused"));
    assert_totals(&session.turn("again"), 3000, 9);
}

/// REQ-310 批次 2a：自動壓縮（摘要）後的下一個回合，狀態列以壓縮後的主請求回應計算；
/// 摘要請求的用量（此處為 0）不作為回應用量。
#[test]
fn c3_compaction_summary_does_not_replace_the_last_reply() {
    let summary = Some(Reply { content: json!({"type": "text", "text": "<summary>S</summary>"}), stop: "end_turn", usage: Some(usage(0, 0, 0, 0)) });
    let env = Env::new(true, vec![say(usage(90_000, 0, 0, 20)), summary, say(usage(3000, 0, 0, 9))]);
    let (mut session, _) = env.start(&["--autocompact", "5"]);
    assert_totals(&session.turn("a prompt long enough to reach the window"), 90_000, 20);
    assert_totals(&session.turn("again"), 3000, 9);
}

/// 沒有壓縮時，請求失敗不影響上一次回應的用量。
#[test]
fn c3_failed_request_keeps_the_last_reply() {
    let env = Env::new(true, vec![say(usage(90_000, 0, 0, 20)), None]);
    let (mut session, _) = env.start(&[]);
    session.turn("hi");
    assert_totals(&session.turn("refused"), 90_000, 20);
}

/// 子代理的用量（150,000）不計入。主對話的下一個請求失敗，所以子代理的回應是時間上最近的一次。
#[test]
fn c3_subagent_replies_are_ignored() {
    let input = json!({"description": "d243", "prompt": SUBAGENT_PROMPT, "subagent_type": "general-purpose"});
    let env = Env::new(false, vec![call("Agent", input, usage(1000, 0, 0, 5)), None]);
    let (mut session, _) = env.start(&[]);
    assert_totals(&session.turn("delegate"), 1000, 5);
    let transcript = std::fs::read_to_string(env.transcript_any()).unwrap();
    assert!(transcript.contains("sub done"), "子代理沒有執行：{transcript}");
}

impl Env {
    /// 唯一的會話紀錄。
    fn transcript_any(&self) -> PathBuf {
        let files = std::fs::read_dir(self.path("sessions")).unwrap().flatten().map(|e| e.path());
        files.filter(|p| p.to_string_lossy().ends_with(".messages.jsonl")).last().unwrap()
    }
}

/// C4：沒有快取欄位的舊紀錄以 `--resume` 開啟，用量取最後一次回應。
#[test]
fn c4_resume_transcript_without_cache_fields() {
    let env = Env::new(true, vec![say(usage(1000, 0, 0, 20)), say(usage(2500, 0, 0, 30))]);
    let (mut session, _) = env.start(&["--session-id", ID, "--name", "kept"]);
    session.turn("one");
    session.turn("two");
    drop(session);
    let mut old = String::new();
    for line in std::fs::read_to_string(env.transcript()).unwrap().lines() {
        let mut entry: Value = serde_json::from_str(line).unwrap();
        if let Some(usage) = entry.get_mut("usage").and_then(Value::as_object_mut) {
            usage.retain(|key, _| !key.starts_with("cache_"));
        }
        old.push_str(&format!("{entry}\n"));
    }
    assert!(!old.contains("cache_") && old.contains("2500"), "{old}");
    std::fs::write(env.transcript(), old).unwrap();
    let (_session, status) = env.start(&["--resume", ID]);
    assert_eq!(status["session_name"], "kept", "接回的會話沿用原名稱（SA-377）：{status}");
    assert_totals(&status, 2500, 30);
    assert_eq!(status["context_window"]["current_usage"], usage(2500, 0, 0, 30), "{status}");
}

/// C4：端點不回報用量時使用估算。
#[test]
fn c4_estimates_when_the_endpoint_reports_nothing() {
    for stream in [true, false] {
        let env = Env::new(stream, vec![say(None)]);
        let (mut session, _) = env.start(&[]);
        let context = session.turn(&"word ".repeat(80))["context_window"].take();
        let total = |key: &str| context[key].as_u64().unwrap();
        assert!((100..200).contains(&total("total_input_tokens")), "{context}");
        assert!((1..20).contains(&total("total_output_tokens")), "{context}");
        assert_eq!(context["current_usage"]["input_tokens"], context["total_input_tokens"], "{context}");
    }
}

/// C5（對照）：`cost` 是整個會話的累計，含快取（D-238）。
#[test]
fn c5_cost_stays_cumulative() {
    let env = Env::new(true, vec![say(usage(1000, 200, 500, 20)), say(usage(1000, 200, 500, 20))]);
    let (mut session, _) = env.start(&[]);
    // 每輪：輸入 1000（以端點回報為準，不重疊使用者訊息估算；FR-081-11），快取寫入 200、讀取 500，輸出 20；
    // 單價 3/3.75/0.30/15（USD／百萬 token）。1.1 是 `pricing` 既有的 `DATA_RESIDENCY_FACTOR`。
    for (prompt, rounds) in [("one", 1.0), ("two", 2.0)] {
        let cost = session.turn(prompt)["cost"]["total_cost_usd"].as_f64().unwrap();
        let expected = rounds * (1000.0 * 3.0 + 200.0 * 3.75 + 500.0 * 0.30 + 20.0 * 15.0) * 1.1 / 1e6;
        assert!((cost - expected).abs() < 1e-9, "{cost} != {expected}");
    }
}

/// D-238：1 小時的快取寫入依端點的細分另計；接回會話後，由紀錄算出的花費相同。
#[test]
fn c6_one_hour_cache_writes_have_their_own_price() {
    for stream in [true, false] {
        let mut reported = usage(1000, 200, 500, 20);
        reported["cache_creation"] = json!({"ephemeral_5m_input_tokens": 50, "ephemeral_1h_input_tokens": 150});
        let env = Env::new(stream, vec![say(reported)]);
        let expected = (1000.0 * 3.0 + 50.0 * 3.75 + 150.0 * 6.0 + 500.0 * 0.30 + 20.0 * 15.0) * 1.1 / 1e6;
        let assert_cost = |status: &Value| {
            let cost = status["cost"]["total_cost_usd"].as_f64().unwrap();
            assert!((cost - expected).abs() < 1e-9, "stream={stream}：{cost} != {expected}");
        };
        let (mut session, _) = env.start(&["--session-id", ID]);
        assert_cost(&session.turn("one"));
        drop(session);
        let (_session, status) = env.start(&["--resume", ID]);
        assert_cost(&status);
    }
}

/// `ommd usage` 等子命令對本會話的輸出。
fn usage_report(env: &Env, args: &[&str]) -> String {
    let out = env.command().args(args).env("OMMD_SESSION_ID", ID).stdin(std::process::Stdio::null()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// `/usage` 的總輸入與總輸出，以及是否標示估算。
fn reported_totals(text: &str) -> (u64, u64, bool) {
    let line = |label: &str| text.lines().find_map(|l| l.trim().strip_prefix(label)).unwrap_or_else(|| panic!("沒有 {label}：{text}"));
    let number = |s: &str| s.trim_end_matches("（部分為本地估算）").parse().unwrap();
    let (input, output) = (line("總輸入 tokens："), line("總輸出 tokens："));
    (number(input), number(output), input.contains("估算"))
}

/// 狀態列的花費與 `/usage` 的 token 數以同一套費率換算後相同（AC-081-17）。
fn assert_same_cost(status: &Value, (input, output, _): (u64, u64, bool)) {
    let cost = status["cost"]["total_cost_usd"].as_f64().unwrap();
    let expected = (input as f64 * 3.0 + output as f64 * 15.0) * 1.1 / 1e6;
    assert!((cost - expected).abs() < 1e-9, "{cost} != {expected}");
}

/// AC-081-13、17：含一次工具呼叫（結果 9,000 字元），只計端點回報的數字。
#[test]
fn d279_tool_results_are_not_added_to_reported_usage() {
    for stream in [true, false] {
        let bash = call("bash", json!({"command": "printf '%09000d' 0"}), usage(1500, 0, 0, 300));
        let env = Env::new(stream, vec![bash, say(usage(1500, 0, 0, 300))]);
        let (mut session, _) = env.start(&["--session-id", ID]);
        let status = session.turn("go");
        let transcript = std::fs::read_to_string(env.transcript()).unwrap();
        assert!(transcript.contains(&"0".repeat(9000)), "工具沒有執行：{transcript}");
        let text = usage_report(&env, &["usage"]);
        assert_eq!(reported_totals(&text), (3000, 600, false), "stream={stream}：{text}");
        assert!(text.contains("$0.0198"), "{text}");
        assert_same_cost(&status, (3000, 600, false));
    }
}

/// AC-081-14、17：先有回報、後沒有回報。前段採端點數字，後段估算並標示（D-324）。
#[test]
fn d324_requests_without_reported_usage_are_estimated() {
    for stream in [true, false] {
        let env = Env::new(stream, vec![say(usage(1500, 0, 0, 300)), say(None)]);
        let (mut session, _) = env.start(&["--session-id", ID]);
        assert_same_cost(&session.turn("one"), (1500, 300, false));
        assert_eq!(reported_totals(&usage_report(&env, &["usage"])), (1500, 300, false));
        let status = session.turn(&"word ".repeat(80));
        let text = usage_report(&env, &["usage"]);
        let totals = reported_totals(&text);
        // 訊息約 100 tokens；回覆 `stub reply` 是 3。
        assert!((1600..1700).contains(&totals.0), "stream={stream}：{text}");
        assert_eq!((totals.1, totals.2), (303, true), "stream={stream}：{text}");
        assert_same_cost(&status, totals);
    }
}

/// AC-081-16：breakdown 以端點回報的總量為分母，share 不超過 100%；各子命令的結果相同。
#[test]
fn d279_breakdown_share_uses_reported_totals() {
    let env = Env::new(true, Vec::new());
    std::fs::create_dir_all(env.path("sessions")).unwrap();
    for (chars, row) in [(9000, "MCP server demo: 2251 tokens (63% share)"), (40_000, "MCP server demo: 10001 tokens (100% share)")] {
        let lines = [
            json!({"type": "user", "text": "go"}),
            json!({"type": "assistant", "text": "", "usage": usage(1500, 0, 0, 300),
                "tool_calls": [{"id": "c1", "name": "mcp__demo__query", "arguments": {}}]}),
            json!({"type": "tool_result", "tool_call_id": "c1", "content": "r".repeat(chars)}),
            json!({"type": "assistant", "text": "done", "usage": usage(1500, 0, 0, 300)}),
        ];
        std::fs::write(env.transcript(), lines.map(|l| format!("{l}\n")).concat()).unwrap();
        let text = usage_report(&env, &["usage", "--window", "d"]);
        assert_eq!(reported_totals(&text), (3000, 600, false), "{text}");
        assert!(text.contains(row), "{text}");
        for alias in ["cost", "stats"] {
            assert_eq!(usage_report(&env, &[alias, "--window", "d"]), text, "{alias}");
        }
    }
}
