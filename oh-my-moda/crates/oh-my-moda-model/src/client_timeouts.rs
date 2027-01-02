//! D-033：模型 HTTP client 的逾時設定。
//!
//! 取代 80ddbf6ef 的 `Client::builder().timeout(30s)`。reqwest 的 `.timeout()`
//! 是整個請求的總時限（連線到本體讀完），會切斷 30 秒以上才回的非串流請求
//! （例：`ommd auto-mode critique`）與持續輸出中的串流。改用：
//! - `connect_timeout`：連不上就快速失敗；
//! - `read_timeout`：閒置逾時，兩次讀取之間（含等待回應標頭）沒有資料才逾時，
//!   保留 80ddbf6ef 的目的（後端卡住時不無限等待），但不切斷持續輸出的回應。

mod api_timeout;

pub use api_timeout::{API_TIMEOUT_ENV, ApiTimeout};

use crate::error::{ResponseError, TransportError, TransportKind};
use crate::tls::connection_hint;
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;

/// 連線逾時預設值（秒）：本機／內網端點正常連線遠低於此值。
pub const DEFAULT_CONNECT_TIMEOUT_SECS: u64 = 10;
/// 閒置讀取逾時預設值（秒）：模型在產生第一個 token 前可能思考很久，
/// 120 秒足以涵蓋長回應的首包延遲，又能在後端卡死時結束。
pub const DEFAULT_READ_TIMEOUT_SECS: u64 = 120;
/// 覆寫連線逾時（秒，正整數）的環境變數。
pub const CONNECT_TIMEOUT_ENV: &str = "OMMD_MODEL_CONNECT_TIMEOUT_SECS";
/// 覆寫閒置讀取逾時（秒，正整數）的環境變數。
pub const READ_TIMEOUT_ENV: &str = "OMMD_MODEL_READ_TIMEOUT_SECS";

/// 模型 client 的連線／閒置讀取逾時。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientTimeouts {
    pub connect: Duration,
    pub read: Duration,
    /// `API_TIMEOUT_MS`；`None` 代表未設，等待標頭也以 `read` 為限（SA-332）。
    pub api_timeout: Option<ApiTimeout>,
}

impl Default for ClientTimeouts {
    fn default() -> Self {
        Self {
            connect: Duration::from_secs(DEFAULT_CONNECT_TIMEOUT_SECS),
            read: Duration::from_secs(DEFAULT_READ_TIMEOUT_SECS),
            api_timeout: None,
        }
    }
}

impl ClientTimeouts {
    /// 預設值，`OMMD_MODEL_CONNECT_TIMEOUT_SECS`／`OMMD_MODEL_READ_TIMEOUT_SECS`
    /// 設為正整數時覆寫；其他值（空、0、非數字）忽略。
    pub fn from_env() -> Self {
        let d = Self::default();
        Self {
            connect: env_secs(CONNECT_TIMEOUT_ENV).unwrap_or(d.connect),
            read: env_secs(READ_TIMEOUT_ENV).unwrap_or(d.read),
            api_timeout: api_timeout::from_env(),
        }
    }

    /// 建立不設總時限、只設連線與閒置讀取逾時的 client；帶金鑰，不跟隨跨主機重新導向（D-115）。
    pub fn build_client(&self) -> Client {
        let mut builder = crate::tls::model_client_builder().connect_timeout(self.connect);
        if self.api_timeout.is_none() {
            // 有設 `API_TIMEOUT_MS` 時由 `api_timeout` 模組計時。
            builder = builder.read_timeout(self.read);
        }
        builder.build().expect("reqwest client with connect/read timeouts should build")
    }

    /// 把 reqwest 錯誤轉成可區分「連線逾時」與「讀取逾時」的訊息，
    /// 並把 error source 鏈逐層揭露（走訪 `std::error::Error::source`），讓 TLS 原因
    ///（`certificate is not a CA`、`not valid for this usage`）與憑證 subject 可見，
    /// 不只顯示最外層的泛用連線錯誤。
    /// `action` 例：`request to`、`failed to read stream from`。
    /// D-115：拒絕跟隨的重新導向回 [`crate::tls::RedirectRefused`]（可 downcast），不附目標 URL。
    /// D-245：代理網址無效回 [`crate::tls::InvalidProxy`]；不是 [`TransportError`]，所以不會重試。
    pub fn describe(&self, action: &str, host: &str, e: &reqwest::Error) -> anyhow::Error {
        if let Some(refused) = crate::tls::redirect_refused(e) {
            return anyhow::Error::new(refused);
        }
        if let Some(invalid) = crate::tls::invalid_proxy(e) {
            return anyhow::Error::new(invalid);
        }
        let mut message = if e.is_timeout() && e.is_connect() {
            format!(
                "{} {} failed: connect timeout after {}s ({}): {}",
                action,
                host,
                self.connect.as_secs(),
                CONNECT_TIMEOUT_ENV,
                error_chain(e)
            )
        } else if e.is_timeout() {
            format!(
                "{} {} failed: read timeout, no data for {}s ({}): {}",
                action,
                host,
                self.read.as_secs(),
                READ_TIMEOUT_ENV,
                error_chain(e)
            )
        } else {
            format!("{} {} failed: {}", action, host, error_chain(e))
        };
        if let Some(hint) = connection_hint(e) {
            message = format!("{message}; {hint}");
        }
        anyhow::Error::new(TransportError { kind: TransportKind::of(e), message, header_timeout: None })
    }

    /// 讀完非串流回應本體並解析 JSON。讀取失敗（逾時、中斷）沿用 [`Self::describe`]（可重試）；
    /// 本體完整但不是合法 JSON 屬解析錯誤（不重試，D-106）。
    pub(crate) async fn read_json(&self, host: &str, mut response: reqwest::Response) -> Result<Value, anyhow::Error> {
        let mut body = crate::bounded::Body::default();
        while let Some(chunk) = self.idle("response read from", host, response.chunk()).await? {
            body.push(&chunk)?;
        }
        serde_json::from_slice(&body.0).map_err(|e| anyhow::Error::new(ResponseError(format!("failed to parse response from {host}: {e}"))))
    }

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
}

fn env_secs(name: &str) -> Option<Duration> {
    std::env::var(name)
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|&n| n >= 1)
        .map(Duration::from_secs)
}

/// 走訪錯誤的 source 鏈，從最外層到最內層，以「 <- 」連接。
/// 讓 TLS 拒絕原因（`certificate is not a CA`、`not valid for this usage`）
/// 與憑證 subject 隨最外層的泛用連線錯誤一起揭露。
pub(crate) fn error_chain(e: &dyn std::error::Error) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut cur: &dyn std::error::Error = e;
    loop {
        parts.push(cur.to_string());
        match cur.source() {
            Some(src) => cur = src,
            None => break,
        }
    }
    parts.join(" <- ")
}

#[cfg(test)]
mod tests;
