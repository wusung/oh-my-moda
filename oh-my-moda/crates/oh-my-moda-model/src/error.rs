//! HTTP status classification shared with the fallback-model chain (REQ-174).
//!
//! Two error shapes carry an HTTP status:
//!
//! - [`HttpStatusError`]: emitted by implementations that inspect the status
//!   themselves (AnthropicMessages path). `Display` reproduces the historical
//!   error text byte-for-byte so callers that only format the error see no
//!   change.
//! - `reqwest::Error`: produced by `error_for_status()`; the status is read
//!   via [`reqwest::Error::status`].

mod detail;

pub use detail::ErrorDetail;

use crate::anthropic::sse_error::StreamApiError;
use crate::client_timeouts::ClientTimeouts;
use reqwest::header::HeaderMap;
use serde_json::Value;

/// An HTTP error response from a model endpoint.
#[derive(Debug)]
pub struct HttpStatusError {
    /// Host portion of the endpoint (never credentials).
    pub host: String,
    /// HTTP status code returned by the endpoint.
    pub status: u16,
    /// First ~200 chars of the response body (no credentials are attached to
    /// requests, so the body is not expected to carry secrets; it is still
    /// only for diagnostics and is never forwarded into fallback notices).
    pub snippet: String,
    /// D-106：重試判斷所需的標頭與錯誤欄位（截斷摘要之前由完整本文解析）。
    pub hints: RetryHints,
    /// 給使用者看的內容，由完整本文取出（REQ-315 FR-315-11）；`Display` 不使用。
    pub detail: ErrorDetail,
}

/// 錯誤回應中與重試有關的欄位；只存判斷所需，不存本文。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetryHints {
    /// `Retry-After` 的整數秒；HTTP date 等其他格式視為沒有。
    pub retry_after_secs: Option<u64>,
    /// `x-should-retry`。
    pub should_retry: Option<bool>,
    /// `error.type`。
    pub error_type: Option<String>,
    /// `error.code`。
    pub error_code: Option<String>,
    /// `error.details.error_code`。
    pub details_error_code: Option<String>,
    /// REQ-310 FR-310-08：以完整本文判斷是否為上下文超限（截斷前判斷）。
    pub context_overflow: bool,
}

impl RetryHints {
    pub(crate) fn parse(headers: &HeaderMap, body: &str) -> Self {
        let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).map(str::trim);
        let json: Value = serde_json::from_str(body).unwrap_or_default();
        let field = |pointer: &str| json.pointer(pointer).and_then(Value::as_str).map(str::to_string);
        Self {
            retry_after_secs: header("retry-after")
                .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
                .map(|v| v.parse().unwrap_or(u64::MAX)),
            should_retry: header("x-should-retry").and_then(|v| v.to_ascii_lowercase().parse().ok()),
            error_type: field("/error/type"),
            error_code: field("/error/code"),
            details_error_code: field("/error/details/error_code"),
            context_overflow: crate::context_overflow::is_overflow_text(body),
        }
    }

    /// 429 屬於額度用盡（重試無法恢復）。只比對欄位值，不看 `message`（FR-168-20）。
    pub fn is_quota_exhausted(&self) -> bool {
        let exhausted = |v: &Option<String>| matches!(v.as_deref(), Some("insufficient_quota" | "budget_exceeded"));
        self.details_error_code.as_deref() == Some("enforced_spend_limit_reached")
            || exhausted(&self.error_type)
            || exhausted(&self.error_code)
    }
}

impl HttpStatusError {
    /// 由非 2xx 回應建立：先從完整本文取出 [`RetryHints`] 與 [`ErrorDetail`]，再截斷成摘要。
    pub(crate) async fn from_response(host: String, response: reqwest::Response, timeouts: &ClientTimeouts) -> Self {
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let body = timeouts.idle("response read from", &host, crate::bounded::error_text(response)).await.unwrap_or_default();
        Self {
            host,
            status,
            snippet: body.chars().take(200).collect(),
            hints: RetryHints::parse(&headers, &body),
            detail: ErrorDetail::parse(&body),
        }
    }
}

impl std::fmt::Display for HttpStatusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "model endpoint {} returned HTTP {}: {}",
            self.host, self.status, self.snippet
        )
    }
}

impl std::error::Error for HttpStatusError {}

/// 端點的 host（錯誤訊息用，不含憑證）；無法解析時回去掉結尾 `/` 的原字串。
pub fn endpoint_host(endpoint: &str) -> String {
    let base = endpoint.trim_end_matches('/');
    reqwest::Url::parse(base)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| base.to_string())
}

/// 沒有金鑰（AC-221-02：提示 `ommd auth login`；只含 host，不含憑證）。
pub fn missing_key(endpoint: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "no API key configured for model endpoint host {}: run `ommd auth login` (or /login in interactive mode), or set OMMD_AUTH_TOKEN or OMMD_API_KEY",
        endpoint_host(endpoint)
    )
}

/// Extract the HTTP status from an error returned by a model call, if any.
///
/// Returns `Some(status)` only for HTTP responses (any status code);
/// transport-level failures (DNS, connect, timeout, reset) return `None`
/// and never trigger the fallback chain (REQ-174 / OQ-3).
pub fn http_status_of(err: &anyhow::Error) -> Option<u16> {
    if let Some(e) = err.downcast_ref::<HttpStatusError>() {
        return Some(e.status);
    }
    if let Some(e) = err.downcast_ref::<reqwest::Error>() {
        return e.status().map(|s| s.as_u16());
    }
    None
}

