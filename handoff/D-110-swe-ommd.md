# D-110 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-110（defect，Medium）：`--output-format stream-json` 在模型請求重試前送出 `system/api_retry` 事件（REQ-168 FR-168-29）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-110-swe-ommd`（分支 `D-110-swe-ommd`，已建好）。

## 需求
- 主對話的請求決定重試後、開始等待前，向 stdout 送一行事件並 flush。欄位：`type`、`subtype`、`attempt`、`max_retries`、`retry_delay_ms`、`error_status`（沒有 HTTP 回應時為 null，不得省略）、`error`、`uuid`、`session_id`。
- 只有「還沒收到回應標頭就讀取逾時」才多一個 `no_response`：`waited_ms`、`retry_wait_ms`。其他情況不得有這個鍵。
- subagent 與輔助呼叫不送；text 與 json 輸出不變；stderr 的重試提示照舊。
- 事件不得含 prompt、金鑰、網址、端點回應本文。
- **這次不做：** `usage_limit`（SA-168）。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit，新檔用 Write；路徑一律用絕對路徑。
- Edit 的 `old_string` 只放要改的行，不要刪掉相鄰的 `use` 或註解。程式碼照下文逐字抄，引號前不要加反斜線。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列檔案。

`W` 代表 `/home/ubuntu/Workspace/oh-my-moda-wt/D-110-swe-ommd`，`C` 代表 `W/oh-my-moda/crates`，執行時請換成完整路徑。

## 步驟 1：model crate，記下「未收到標頭就逾時」（5 個檔）
1. `C/oh-my-moda-model/src/error.rs`，`pub struct TransportError` 內 `    pub message: String,` 的下一行加：
```rust
    /// 未收到回應標頭就讀取逾時時，讀取逾時的設定值；其他情況為 `None`（D-110）。
    pub header_timeout: Option<std::time::Duration>,
```
2. `C/oh-my-moda-model/src/anthropic/sse_error.rs`，`        message: "stream ended before message_stop".to_string(),` 的下一行加：
```rust
        header_timeout: None,
```
3. `C/oh-my-moda-model/src/client_timeouts.rs`：
   - `        anyhow::Error::new(TransportError { kind: TransportKind::of(e), message })` 換成：
```rust
        anyhow::Error::new(TransportError { kind: TransportKind::of(e), message, header_timeout: None })
```
   - `    /// 讀完非串流回應本體並解析 JSON。` 開頭那一行的上方加（含最後的空行）：
```rust
    /// 送出請求到收到回應標頭之間的失敗：同 [`Self::describe`]，讀取逾時另記下設定值（D-110）。
    pub(crate) fn describe_request(&self, host: &str, e: &reqwest::Error) -> anyhow::Error {
        match self.describe("request to", host, e).downcast::<TransportError>() {
            Ok(mut err) => {
                err.header_timeout = (err.kind == TransportKind::ReadTimeout).then_some(self.read);
                anyhow::Error::new(err)
            }
            Err(other) => other,
        }
    }

```
4. `C/oh-my-moda-model/src/anthropic/response.rs`：`self.timeouts.describe("request to", &host, &e)` 換成 `self.timeouts.describe_request(&host, &e)`。
5. `C/oh-my-moda-model/src/moda.rs`：`timeouts.describe("request to", &host, &e)` 換成 `timeouts.describe_request(&host, &e)`。

## 步驟 2：model crate，重試提示帶分類（3 個檔）
1. `C/oh-my-moda-model/src/retry/notice.rs`：
   - `/// 開始等待重試時送出的提示。` 與下一行 `#[derive(Debug, Clone, PartialEq, Eq)]` 換成：
```rust
/// 失敗的嘗試在逾時前沒有收到回應標頭（D-110）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoResponse {
    /// 該次嘗試等了多久。
    pub waited: Duration,
    /// 重試將等多久（讀取逾時設定值）。
    pub retry_wait: Duration,
}

/// 開始等待重試時送出的提示。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
```
   - `    pub max_attempts: u32,` 的下一行加：
