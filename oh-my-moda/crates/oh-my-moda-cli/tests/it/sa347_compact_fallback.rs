//! SA-347（批次 5c）：摘要請求的備援模型略過窗口較小的條目（REQ-310 FR-310-14、REQ-174 FR-174-12）。
//!
//! 假伺服器依請求的 `model` 決定回覆，不依順序。HOME 是暫存目錄，金鑰是假的。
use crate::d217_support::Sandbox;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Output, Stdio};
use std::sync::{Arc, Mutex};

const SESSION: &str = "8a347b34-7b34-4b34-8b34-000000000347";
const SUMMARY_MARK: &str = "CRITICAL: Respond with TEXT ONLY";

/// 主模型第一次回答的輸入量：超過自動壓縮門檻，下一次執行會先壓縮。
const FULL: u64 = 168_000;

struct State {
    main_down: bool,
    /// `GET /models` 是否列出模型與窗口；否則回 404。
    listed: bool,
    first_input: u64,
    posts: Vec<Value>,
}

/// 一個會話：第一次執行由 `main-m` 回答，第二次執行時 `main-m` 回 503。
struct Case {
    sb: Sandbox,
    port: u16,
    state: Arc<Mutex<State>>,
}

/// 第二次執行的結果。
struct Second {
    out: Output,
    posts: Vec<Value>,
    /// 第二次執行增加的花費。
    cost: f64,
}

impl Case {
    fn new(fallbacks: &[&str], first_input: u64, listed: bool) -> Self {
        let sb = Sandbox::new();
        if !fallbacks.is_empty() {
            sb.settings(json!({"fallbackModel": fallbacks}));
        }
        let state = Arc::new(Mutex::new(State { main_down: false, listed, first_input, posts: Vec::new() }));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let shared = Arc::clone(&state);
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let (status, body) = reply(read_post(&mut stream), &mut shared.lock().unwrap());
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.to_string().len()
                );
            }
        });
        Self { sb, port, state }
    }

    fn ommd(&self, prompt: &str) -> Output {
        self.sb
            .command(self.port, &["-p", prompt, "--session-id", SESSION, "--output-format", "json"])
            .env("OMMD_MODEL", "main-m")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn second_run(&self) -> Second {
        let first = self.ommd("first-turn-question");
        assert!(first.status.success(), "第一次執行：{}", String::from_utf8_lossy(&first.stderr));
        {
            let mut state = self.state.lock().unwrap();
            state.main_down = true;
            state.posts.clear();
        }
        let out = self.ommd("second-turn-question");
        let posts = self.state.lock().unwrap().posts.clone();
        let cost = result(&out)["total_cost_usd"].as_f64().unwrap_or(0.0) - result(&first)["total_cost_usd"].as_f64().unwrap();
        Second { out, posts, cost }
    }
}

impl Second {
    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.out.stderr).into_owned()
    }

    /// `model` 收到的（摘要請求、一般請求）次數。
    fn count(&self, model: &str) -> (usize, usize) {
        let own = self.posts.iter().filter(|p| p["model"] == model);
        let (summary, plain): (Vec<_>, Vec<_>) = own.partition(|p| is_summary(p));
        (summary.len(), plain.len())
    }

    #[track_caller]
    fn assert_success(&self) {
        assert!(self.out.status.success(), "第二次執行：{}", self.stderr());
    }
}

fn result(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or(Value::Null)
}

fn is_summary(post: &Value) -> bool {
    post.to_string().contains(SUMMARY_MARK)
}

/// POST 的內容；GET 為 `None`。
fn read_post(stream: &mut TcpStream) -> Option<Value> {
    let mut data = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        data.extend_from_slice(&buf[..n]);
        if n == 0 || data.starts_with(b"GET ") {
            return None;
        }
        let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&data[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
        if data.len() >= end + 4 + len {
            return serde_json::from_slice(&data[end + 4..end + 4 + len]).ok();
        }
    }
}