/// 供應商 HTTP 錯誤訊息：含供應商 id、主機、狀態碼、本文摘要；
/// 只有 401 才附金鑰來源，沒有狀態碼時不附（避免被誤以為金鑰問題）。
/// 不含金鑰值與標頭值（NFR-323-01）。由 chat_completions 的對話與模型清單共用。
pub(crate) fn provider_http_error(
    host: &str,
    provider_id: &str,
    status: Option<u16>,
    detail: &str,
    key_source: &Option<String>,
) -> String {
    match status {
        Some(401) => {
            let key_source_msg = match key_source {
                Some(src) => format!("(key source: {src})"),
                None => "(no key configured)".to_string(),
            };
            format!("provider {provider_id} model endpoint {host} returned HTTP 401: {detail} {key_source_msg}")
        }
        Some(code) => {
            format!("provider {provider_id} model endpoint {host} returned HTTP {code}: {detail}")
        }
        None => format!("provider {provider_id} model endpoint {host}: {detail}"),
    }
}

/// fallback 鏈切換用的狀態碼（REQ-174、FR-168-24）：HTTP 回應的狀態碼，或尚未輸出內容時
/// 串流中的 `overloaded_error`（529）／`api_error`（500）。已輸出內容的串流錯誤回 `None`，
/// 避免換模型後重複輸出。
pub fn fallback_status_of(err: &anyhow::Error) -> Option<u16> {
    http_status_of(err).or_else(|| {
        err.downcast_ref::<StreamApiError>()
            .filter(|e| !e.output_started)
            .and_then(StreamApiError::http_status)
    })
}

/// FR-168-28：從錯誤中取出斷線前已累積、可保留以繼續回合的內容。
/// 僅在 `output == Output::Started`（已有區塊完成）且失敗為連線中斷時回傳 `Some`。
pub fn preserved_output_of(err: &anyhow::Error) -> Option<crate::traits::Generation> {
    err.downcast_ref::<crate::retry::GaveUp>()
        .and_then(|g| g.preserved.clone())
}

/// FR-168-28：依原錯誤回傳中斷通知文字（顯示給使用者）。
/// - 串流中的伺服器錯誤：`API Error: Server error mid-response. The response above may be incomplete.`
/// - 連線中斷：`API Error: Connection lost mid-response. The response above may be incomplete.`
/// - 讀取逾時：`API Error: The response stopped arriving. The response above may be incomplete.`
pub fn interruption_notice(err: &anyhow::Error) -> Option<&'static str> {
    if let Some(e) = err.downcast_ref::<crate::anthropic::sse_error::StreamApiError>() {
        if e.http_status().is_some() {
            return Some("API Error: Server error mid-response. The response above may be incomplete.");
        }
    }
    if let Some(e) = err.downcast_ref::<TransportError>() {
        match e.kind {
            TransportKind::Connection => {
                return Some("API Error: Connection lost mid-response. The response above may be incomplete.");
            }
            TransportKind::ReadTimeout => {
                return Some("API Error: The response stopped arriving. The response above may be incomplete.");
            }
            _ => {}
        }
    }
    None
}

/// 沒有取得完整 HTTP 回應的失敗類別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportKind {
    /// 連不上、連線逾時、連線重置、DNS 失敗、回應未完整就中斷。
    Connection,
    /// 閒置讀取逾時。
    ReadTimeout,
    /// TLS 憑證驗證失敗。
    Certificate,
    /// 其他（例：網址無效）。
    Other,
}

/// 端點有回應但內容不可用（空回應、無法解析、缺停止原因、達輸出上限）。`Display` 即既有的錯誤訊息。
#[derive(Debug)]
pub struct ResponseError(pub String);

impl std::fmt::Display for ResponseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ResponseError {}

/// 傳輸層錯誤；`Display` 即既有的錯誤訊息。
#[derive(Debug)]
pub struct TransportError {
    pub kind: TransportKind,
    pub message: String,
    /// D-110：未收到回應標頭就讀取逾時時，讀取逾時的設定值；其他情況為 `None`。
    pub header_timeout: Option<std::time::Duration>,
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TransportError {}

impl TransportKind {
    pub(crate) fn of(e: &reqwest::Error) -> Self {
        if is_certificate_error(e) {
            Self::Certificate
        } else if e.is_timeout() && !e.is_connect() {
            Self::ReadTimeout
        } else if e.is_builder() || e.is_redirect() {
            Self::Other
        } else {
            Self::Connection
        }
    }
}

/// source 鏈中是否有 rustls 的憑證錯誤。`io::Error` 可能多層包裝，且 `source()` 會跳過
/// 被包裝的錯誤本身，所以遇到時改用 `get_ref` 取內層。
fn is_certificate_error(e: &reqwest::Error) -> bool {
    let mut cur: Option<&(dyn std::error::Error + 'static)> = Some(e);
    while let Some(err) = cur {
        if let Some(tls) = err.downcast_ref::<rustls::Error>() {
            return matches!(tls, rustls::Error::InvalidCertificate(_) | rustls::Error::NoCertificatesPresented);
        }
        cur = match err.downcast_ref::<std::io::Error>().and_then(|io| io.get_ref()) {
            Some(inner) => Some(inner),
            None => err.source(),
        };
    }
    false
}

#[cfg(test)]
mod tests;