```rust
    /// 錯誤分類，例 `rate_limit`（FR-168-29 對應表）。
    pub error: &'static str,
    /// 失敗嘗試的 HTTP 狀態碼；沒有 HTTP 回應時為 `None`。
    pub error_status: Option<u16>,
    pub no_response: Option<NoResponse>,
```
2. `C/oh-my-moda-model/src/retry/classify.rs`，`/// 提示中顯示的原因；不含端點回應本文。` 的上方加（含最後的空行）：
```rust
/// `system/api_retry` 事件的 `error` 與 `error_status`（FR-168-29 對應表）。
pub(super) fn category(kind: FailureKind, err: &anyhow::Error) -> (&'static str, Option<u16>) {
    let status = match err.downcast_ref::<HttpStatusError>() {
        Some(e) => Some(e.status),
        None => err.downcast_ref::<StreamApiError>().and_then(StreamApiError::http_status),
    };
    let error = match kind {
        FailureKind::RateLimit => "rate_limit",
        FailureKind::Server if status == Some(529) => "overloaded",
        FailureKind::Server => "server_error",
        FailureKind::RequestTimeout | FailureKind::Connection | FailureKind::ReadTimeout => "unknown",
    };
    (error, status)
}

/// 未收到回應標頭就讀取逾時時，讀取逾時的設定值。
pub(super) fn header_timeout(err: &anyhow::Error) -> Option<std::time::Duration> {
    err.downcast_ref::<TransportError>()?.header_timeout
}

```
3. `C/oh-my-moda-model/src/retry.rs`：
   - `pub use notice::{RetryNotice, set_notifier};` 換成 `pub use notice::{NoResponse, RetryNotice, set_notifier};`
   - `use classify::{classify, reason, retry_after_secs};` 換成 `use classify::{category, classify, header_timeout, reason, retry_after_secs};`
   - `use std::sync::Arc;` 的下一行加 `use std::time::Instant;`
   - `            let AttemptError { error, output } = match attempt.send().await {` 的上一行加：
```rust
            let sent_at = Instant::now();
```
   - `            let Some(kind) = classify(&error) else {` 的上一行加：
```rust
            let waited = sent_at.elapsed();
```
   - `            notice::send(&RetryNotice {` 的上一行加：
```rust
            let (category, error_status) = category(kind, &error);
```
   - `                max_attempts: step.max_attempts,` 的下一行加：
```rust
                error: category,
                error_status,
                no_response: header_timeout(&error).map(|retry_wait| NoResponse { waited, retry_wait }),
```

## 步驟 3：既有單元測試（3 個檔）
1. `C/oh-my-moda-model/src/retry/notice/tests.rs`：`attempt: 1, max_attempts: 10 };` 換成 `attempt: 1, max_attempts: 10, ..Default::default() };`
2. `C/oh-my-moda-agent/src/retry_notice/tests.rs`：`        max_attempts: 10,` 的下一行加 `        ..Default::default()`（縮排 8 格）。
3. `C/oh-my-moda-model/src/retry/classify/tests.rs`：
   - `TransportError { kind, message: "x".into() }.into()` 換成 `TransportError { kind, message: "x".into(), header_timeout: None }.into()`
   - 檔尾加：
```rust

/// AC-168-43：`error` 與 `error_status` 對應表。
#[test]
fn categories_match_the_event_table() {
    let http = |status| http(status, RetryHints::default());
    for (err, want) in [
        (http(429), ("rate_limit", Some(429))),
        (http(529), ("overloaded", Some(529))),
        (event("overloaded_error"), ("overloaded", Some(529))),
        (http(502), ("server_error", Some(502))),
        (event("api_error"), ("server_error", Some(500))),
        (http(408), ("unknown", Some(408))),
        (transport(TransportKind::Connection), ("unknown", None)),
        (transport(TransportKind::ReadTimeout), ("unknown", None)),
    ] {
        let kind = classify(&err).expect("可重試");
        assert_eq!(category(kind, &err), want, "{err}");
    }
}
```

