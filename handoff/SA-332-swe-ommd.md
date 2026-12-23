# SA-332 → swe-ommd（試跑，只做 B 節逾時）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** SA-332（sa，Medium）：支援 `API_TIMEOUT_MS`（REQ-303 B 節，FR-303-08～10）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd`（分支 `SA-332-swe-ommd`，已建好）。

## 需求
- `API_TIMEOUT_MS` 是每次嘗試等待回應標頭的時限；非串流請求（`/chat/completions`）是整個回應的時限。收到標頭後的串流不受它限制，仍由 `OMMD_MODEL_READ_TIMEOUT_SECS` 控制閒置。
- 有設定時，等待標頭只看 `API_TIMEOUT_MS`，比閒置時限長也不得提早中斷。
- `0`：等待標頭不限時；非串流請求仍有 300 秒上限。負數、非數字：視為未設並警告一次。超過 2147483647 以該值計算。未設：行為完全不變。
- 逾時訊息寫出等了多久與變數名稱；照既有規則重試，每次重新計時。
- **這次不做：** A 節自訂標頭。

原因：目前 client 的 `read_timeout` 連等待標頭也計入，所以設定 `API_TIMEOUT_MS` 時 client 不設 `read_timeout`，改由程式在讀取本體時計時。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit，新檔用 Write；路徑一律用絕對路徑。
- Edit 只改寫明的行。**不要改動相鄰行**，例如不要刪掉旁邊的 `use`、註解或 `pub`。程式碼照下文逐字抄，順序也照下文，引號前不要加反斜線。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列檔案。

`W` 代表 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd`，`M` 代表 `W/oh-my-moda/crates/oh-my-moda-model`，執行時請換成完整路徑。

## 步驟 1：新檔 `M/src/client_timeouts/api_timeout.rs`
```rust
//! `API_TIMEOUT_MS`：每次嘗試等待回應標頭的時限（REQ-303 B 節；SA-332）。
//!
//! reqwest 的 `read_timeout` 也涵蓋等待標頭，無法分開設定。因此設定本變數時，
//! client 不設 `read_timeout`，標頭時限與本體的閒置逾時都在這裡計時。

use super::{ClientTimeouts, READ_TIMEOUT_ENV};
use crate::error::{TransportError, TransportKind};
use std::time::Duration;

/// 等待回應標頭的時限（毫秒）的環境變數；`0` 表示不限制。
pub const API_TIMEOUT_ENV: &str = "API_TIMEOUT_MS";
/// 可接受的最大毫秒數；超過時以此計算。
const MAX_MS: u64 = 2_147_483_647;
/// `API_TIMEOUT_MS=0` 時，非串流請求整個回應的上限。
const NON_STREAMING_CAP: Duration = Duration::from_secs(300);

/// `API_TIMEOUT_MS` 的設定值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiTimeout {
    Limit(Duration),
    /// `0`：不限制等待標頭的時間。
    Unlimited,
}

impl ApiTimeout {
    /// 非串流請求整個回應的上限。
    fn non_streaming(self) -> Duration {
        match self {
            Self::Limit(limit) => limit,
            Self::Unlimited => NON_STREAMING_CAP,
        }
    }
}

/// 值無效時回 `Err`；空字串視為未設。
fn parse(value: &str) -> Result<Option<ApiTimeout>, ()> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(());
    }
    // 全為數字時只可能因溢位而失敗。
    Ok(Some(match value.parse::<u64>().unwrap_or(MAX_MS).min(MAX_MS) {
        0 => ApiTimeout::Unlimited,
        ms => ApiTimeout::Limit(Duration::from_millis(ms)),
    }))
}

/// 讀取環境變數；無效值每個程序警告一次並視為未設。
pub(super) fn from_env() -> Option<ApiTimeout> {
    static WARNED: std::sync::Once = std::sync::Once::new();
    let value = std::env::var(API_TIMEOUT_ENV).ok()?;
    parse(&value).unwrap_or_else(|()| {
        WARNED.call_once(|| {
            eprintln!("warning: ignoring {API_TIMEOUT_ENV}={value:?}: expected milliseconds as a non-negative integer");
        });
        None
    })
}

fn read_timeout_error(message: String) -> anyhow::Error {
    anyhow::Error::new(TransportError { kind: TransportKind::ReadTimeout, message })
}

