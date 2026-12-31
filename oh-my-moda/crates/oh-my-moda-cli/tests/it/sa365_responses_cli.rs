//! SA-365 第 3 個 commit：Responses 協定 CLI 整合測試（AC-323-34、35，MAX_THINKING_TOKENS）。
//!
//! 回應資料沿用 `oh-my-moda-model/tests/fixtures/sa365/tools.jsonl`，以 `include_str!` 讀取，
//! 不自編事件格式。`d330_support` 的 `Stub` 不能回 Responses SSE 格式，故在本檔內另寫
//! 小型 SSE stub，不改 `d330_support` 既有行為。

#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::d330_support::{pong, Env, Out};
use serde_json::{json, Value};

const TOOLS_FIXTURE: &str =
    include_str!("../../oh-my-moda-model/tests/fixtures/sa365/tools.jsonl");

/// SSE 回覆類型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    /// 推理與文字，沒有工具呼叫（保留 output_index 0、1，去掉 2）。
    Text,
    /// 只有文字（去掉 output_index 0 與 2）。
    Plain,
}

/// SSE stub：依 `turn` 每個 POST 都回同一種 SSE，並記錄每個 POST 的請求本文。
/// GET /models 回 `{"data":[{"id":"m1"},{"id":"m2"}]}`。
struct SseStub {
    port: u16,
    turn: Turn,
    log: Arc<Mutex<Vec<(String, Value)>>>,
}

impl SseStub {
    fn start(turn: Turn) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let turn = turn;
        let log = Arc::new(Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let turn = turn;
                let log = Arc::clone(&log2);
                thread::spawn(move || {
                    let Some((first_line, body)) = read_request(&mut stream) else { return };
                    let is_get = first_line.starts_with("GET ");
                    let is_compact = body.to_string().contains("<summary>");
                    let _ = log.lock().unwrap().push((first_line, body));
                    if is_get {
                        let payload = json!({"data": [{"id": "m1"}, {"id": "m2"}]}).to_string();
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{}",
                            payload.len(),
                            payload
                        );
                    } else {
                        let sse = build_sse(turn, is_compact);
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{}",
                            sse.len(),
                            sse
                        );
                    }
                });
            }
        });
        Self { port, turn, log }
    }

    /// 依收到順序的 POST 請求本文（不含 GET /models）。
    fn posts(&self) -> Vec<Value> {
        self.log
            .lock()
            .unwrap()
            .iter()
            .filter(|(line, _)| line.starts_with("POST "))
            .map(|(_, body)| body.clone())
            .collect()
    }
}

/// 讀取一個 HTTP 請求，回傳（請求行首個 token，解析後的 JSON 本文；無本文時為 null）。
/// 標頭分兩次到達時繼續讀取，不放棄。
fn read_request(stream: &mut TcpStream) -> Option<(String, Value)> {
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]);
        let first_line = head.lines().next().unwrap_or("").to_string();
        let len = head
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok())
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            let body = serde_json::from_slice(&buf[pos + 4..pos + 4 + len]).unwrap_or_default();
            return Some((first_line, body));
        }
    }
}

/// acme 設為 `api: responses`，且推理能力開啟。
fn acme_responses(sse: &SseStub) -> Value {
    json!({
        "api": "responses",
        "baseURL": format!("http://127.0.0.1:{}/v1", sse.port),
        "capabilities": {"reasoning": {"supported": true}},
    })
}

/// 從 fixtures 編碼為 SSE，依 `turn` 篩選事件。
/// `compact` 為真時（請求本文含 `<summary>`），把第一段 `response.output_text.delta`
/// 換成 `<summary>S365</summary>`，其餘清空；`output_item.done` 的 message content text 同樣換。
fn build_sse(turn: Turn, compact: bool) -> String {
    let mut out = String::new();
    let mut replaced = false;
    for line in TOOLS_FIXTURE.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut event: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let skipped = match (turn, event["output_index"].as_i64()) {
            (_, Some(2)) | (Turn::Plain, Some(0)) => true,
            _ => false,
        };
        if skipped {
            continue;
        }
        if compact {
            if event["type"] == "response.output_text.delta" {
                event["delta"] = json!(if replaced { "" } else { "<summary>S365</summary>" });
                replaced = true;
            } else if event["type"] == "response.output_item.done"
                && event["item"]["type"] == "message"
            {
                event["item"]["content"][0]["text"] = json!("<summary>S365</summary>");
            }
        }
        let t = event["type"].as_str().unwrap_or("");
        out.push_str(&format!("event: {t}\ndata: {event}\n\n"));
    }
    out
}