## 步驟 4：agent crate，送出事件（2 個新檔、3 個既有檔）
1. 新檔 `C/oh-my-moda-agent/src/retry_event.rs`：
```rust
//! stream-json 的 `system/api_retry` 事件（REQ-168 FR-168-29；D-110）。
//!
//! 只有主對話的模型請求會送：`AgenticLoop` 以 [`main_request`] 標記，subagent 與輔助呼叫沒有標記。

use oh_my_moda_model::retry::RetryNotice;
use serde_json::{Value, json};
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(false);

tokio::task_local! {
    /// 主對話請求的 session id；`None` 表示 subagent。
    static MAIN_SESSION: Option<String>;
}

/// 開始輸出事件；`--output-format stream-json` 印出 `system/init` 後呼叫。
pub fn enable() {
    ENABLED.store(true, Ordering::SeqCst);
}

/// 執行一次模型請求；`session` 為主對話的 session id，subagent 傳 `None`。
pub(crate) async fn main_request<F: Future>(session: Option<String>, request: F) -> F::Output {
    MAIN_SESSION.scope(session, request).await
}

/// 目前請求屬於主對話時回 session id。
fn main_session() -> Option<String> {
    MAIN_SESSION.try_with(Clone::clone).ok().flatten()
}

/// 主對話請求開始等待重試時，向 stdout 送一行事件並立即 flush。
pub(crate) fn emit(notice: &RetryNotice) {
    if !ENABLED.load(Ordering::SeqCst) {
        return;
    }
    let Some(session_id) = main_session() else { return };
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", event(notice, &session_id));
    let _ = out.flush();
}

fn event(notice: &RetryNotice, session_id: &str) -> Value {
    let mut event = json!({
        "type": "system",
        "subtype": "api_retry",
        "attempt": notice.attempt,
        "max_retries": notice.max_attempts,
        "retry_delay_ms": notice.delay.as_millis() as u64,
        "error_status": notice.error_status,
        "error": notice.error,
        "uuid": uuid::Uuid::new_v4().to_string(),
        "session_id": session_id,
    });
    if let Some(no_response) = notice.no_response {
        event["no_response"] = json!({
            "waited_ms": no_response.waited.as_millis() as u64,
            "retry_wait_ms": no_response.retry_wait.as_millis() as u64,
        });
    }
    event
}

#[cfg(test)]
mod tests;
```
2. 新檔 `C/oh-my-moda-agent/src/retry_event/tests.rs`：
```rust
use super::*;
use oh_my_moda_model::retry::NoResponse;
use std::time::Duration;

fn notice() -> RetryNotice {
    RetryNotice {
        reason: "read timeout".into(),
        delay: Duration::from_millis(625),
        attempt: 1,
        max_attempts: 1,
        error: "unknown",
        error_status: None,
        no_response: None,
    }
}

#[test]
fn event_keeps_null_status_and_omits_no_response() {
    let event = event(&notice(), "s1");
    assert_eq!(event["retry_delay_ms"], 625);
    assert_eq!(event["session_id"], "s1");
    let fields = event.as_object().unwrap();
    assert_eq!(fields.get("error_status"), Some(&Value::Null));
    assert!(!fields.contains_key("no_response"));
    assert_eq!(fields.len(), 9);
}

#[test]
fn event_reports_no_response() {
    let no_response = NoResponse { waited: Duration::from_millis(1_002), retry_wait: Duration::from_secs(1) };
    let event = event(&RetryNotice { no_response: Some(no_response), ..notice() }, "s1");
    assert_eq!(event["no_response"], json!({"waited_ms": 1002, "retry_wait_ms": 1000}));
}

/// 沒有標記（輔助呼叫）與標記為 `None`（subagent）都不送；subagent 不沿用外層的標記。
#[tokio::test]
async fn only_main_requests_have_a_session() {
    assert_eq!(main_session(), None);
    let main = main_request(Some("s1".into()), async { main_session() }).await;
    assert_eq!(main.as_deref(), Some("s1"));
    let nested = main_request(Some("s1".into()), main_request(None, async { main_session() })).await;
    assert_eq!(nested, None);
}
```
3. `C/oh-my-moda-agent/src/lib.rs`：`pub mod retry_notice;` 的上一行加 `pub mod retry_event;`
4. `C/oh-my-moda-agent/src/retry_notice.rs`：`fn show(notice: &RetryNotice) {` 的下一行加：
```rust
    crate::retry_event::emit(notice);
```
   同檔檔頭 `一律不寫 stdout，不影響 json／stream-json。` 換成 `本檔不寫 stdout；stream-json 的事件見 `retry_event`。`