fn limit_error(host: &str, what: &str, limit: Duration) -> anyhow::Error {
    let ms = limit.as_millis();
    read_timeout_error(format!(
        "request to {host} failed: read timeout, no {what} within {ms}ms; \
         if the API is slow to answer, or a proxy or gateway holds responses, set {API_TIMEOUT_ENV} above {ms}"
    ))
}

impl ClientTimeouts {
    /// 送出請求並等到回應標頭。
    pub(crate) async fn send(
        &self,
        host: &str,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, anyhow::Error> {
        let sent = match self.api_timeout {
            Some(ApiTimeout::Limit(limit)) => tokio::time::timeout(limit, request.send())
                .await
                .map_err(|_| limit_error(host, "response headers", limit))?,
            Some(ApiTimeout::Unlimited) | None => request.send().await,
        };
        sent.map_err(|e| self.describe("request to", host, &e))
    }

    /// 執行一次讀取本體的動作；client 沒有設 `read_timeout` 時在這裡計算閒置逾時。
    pub(crate) async fn idle<T>(
        &self,
        action: &str,
        host: &str,
        read: impl Future<Output = Result<T, reqwest::Error>>,
    ) -> Result<T, anyhow::Error> {
        let result = if self.api_timeout.is_some() {
            tokio::time::timeout(self.read, read).await.map_err(|_| {
                let secs = self.read.as_secs();
                read_timeout_error(format!(
                    "{action} {host} failed: read timeout, no data for {secs}s ({READ_TIMEOUT_ENV})"
                ))
            })?
        } else {
            read.await
        };
        result.map_err(|e| self.describe(action, host, &e))
    }

    /// 非串流請求：時限涵蓋整個回應；`API_TIMEOUT_MS=0` 時上限 300 秒。
    pub(crate) async fn non_streaming<T>(
        &self,
        host: &str,
        exchange: impl Future<Output = Result<T, anyhow::Error>>,
    ) -> Result<T, anyhow::Error> {
        let Some(limit) = self.api_timeout.map(ApiTimeout::non_streaming) else {
            return exchange.await;
        };
        match tokio::time::timeout(limit, exchange).await {
            Ok(result) => result,
            Err(_) => Err(limit_error(host, "complete response", limit)),
        }
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：新檔 `M/src/client_timeouts/api_timeout/tests.rs`
```rust
use super::*;

fn limit(ms: u64) -> Result<Option<ApiTimeout>, ()> {
    Ok(Some(ApiTimeout::Limit(Duration::from_millis(ms))))
}

#[test]
fn parses_milliseconds() {
    assert_eq!(parse("2000"), limit(2000));
    assert_eq!(parse(" 2000 "), limit(2000));
    assert_eq!(parse("0"), Ok(Some(ApiTimeout::Unlimited)));
    assert_eq!(parse(""), Ok(None));
    assert_eq!(parse("2147483648"), limit(MAX_MS));
    assert_eq!(parse("99999999999999999999999"), limit(MAX_MS));
    for invalid in ["abc", "-1", "+1", "1.5", "10s"] {
        assert_eq!(parse(invalid), Err(()), "{invalid}");
    }
}

/// `0` 時非串流請求仍有 300 秒上限。
#[test]
fn non_streaming_cap() {
    assert_eq!(ApiTimeout::Unlimited.non_streaming(), Duration::from_secs(300));
    assert_eq!(ApiTimeout::Limit(Duration::from_secs(400)).non_streaming(), Duration::from_secs(400));
}
```

## 步驟 3：`M/src/client_timeouts.rs`（6 處）
1. `use crate::error::{TransportError, TransportKind};` 的上一行加（含空行）：
```rust
mod api_timeout;

pub use api_timeout::{API_TIMEOUT_ENV, ApiTimeout};

```
2. `pub struct ClientTimeouts` 內 `    pub read: Duration,` 的下一行加：
```rust
    /// `API_TIMEOUT_MS`；`None`＝未設，等待標頭也以 `read` 為限（SA-332）。
    pub api_timeout: Option<ApiTimeout>,
```
3. `            read: Duration::from_secs(DEFAULT_READ_TIMEOUT_SECS),` 的下一行加 `            api_timeout: None,`
4. `            read: env_secs(READ_TIMEOUT_ENV).unwrap_or(d.read),` 的下一行加 `            api_timeout: api_timeout::from_env(),`
5. `build_client` 函式內容（從 `        crate::tls::model_client_builder()` 到 `            .expect(...)` 那一行）換成：
```rust
        let mut builder = crate::tls::model_client_builder().connect_timeout(self.connect);
        if self.api_timeout.is_none() {
            // 有設 `API_TIMEOUT_MS` 時由 `api_timeout` 模組計時。
            builder = builder.read_timeout(self.read);
        }
        builder.build().expect("reqwest client with connect/read timeouts should build")
```
6. `read_json` 函式：
   - 簽章中的 `response: reqwest::Response` 換成 `mut response: reqwest::Response`
   - `        let body = response.bytes().await.map_err(|e| self.describe("response read from", host, &e))?;` 換成：
```rust
        let mut body = Vec::new();
        while let Some(chunk) = self.idle("response read from", host, response.chunk()).await? {
            body.extend_from_slice(&chunk);
        }
```

## 步驟 4：呼叫端（5 個檔）
1. `M/src/error.rs`：
   - `use crate::anthropic::sse_error::StreamApiError;` 的下一行加 `use crate::client_timeouts::ClientTimeouts;`
   - `    pub(crate) async fn from_response(host: String, response: reqwest::Response) -> Self {` 換成：
```rust
    pub(crate) async fn from_response(host: String, response: reqwest::Response, timeouts: &ClientTimeouts) -> Self {
```
   - `        let body = response.text().await.unwrap_or_default();` 換成：
```rust
        let body = timeouts.idle("response read from", &host, response.text()).await.unwrap_or_default();
```
2. `M/src/anthropic/response.rs`：這一段
```rust
        let response = request
            .json(payload)
            .send()
            .await
            .map_err(|e| self.timeouts.describe("request to", &host, &e))?;
        if !response.status().is_success() {
            return Err(crate::error::HttpStatusError::from_response(host, response).await.into());
        }
```
換成：
```rust
        let response = self.timeouts.send(&host, request.json(payload)).await?;
        if !response.status().is_success() {
            return Err(crate::error::HttpStatusError::from_response(host, response, &self.timeouts).await.into());
        }
```
3. `M/src/anthropic/sse.rs`：
   - 刪掉 `use futures::StreamExt as _;` 這一行（只刪這一行）。
   - `read_sse` 簽章中的 `        response: reqwest::Response,` 換成 `        mut response: reqwest::Response,`
   - 刪掉 `        let mut stream = response.bytes_stream();` 這一行。
   - 這兩行
```rust
        while let Some(chunk) = stream.next().await {
            let bytes = chunk.map_err(|e| self.timeouts.describe("stream read from", &host, &e))?;
```
   換成：
```rust
        while let Some(bytes) = self.timeouts.idle("stream read from", &host, response.chunk()).await? {
```
4. `M/src/anthropic.rs` 的 `list_models`：
   - `            let body = response.text().await.unwrap_or_default();` 換成：
```rust
            let body = self.timeouts.idle("model list read from", &host, response.text()).await.unwrap_or_default();
```
   - 這三行
```rust
        let json: Value = response
            .json()
            .await
```
   換成（下一行 `            .map_err(|e| anyhow::anyhow!("failed to parse model list from {}: {}", host, e))?;` 不動）：
```rust
        let json: Value = self
            .timeouts
            .idle("model list read from", &host, response.json())
            .await
```
5. `M/src/moda.rs`：從 `#[async_trait]`（其下一行是 `impl Attempt for ChatAttempt<'_> {`）到該 `impl` 的右大括號 `}` 整段換成：
```rust
#[async_trait]
impl Attempt for ChatAttempt<'_> {
    type Response = Value;

    async fn send(&mut self) -> Result<Value, AttemptError> {
        let host = endpoint_host(&self.model.endpoint);
        Ok(self.model.timeouts.non_streaming(&host, self.exchange(&host)).await?)
    }
}

impl ChatAttempt<'_> {
    /// 送出請求並讀完回應本體。
    async fn exchange(&self, host: &str) -> Result<Value, anyhow::Error> {
        let ModaModel { client, endpoint, timeouts, .. } = self.model;
        let request = client
            .post(format!("{endpoint}/chat/completions"))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .body(self.body.to_string());
        let response = timeouts.send(host, request).await?;
        if !response.status().is_success() {
            return Err(HttpStatusError::from_response(host.to_string(), response, timeouts).await.into());
        }
        timeouts.read_json(host, response).await
    }
}
```

## 步驟 5：既有測試補欄位（5 個檔、6 處）
`ClientTimeouts { … }` 建構時多一個欄位，在 `read: …,` 的下一行加 `..Default::default()`，縮排與 `read:` 相同：
- `M/src/client_timeouts/tests.rs`：1 處
- `M/tests/d033_client_timeouts.rs`：2 處（第 22、164 行附近；`ClientTimeouts::default()` 不用改）
- `M/tests/d048_stream_errors.rs`：1 處
- `M/tests/d049_long_generation_streaming.rs`：1 處
- `M/tests/d106_default_retry.rs`：1 處，單行寫法，`read: Duration::from_millis(200) }` 換成 `read: Duration::from_millis(200), ..Default::default() }`

## 步驟 6：新檔 `M/tests/sa332_api_timeout.rs`
```rust
//! SA-332（REQ-303 B 節）：`API_TIMEOUT_MS` 只限制等待回應標頭，閒置逾時另計。

use oh_my_moda_model::client_timeouts::ApiTimeout;
use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, ModaModel, RetryPolicy};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const NO_RETRY: RetryPolicy = RetryPolicy { max_retries: 0, base_delay: Duration::ZERO };

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// 讀完一個請求，回是否為 POST。
async fn read_request(sock: &mut TcpStream) -> bool {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 4096]);
    loop {
        let n = sock.read(&mut tmp).await.unwrap_or(0);
        if n == 0 {
            return false;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post");
        }
    }
}

/// POST：等 `header_delay` 後送標頭，再每隔 `gap` 送一段本體；GET（模型清單）回 404。
async fn serve(content_type: &'static str, header_delay: Duration, gap: Duration, pieces: Vec<String>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            if !read_request(&mut sock).await {
                let _ = sock.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").await;
                continue;
            }
            tokio::time::sleep(header_delay).await;
            let head = format!("HTTP/1.1 200 OK\r\ncontent-type: {content_type}\r\nconnection: close\r\n\r\n");
            let _ = sock.write_all(head.as_bytes()).await;
            for piece in &pieces {
                tokio::time::sleep(gap).await;
                let _ = sock.write_all(piece.as_bytes()).await;
            }
        }
    });
    format!("http://{addr}")
}

/// 4 段文字加 `message_stop`，共 5 段。
fn sse() -> Vec<String> {
    let delta = serde_json::json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "x"}});
    let mut pieces = vec![format!("event: content_block_delta\ndata: {delta}\n\n"); 4];
    pieces.push("event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n".to_string());
    pieces
}

/// 以串流路徑送一次請求；回文字或錯誤訊息。
async fn anthropic(url: String, api_timeout: Option<ApiTimeout>, read: Duration) -> Result<String, String> {
    let timeouts = ClientTimeouts { connect: ms(2000), read, api_timeout };
    let model = AnthropicModel::with_timeouts(url, Some("k".into()), "m".into(), timeouts)
        .with_default_max_tokens(32_000)
        .with_retry_policy(NO_RETRY);
    model.generate("hi", None).await.map(|g| g.text).map_err(|e| e.to_string())
}

/// AC-303-09：標頭逾時的時間與訊息。
#[tokio::test]
async fn header_wait_is_limited() {
    let url = serve("text/event-stream", ms(5000), ms(0), sse()).await;
    let started = Instant::now();
    let err = anthropic(url, Some(ApiTimeout::Limit(ms(400))), ms(3000)).await.unwrap_err();
    assert!(started.elapsed() >= ms(400) && started.elapsed() < ms(2500), "{:?}", started.elapsed());
    assert!(err.contains("API_TIMEOUT_MS above 400"), "{err}");
}

/// AC-303-10 前半：標頭時限比閒置時限長時，不以閒置時限中斷。
#[tokio::test]
async fn header_wait_may_exceed_idle_timeout() {
    let url = serve("text/event-stream", ms(1200), ms(10), sse()).await;
    let text = anthropic(url, Some(ApiTimeout::Limit(ms(5000))), ms(500)).await;
    assert_eq!(text.as_deref(), Ok("xxxx"));
}

/// AC-303-10 後半：標頭已送達後，本體停頓由閒置時限處理。
#[tokio::test]
async fn stalled_body_hits_idle_timeout() {
    let url = serve("text/event-stream", ms(0), ms(3000), sse()).await;
    let err = anthropic(url, Some(ApiTimeout::Limit(ms(10_000))), ms(500)).await.unwrap_err();
    assert!(err.contains("read timeout") && err.contains("OMMD_MODEL_READ_TIMEOUT_SECS"), "{err}");
}

/// AC-303-11：串流總時間超過標頭時限仍成功。
#[tokio::test]
async fn streaming_is_not_limited_after_headers() {
    let url = serve("text/event-stream", ms(0), ms(300), sse()).await;
    let text = anthropic(url, Some(ApiTimeout::Limit(ms(700))), ms(3000)).await;
    assert_eq!(text.as_deref(), Ok("xxxx"));
}

/// AC-303-12：`0` 不限制等待標頭；未設時沿用閒置時限。
#[tokio::test]
async fn zero_waits_and_unset_keeps_idle_limit() {
    let url = serve("text/event-stream", ms(1200), ms(10), sse()).await;
    let text = anthropic(url.clone(), Some(ApiTimeout::Unlimited), ms(500)).await;
    assert_eq!(text.as_deref(), Ok("xxxx"));
    let err = anthropic(url, None, ms(500)).await.unwrap_err();
    assert!(err.contains("OMMD_MODEL_READ_TIMEOUT_SECS"), "{err}");
}

/// FR-303-08：非串流請求的時限涵蓋整個回應。
#[tokio::test]
async fn non_streaming_limit_covers_the_body() {
    let body = r#"{"choices":[{"message":{"content":"pong"}}]}"#;
    let pieces: Vec<String> = body.as_bytes().chunks(9).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    let url = serve("application/json", ms(0), ms(300), pieces).await;
    let run = |limit| {
        let timeouts = ClientTimeouts { connect: ms(2000), read: ms(3000), api_timeout: Some(ApiTimeout::Limit(limit)) };
        let model = ModaModel::with_timeouts(url.clone(), Some("k".into()), timeouts)
            .with_default_model(Some("m".into()))
            .with_retry_policy(NO_RETRY);
        async move { model.generate("hi", None).await.map(|g| g.text).map_err(|e| e.to_string()) }
    };
    let err = run(ms(700)).await.unwrap_err();
    assert!(err.contains("no complete response") && err.contains("API_TIMEOUT_MS"), "{err}");
    assert_eq!(run(ms(8000)).await.as_deref(), Ok("pong"));
}
```

## 步驟 7：`W/docs/usage.md`（worktree **根目錄**的 `docs/usage.md`，約 3500 行；不是 `oh-my-moda/docs/usage.md`）
「### 模型連線逾時（D-033）」一節中：
1. `| 讀取逾時 | 120 秒 |` 開頭那一行的下一行加：
```markdown
| 等待回應標頭（v0.11.0 起，SA-332） | 同讀取逾時 | 每次嘗試等待回應標頭的上限（毫秒）；`/chat/completions` 為整個回應的上限 | `API_TIMEOUT_MS` |
```
2. `- 環境變數為空、0 或非數字時沿用預設值。` 這一行換成：
```markdown
- `OMMD_MODEL_*` 環境變數為空、0 或非數字時沿用預設值。
- 設定 `API_TIMEOUT_MS` 後，等待標頭只看這個值，不受讀取逾時限制；收到標頭後的串流仍由讀取逾時控制。`0` 表示不限制等待標頭的時間，但 `/chat/completions` 仍有 300 秒上限。負數或非數字視為未設，並警告一次。
- 未設 `API_TIMEOUT_MS` 時為 120 秒，與 Claude Code 的 600 秒不同。
```

## 步驟 8：自查與提交
1. Bash，貼原始輸出：
   - `git -C W status --short`（應為 12 個 M、3 個 ??；`src/client_timeouts/api_timeout/` 目錄算一個 ??）
   - `git -C W diff`（逐段對照步驟 3～5，確認沒有多刪、順序相同）
   - `grep -rn 'bytes_stream\|StreamExt\|from_response(' M/src`（只剩 3 處 `from_response(`）
2. Bash：`git -C W add oh-my-moda/crates docs/usage.md`，再 `git -C W commit -m 'SA-332: 支援 API_TIMEOUT_MS（REQ-303 B 節；試跑）'`。不 amend、不 push。
3. Bash：`git -C W status --short` 必須沒有輸出。
4. **用 Edit 寫進本檔**（只印在對話裡不算完成）：把本檔最後一行換成 commit hash、`git show --stat HEAD` 原始輸出與未完成事項。沒有做的檢查照實寫「沒有做」。

## Reply

REPLY-PENDING

## 接續 1（OMMD-WATCH，2026-12-23）
步驟 1～6 已完成並核對正確，**不要重做，也不要重讀那些檔案**。上一個 session 因多次讀取整份 `usage.md` 用盡 context。只做下面幾步：

1. Read `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd/docs/usage.md`，**必須帶 `offset` 2420、`limit` 25**，不可讀整份。
2. Edit 同一檔：`old_string` 為 `| 讀取逾時 | 120 秒 | 兩次收到資料之間的閒置上限（非總時長） | `OMMD_MODEL_READ_TIMEOUT_SECS` |` 這一整行，`new_string` 為原行加上下一行：
```markdown
| 等待回應標頭（v0.11.0 起，SA-332） | 同讀取逾時 | 每次嘗試等待回應標頭的上限（毫秒）；`/chat/completions` 為整個回應的上限 | `API_TIMEOUT_MS` |
```
3. Edit 同一檔：`- 環境變數為空、0 或非數字時沿用預設值。` 換成：
```markdown
- `OMMD_MODEL_*` 環境變數為空、0 或非數字時沿用預設值。
- 設定 `API_TIMEOUT_MS` 後，等待標頭只看這個值，不受讀取逾時限制；收到標頭後的串流仍由讀取逾時控制。`0` 表示不限制等待標頭的時間，但 `/chat/completions` 仍有 300 秒上限。負數或非數字視為未設，並警告一次。
- 未設 `API_TIMEOUT_MS` 時為 120 秒，與 Claude Code 的 600 秒不同。
```
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd diff docs/usage.md`（只有上面兩處）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd add oh-my-moda/crates docs/usage.md`，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd commit -m 'SA-332: 支援 API_TIMEOUT_MS（REQ-303 B 節；試跑）'`。不 amend、不 push、不跑 cargo、不執行 ommd。
6. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-ommd show --stat HEAD`（15 個檔）。
7. 用 Edit 把本檔最後一行換成 commit hash、步驟 6 的原始輸出與未完成事項。只印在對話裡不算完成。

commit 79dd50ca2517d23d39a624776c3258062b04c23f (SA-332-swe-ommd)

git show --stat HEAD 原始輸出：
commit 79dd50ca2517d23d39a624776c3258062b04c23f
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 21:07:38 2026 +0800

    SA-332: 支援 API_TIMEOUT_MS（REQ-303 B 節；試跑）

 docs/usage.md                                      |   5 +-
 .../crates/oh-my-moda-model/src/anthropic.rs       |   7 +-
 .../oh-my-moda-model/src/anthropic/response.rs     |   8 +-
 .../crates/oh-my-moda-model/src/anthropic/sse.rs   |   7 +-
 .../crates/oh-my-moda-model/src/client_timeouts.rs |  26 ++--
 .../src/client_timeouts/api_timeout.rs             | 128 ++++++++++++++++++++
 .../src/client_timeouts/api_timeout/tests.rs       |  25 ++++
 .../oh-my-moda-model/src/client_timeouts/tests.rs  |   1 +
 oh-my-moda/crates/oh-my-moda-model/src/error.rs    |   5 +-
 oh-my-moda/crates/oh-my-moda-model/src/moda.rs     |  21 ++--
 .../oh-my-moda-model/tests/d033_client_timeouts.rs |   2 +
 .../oh-my-moda-model/tests/d048_stream_errors.rs   |   1 +
 .../tests/d049_long_generation_streaming.rs        |   1 +
 .../oh-my-moda-model/tests/d106_default_retry.rs   |   2 +-
 .../oh-my-moda-model/tests/sa332_api_timeout.rs    | 133 +++++++++++++++++++++
 15 files changed, 339 insertions(+), 33 deletions(-)

未完成事項：步驟 8 第 1 小項的 git diff 與 grep from_response 自查沒有做（接續 1 節未要求）。