/// 第一回合：`--model acme/m1 -p "hi"`（acme Responses），回傳 (env, out)。
fn first_round(sse: &SseStub) -> (Env, Out) {
    let env = Env::with_acme(pong, acme_responses(sse));
    let out = env.run(
        &["--model", "acme/m1", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "第一回合失敗：{}", out.all);
    assert_eq!(sse.posts().len(), 1, "acme 應收到 1 個請求：{}", out.all);
    (env, out)
}

/// 接續同一會話再問一次（每個後續回合都要 `-p`、`--continue` 與提示文字）。
#[track_caller]
fn next_round(env: &Env, model: &str, prompt: &str) -> Out {
    let out = env.run(
        &["-p", "--continue", "--model", model, prompt],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{model}：{}", out.all);
    out
}

/// stream-json 輸出中每行的 (type, subtype)。
fn stream_json_pairs(all: &str) -> Vec<(String, String)> {
    all.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|v| {
            let t = v["type"].as_str().unwrap_or("").to_string();
            let s = v["subtype"].as_str().unwrap_or("").to_string();
            (t, s)
        })
        .collect()
}

/// 從請求本文取出 `input` 陣列中各項目的型別（先 `role`，沒有才取 `type`）。
fn input_kinds(body: &Value) -> Vec<String> {
    body["input"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|v| {
            v["role"]
                .as_str()
                .or(v["type"].as_str())
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

// AC-323-34：--resume 恢復並使用原模型時，請求仍含舊推理（ENC-SENTINEL-1）；
// 對照：換模型／換供應商／壓縮後不含。
#[test]
fn sa365_resume_sends_the_reasoning_back() {
    let sse = SseStub::start(Turn::Text);
    let (env, _out) = first_round(&sse);
    // 第二回合：--continue --model acme/m1（原模型，續接同一會話）。
    next_round(&env, "acme/m1", "again");
    let posts = sse.posts();
    assert!(posts.len() >= 2, "應有至少 2 個請求");
    let second = posts[1].to_string();
    assert!(
        second.contains("ENC-SENTINEL-1"),
        "第二個請求應含舊推理：{second}"
    );
    let kinds = input_kinds(&posts[1]);
    assert_eq!(
        kinds,
        vec!["user", "reasoning", "assistant", "user"],
        "input 順序應為 user、reasoning、message、user：{kinds:?}"
    );
}

// AC-323-34：換到另一個模型後，請求不含舊推理；換回原模型又含。
#[test]
fn sa365_another_model_gets_no_reasoning() {
    let sse = SseStub::start(Turn::Text);
    let (env, _out) = first_round(&sse);
    // 第二回合：換到 acme/m2（同一會話，新模型，不含舊推理）。
    next_round(&env, "acme/m2", "next");
    let posts = sse.posts();
    let second = posts[1].to_string();
    assert!(!second.contains("ENC-SENTINEL-1"), "換模型不應含舊推理：{second}");
    assert!(second.contains("我先查天氣"), "文字應仍在：{second}");
    // 第三回合：換回 acme/m1（續接，舊推理回來）。
    next_round(&env, "acme/m1", "back");
    let third = sse.posts()[2].to_string();
    assert!(third.contains("ENC-SENTINEL-1"), "換回原模型應又含推理：{third}");
}

// AC-323-35：切到 moda 之後，moda 收到的請求不含 provider_items 與 encrypted_content。
#[test]
fn sa365_moda_gets_no_provider_items() {
    let sse = SseStub::start(Turn::Text);
    let (env, _out) = first_round(&sse);
    // 第二回合：切到 moda/stub。
    next_round(&env, "moda/stub", "bye");
    let moda_posts: Vec<String> = env.moda.posts().iter().map(|b| b.to_string()).collect();
    let joined = moda_posts.join("\n");
    assert_eq!(moda_posts.len(), 1, "moda 應恰收到 1 個請求：{joined}");
    assert!(joined.contains("我先查天氣"), "moda 請求應含文字：{joined}");
    assert!(!joined.contains("ENC-SENTINEL-1"), "moda 請求不應含 ENC-SENTINEL-1：{joined}");
    assert!(!joined.contains("provider_items"), "moda 請求不應含 provider_items：{joined}");
    // 對照：再回 acme/m1，舊推理回來。
    next_round(&env, "acme/m1", "again");
    let posts = sse.posts();
    let last = posts.last().unwrap().to_string();
    assert!(last.contains("ENC-SENTINEL-1"), "回 acme/m1 應又含推理：{last}");
}

// AC-323-34：壓縮之後，舊推理不會被帶回。
#[test]
fn sa365_compaction_drops_the_reasoning() {
    let sse = SseStub::start(Turn::Text);
    let (env, _out) = first_round(&sse);
    // 壓縮前先問一次，確認舊推理會被帶回。
    next_round(&env, "acme/m1", "again");
    let posts = sse.posts();
    let before = posts.last().unwrap().to_string();
    assert!(before.contains("ENC-SENTINEL-1"), "壓縮前應含推理：{before}");
    // 壓縮回合（請求本文含 <summary>）。
    next_round(&env, "acme/m1", "/compact");
    // 再問一次。
    next_round(&env, "acme/m1", "after");
    let last = posts.last().unwrap().to_string();
    assert!(last.contains("S365"), "最後一個請求應含 S365：{last}");
    assert!(!last.contains("ENC-SENTINEL-1"), "最後一個請求不應含舊推理：{last}");
}

// AC-323-35：stream-json 的事件類型與順序，和同一段對話用 Chat Completions 時相同。
#[test]
fn sa365_stream_json_matches_chat_completions() {
    // Responses 環境（只有文字，Turn::Plain）。
    let sse = SseStub::start(Turn::Plain);
    let env = Env::with_acme(pong, acme_responses(&sse));
    let out = env.run(
        &[
            "--model", "acme/m1", "-p", "hi",
            "--output-format", "stream-json", "--verbose",
        ],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    let responses_lines = stream_json_pairs(&out.all);
    assert!(!responses_lines.is_empty(), "Responses stream-json 不應為空：{}", out.all);
    assert!(
        responses_lines.contains(&("assistant".to_string(), String::new())),
        "Responses 應含 assistant 訊息：{responses_lines:?}"
    );

    // Chat Completions 環境（相同文字）。
    let cenv = Env::new(pong, json!({}));
    let out2 = cenv.run(
        &[
            "--model", "acme/m1", "-p", "hi",
            "--output-format", "stream-json", "--verbose",
        ],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out2.code, Some(0), "{}", out2.all);
    let cc_lines = stream_json_pairs(&out2.all);
    assert!(!cc_lines.is_empty(), "Chat Completions stream-json 不應為空：{}", out2.all);
    assert!(
        cc_lines.contains(&("assistant".to_string(), String::new())),
        "Chat Completions 應含 assistant 訊息：{cc_lines:?}"
    );

    assert_eq!(
        responses_lines, cc_lines,
        "兩邊的 (type, subtype) 清單應相同\nResponses: {responses_lines:?}\nChat Completions: {cc_lines:?}"
    );
}

// AC-323-35：輸出不洩漏 provider_items 與 encrypted_content；會話檔保存 ENC-SENTINEL-1。
#[test]
fn sa365_output_hides_provider_items() {
    let sse = SseStub::start(Turn::Text);
    let env = Env::with_acme(pong, acme_responses(&sse));
    let out = env.run(
        &[
            "--model", "acme/m1", "-p", "hi",
            "--output-format", "stream-json", "--verbose", "--include-partial-messages",
        ],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(out.all.contains("First part"), "輸出應含推理：{}", out.all);
    assert!(!out.all.contains("ENC-SENTINEL-1"), "輸出不應含 ENC-SENTINEL-1：{}", out.all);
    assert!(!out.all.contains("provider_items"), "輸出不應含 provider_items：{}", out.all);
    let transcript = std::fs::read_to_string(env.sb.transcript()).unwrap();
    assert!(
        transcript.contains("ENC-SENTINEL-1"),
        "會話檔應保存 ENC-SENTINEL-1"
    );
}

// AC-323-34：MAX_THINKING_TOKENS 設 2048 時 reasoning.summary = "auto"；設 0 時為 null。
#[test]
fn sa365_summary_follows_max_thinking_tokens() {
    // 2048 → summary = "auto"。
    let sse = SseStub::start(Turn::Text);
    let env = Env::with_acme(pong, acme_responses(&sse));
    let out = env.run(
        &["--model", "acme/m1", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    let body = &sse.posts()[0];
    assert_eq!(
        body["reasoning"]["summary"],
        json!("auto"),
        "MAX_THINKING_TOKENS=2048 時 summary 應為 auto：{body}"
    );

    // 0 → summary = null（不送 reasoning）。
    let sse2 = SseStub::start(Turn::Text);
    let env2 = Env::with_acme(pong, acme_responses(&sse2));
    let out2 = env2.run(
        &["--model", "acme/m1", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("0"))],
        "",
    );
    assert_eq!(out2.code, Some(0), "{}", out2.all);
    let body2 = &sse2.posts()[0];
    assert!(
        body2["reasoning"]["summary"].is_null(),
        "MAX_THINKING_TOKENS=0 時 summary 應為 null：{body2}"
    );
}