5. `C/oh-my-moda-agent/src/loop_.rs` 的 `generate_once`：從 `        if self.event_sink.is_some() {`（其下一行是 `let include_partial`）到 `                .await`（其下一行是 `        } else {`）共 10 行，換成下列 10 行（總行數不可增加）。`        } else {` 與之後不動：
```rust
        if let Some(sink) = self.event_sink.as_mut() {
            let include_partial = self.include_partial_messages;
            let session = self.event_model.is_some().then(|| self.session_id.clone()); // D-110：只有主對話會設 event_model
            let on_raw = &mut |raw: Value| {
                if include_partial {
                    sink(json!({"type": "stream_event", "event": raw}));
                }
            };
            let request = model.generate_with_events(formatted_prompt, Some(tool_definitions.to_vec()), on_raw);
            crate::retry_event::main_request(session, request).await
```

## 步驟 5：cli crate（3 個既有檔、1 個新檔）
1. `C/oh-my-moda-cli/src/commands/default.rs`：`            println!("{}", init);` 換成（同一行，不可增加行數）：
```rust
            println!("{}", init); oh_my_moda_agent::retry_event::enable(); // D-110
```
2. `C/oh-my-moda-cli/tests/sa012_output_format.rs`：
   - `    let system_count = lines.iter().filter(|l| l["type"] == "system").count();` 換成 `    let init_count = lines.iter().filter(|l| l["type"] == "system" && l["subtype"] == "init").count();`
   - `    assert_eq!(system_count, 1, "exactly one system event expected");` 換成 `    assert_eq!(init_count, 1, "exactly one init event expected");`
3. `C/oh-my-moda-cli/tests/d106_retry_cli.rs`：
   - `["system/init", "assistant/", "result/success"]` 換成 `["system/init", "system/api_retry", "assistant/", "result/success"]`
   - `/// AC-168-28（`-p`）：提示在 stderr；三種輸出格式的 stdout 都不受影響。` 換成 `/// AC-168-28、46（`-p`）：提示在 stderr；text、json 的 stdout 不受影響，stream-json 多一個 `api_retry`（D-110）。`