fn answer(text: &str, input: u64, output: u64) -> (&'static str, Value) {
    let body = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "stop_reason": "end_turn",
        "content": [{"type": "text", "text": text}], "usage": {"input_tokens": input, "output_tokens": output}});
    ("200 OK", body)
}

fn reply(post: Option<Value>, state: &mut State) -> (&'static str, Value) {
    let Some(post) = post else {
        let model = |id: &str, window: u64| json!({"id": id, "context_window": window});
        return match state.listed {
            true => ("200 OK", json!({"data": [model("main-m", 200_000), model("small-m", 100_000), model("same-m", 200_000)]})),
            false => ("404 Not Found", json!({})),
        };
    };
    state.posts.push(post.clone());
    match post["model"].as_str().unwrap_or_default() {
        "main-m" if state.main_down => {
            ("503 Service Unavailable", json!({"type": "error", "error": {"type": "api_error", "message": "main down"}}))
        }
        "main-m" => answer("A1", state.first_input, 1),
        model if is_summary(&post) => answer(&format!("<summary>S-{model}</summary>"), 500, 3),
        _ => answer("A2", 7, 1),
    }
}

#[test]
fn summary_skips_smaller_fallback_and_uses_the_same_size() {
    let run = Case::new(&["small-m", "same-m"], FULL, true).second_run();
    run.assert_success();
    assert!(run.count("main-m").0 >= 1, "先試主要模型：{}", run.stderr());
    // 對照：一般請求不看窗口，由清單中的第一個 small-m 回答。
    assert_eq!((run.count("small-m"), run.count("same-m")), ((0, 1), (1, 0)));
    let main = run.posts.iter().find(|p| p["model"] == "small-m").unwrap().to_string();
    assert!(main.contains("S-same-m"), "主請求要帶摘要：{main}");
    let usage = &result(&run.out)["usage"];
    assert_eq!((usage["input_tokens"].as_u64(), usage["output_tokens"].as_u64()), (Some(507), Some(4)), "{usage}");
}

#[test]
fn summary_usage_of_the_fallback_is_part_of_the_cost() {
    let with_summary = Case::new(&["same-m"], FULL, true).second_run();
    let without = Case::new(&["same-m"], 1_000, true).second_run();
    with_summary.assert_success();
    without.assert_success();
    assert_eq!((with_summary.count("same-m"), without.count("same-m")), ((1, 1), (0, 1)));
    let input = |run: &Second| result(&run.out)["usage"]["input_tokens"].as_u64();
    assert_eq!((input(&with_summary), input(&without)), (Some(507), Some(7)));
    assert!(with_summary.cost > without.cost, "{} 應大於 {}", with_summary.cost, without.cost);
}

#[test]
fn only_smaller_fallbacks_behave_like_no_fallback() {
    let small = Case::new(&["small-m"], FULL, true).second_run();
    let none = Case::new(&[], FULL, true).second_run();
    assert!(none.count("main-m").0 >= 1, "對照組要送過摘要請求：{}", none.stderr());
    assert_eq!((small.count("small-m").0, small.count("main-m").0), (0, none.count("main-m").0));
    for run in [&small, &none] {
        assert!(!run.stderr().contains("all fallback models exhausted"), "{}", run.stderr());
    }
}

#[test]
fn unreported_windows_count_as_assumed() {
    // 主要模型 200,000，備援沒有回報（以 128,000 計算）→ 略過。
    let smaller = Case::new(&["unlisted-m"], FULL, true).second_run();
    assert!(smaller.count("main-m").0 >= 1, "要送過摘要請求：{}", smaller.stderr());
    assert_eq!(smaller.count("unlisted-m").0, 0);
    // 對照：兩者都沒有回報 → 視為相同，保留。
    let same = Case::new(&["unlisted-m"], FULL, false).second_run();
    assert_eq!(same.count("unlisted-m").0, 1, "{}", same.stderr());
}
