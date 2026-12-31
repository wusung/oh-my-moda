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

fn read_timeout_error(message: String, header_timeout: Option<Duration>) -> anyhow::Error {
    anyhow::Error::new(TransportError { kind: TransportKind::ReadTimeout, message, header_timeout })
}

/// 超過 `API_TIMEOUT_MS` 的訊息。
fn limit_message(host: &str, what: &str, limit: Duration) -> String {
    let ms = limit.as_millis();
    format!(
        "request to {host} failed: read timeout, no {what} within {ms}ms; \
         if the API is slow to answer, or a proxy or gateway holds responses, set {API_TIMEOUT_ENV} above {ms}"
    )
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
                .map_err(|_| read_timeout_error(limit_message(host, "response headers", limit), Some(limit)))?,
            Some(ApiTimeout::Unlimited) | None => request.send().await,
        };
        sent.map_err(|e| self.describe_request(host, &e))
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
                read_timeout_error(format!("{action} {host} failed: read timeout, no data for {secs}s ({READ_TIMEOUT_ENV})"), None)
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
            Err(_) => Err(read_timeout_error(limit_message(host, "complete response", limit), None)),
        }
    }
}

#[cfg(test)]
mod tests;