4. 新檔 `C/oh-my-moda-cli/tests/d110_api_retry_event.rs`：
```rust
//! D-110（REQ-168 FR-168-29）：stream-json 的 `system/api_retry` 事件（anthropic 路徑）。
//!
//! 假端點依序回覆腳本，用完後一律成功；HOME 為 tempdir，只用假 token。

use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

#[derive(Clone, Copy)]
enum Act {
    Status(u16),
    /// 串流中的 `error` 事件。
    StreamError(&'static str),
    /// 讀完請求後直接斷線。
    Close,
    /// 不回應，保持連線。
    Hang,
    /// 只送標頭，之後不再送資料。
    HeadersOnly,
}

fn start(script: &'static [Act]) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut next, mut held) = (0, Vec::new());
        for mut stream in listener.incoming().flatten() {
            let Some(is_post) = read_request(&mut stream) else { continue };
            if !is_post {
                respond(&mut stream, 404, "application/json", "{}");
                continue;
            }
            let act = script.get(next).copied();
            next += 1;
            match act {
                None => respond(
                    &mut stream,
                    200,
                    "application/json",
                    r#"{"content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#,
                ),
                Some(Act::Status(status)) => {
                    respond(&mut stream, status, "application/json", r#"{"error":{"type":"x","message":"SECRET-BODY"}}"#)
                }
                Some(Act::StreamError(kind)) => {
                    let data = serde_json::json!({"type": "error", "error": {"type": kind, "message": "SECRET-BODY"}});
                    respond(&mut stream, 200, "text/event-stream", &format!("event: error\ndata: {data}\n\n"));
                }
                Some(Act::Close) => {}
                Some(Act::Hang) => held.push(stream),
                Some(Act::HeadersOnly) => {
                    let _ = stream.write_all(b"HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: 99\r\n\r\n");
                    held.push(stream);
                }
            }
        }
    });
    port
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) {
    let len = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: {content_type}\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}"
    );
}

/// 讀完一個請求，回是否為 POST。
fn read_request(stream: &mut TcpStream) -> Option<bool> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return Some(head.starts_with("post"));
        }
    }
}

fn run(script: &'static [Act], format: &str, max_retries: &str) -> Output {
    let home = tempfile::tempdir().unwrap();
    let port = start(script);
    Command::new(env!("CARGO_BIN_EXE_ommd"))
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_INTERRUPT_DIR", home.path().join("interrupts"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "SECRET-KEY")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL_READ_TIMEOUT_SECS", "1")
        .env("CLAUDE_CODE_MAX_RETRIES", max_retries)
        .env("LC_ALL", "C.UTF-8")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .args(["-p", "SECRET-PROMPT", "--output-format", format])
        .output()
        .unwrap()
}

fn lines(out: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&out.stdout).lines().map(|l| serde_json::from_str(l).expect(l)).collect()
}

fn retries(lines: &[Value]) -> Vec<Value> {
    lines.iter().filter(|l| l["subtype"] == "api_retry").cloned().collect()
}

/// 只失敗一次時的事件。
fn single(script: &'static [Act]) -> Value {
    let out = run(script, "stream-json", "10");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let events = retries(&lines(&out));
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(!events[0].to_string().contains("SECRET"), "{}", events[0]);
    events[0].clone()
}

/// AC-168-42：順序、欄位與值。
#[test]
fn ac42_event_order_and_fields() {
    let out = run(&[Act::Status(503)], "stream-json", "10");
    let lines = lines(&out);
    let kinds: Vec<_> = lines.iter().map(|l| (l["type"].as_str().unwrap(), l["subtype"].as_str().unwrap_or(""))).collect();
    assert_eq!(kinds, [("system", "init"), ("system", "api_retry"), ("assistant", ""), ("result", "success")]);
    let event = &lines[1];
    let mut keys: Vec<_> = event.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["attempt", "error", "error_status", "max_retries", "retry_delay_ms", "session_id", "subtype", "type", "uuid"]
    );
    assert_eq!((&event["attempt"], &event["max_retries"]), (&1.into(), &10.into()));
    assert_eq!((&event["error_status"], &event["error"]), (&503.into(), &"server_error".into()));
    assert!((500..=625).contains(&event["retry_delay_ms"].as_u64().unwrap()), "{event}");
    assert_eq!(event["session_id"], lines[0]["session_id"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("retrying in"), "stderr 提示照舊");
}

/// AC-168-43、47：分類與狀態碼；事件不含 prompt、金鑰、回應本文。
#[test]
fn ac43_error_mapping() {
    let cases: [(&'static [Act], &str, Value); 7] = [
        (&[Act::Status(429)], "rate_limit", 429.into()),
        (&[Act::Status(529)], "overloaded", 529.into()),
        (&[Act::StreamError("overloaded_error")], "overloaded", 529.into()),
        (&[Act::Status(502)], "server_error", 502.into()),
        (&[Act::StreamError("api_error")], "server_error", 500.into()),
        (&[Act::Status(408)], "unknown", 408.into()),
        (&[Act::Close], "unknown", Value::Null),
    ];
    for (script, error, status) in cases {
        let event = single(script);
        assert_eq!(event["error"], error, "{event}");
        assert_eq!(event.get("error_status"), Some(&status), "{event}");
        assert!(event.get("no_response").is_none(), "{event}");
    }
}

/// AC-168-44：只有未收到標頭的讀取逾時才有 `no_response`。
#[test]
fn ac44_no_response_only_before_headers() {
    let event = single(&[Act::Hang]);
    assert_eq!(event["max_retries"], 1);
    assert_eq!((&event["error"], event.get("error_status")), (&"unknown".into(), Some(&Value::Null)));
    assert_eq!(event["no_response"]["retry_wait_ms"], 1000);
    assert!(event["no_response"]["waited_ms"].as_u64().unwrap() >= 1000, "{event}");

    let event = single(&[Act::HeadersOnly]);
    assert_eq!(event["error"], "unknown");
    assert!(event.get("no_response").is_none(), "{event}");
}

/// AC-168-45：每次重試一個事件；不可重試的錯誤沒有事件。
#[test]
fn ac45_one_event_per_retry() {
    let events = lines(&run(&[Act::Status(503); 3], "stream-json", "2"));
    let retried = retries(&events);
    let attempts: Vec<_> = retried.iter().map(|e| e["attempt"].as_u64().unwrap()).collect();
    assert_eq!(attempts, [1, 2]);
    assert_ne!(retried[0]["uuid"], retried[1]["uuid"]);
    assert_eq!(events.last().unwrap()["is_error"], true);

    let events = lines(&run(&[Act::Status(400)], "stream-json", "2"));
    assert!(retries(&events).is_empty(), "{events:?}");
}

/// AC-168-46：text 與 json 的 stdout 沒有事件。
#[test]
fn ac46_other_formats_unchanged() {
    for format in ["text", "json"] {
        let out = run(&[Act::Status(503)], format, "10");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("pong") && !stdout.contains("api_retry"), "{format}: {stdout}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("retrying in"), "{format}");
    }
}
```

## 步驟 6：`W/docs/usage.md`（worktree **根目錄**的 `docs/usage.md`，約 3500 行；不是 `oh-my-moda/docs/usage.md`）
「### 模型請求自動重試（D-106）」一節中，`- 等待中可隨時中斷：互動模式按 Ctrl+C 或 Esc 回到輸入列；` 開頭那一行的上一行加：
```markdown
- `--output-format stream-json`（v0.11.0 起，D-110）：主對話每次重試前另送一行 `{"type":"system","subtype":"api_retry",…}`，含 `attempt`、`max_retries`、`retry_delay_ms`、`error_status`（沒有 HTTP 回應時為 null）、`error`（`rate_limit`、`overloaded`、`server_error`、`unknown`）、`uuid`、`session_id`。還沒收到回應標頭就讀取逾時時，多一個 `no_response`（`waited_ms`、`retry_wait_ms`）。子代理的重試不送；`text` 與 `json` 輸出不變。
```

## 步驟 7：自查與提交
1. Bash，貼原始輸出：
   - `git -C W status --short`（應為 18 個 M、3 個 ??；`src/retry_event/` 目錄算一個 ??）
   - `git -C W diff`
   - `wc -l C/oh-my-moda-agent/src/loop_.rs`（必須是 1130）
   - `grep -rn 'describe("request to"' C/oh-my-moda-model/src`（只剩 `client_timeouts.rs` 與 `client_timeouts/tests.rs`）
2. Bash：`git -C W add oh-my-moda/crates docs/usage.md`，再 `git -C W commit -m 'D-110: stream-json 在重試前送出 system/api_retry 事件（試跑）'`。不 amend、不 push。
3. Bash：`git -C W status --short` 必須沒有輸出。
4. **用 Edit 寫進本檔**（只印在對話裡不算完成）：把本檔最後一行換成 commit hash、`git show --stat HEAD` 原始輸出與未完成事項。沒有做的檢查照實寫「沒有做」。

## Reply

commit 62961f338c87565e58b66c0639e00ebb23bad2b0 (62961f338)

`git show --stat HEAD` 原始輸出：
```
commit 62961f338c87565e58b66c0639e00ebb23bad2b0
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 20:12:18 2026 +0800

    D-110: 修正 retry_notice 可見性與等待時間起點（試跑）

 oh-my-moda/crates/oh-my-moda-agent/src/lib.rs                  | 2 +-
 oh-my-moda/crates/oh-my-moda-model/src/retry.rs                | 2 +-
 oh-my-moda/crates/oh-my-moda-model/src/retry/classify/tests.rs | 1 -
 3 files changed, 2 insertions(+), 3 deletions(-)
```

`git status --short`：無輸出（已乾淨）。

修正 1 已完成：`retry_notice` 改回 `pub`、`sent_at` 移至送出請求前、`classify/tests.rs` 檔尾多餘空行已刪除；再次 commit 為 `62961f338`（試跑，不 push、不開 PR、不改 backlog/changelog、不通知 lead/platform）。

REPLY-DONE
