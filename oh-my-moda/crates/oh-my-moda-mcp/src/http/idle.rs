//! 閒置上限（REQ-319 FR-319-09）：等待回應標頭、以及每一段回應內容的等待都受限。
//! 收到任何資料就重新計時；超過上限回傳 [`Stall::Idle`]，不是傳輸錯誤。

use std::future::Future;
use std::time::Duration;

/// 等待失敗的原因：閒置上限到時，或 HTTP 層錯誤。
pub(super) enum Stall {
    /// 超過的上限（閒置，或伺服器設定的 `timeout`）。
    Idle(Duration),
    Http(reqwest::Error),
}

/// 在 `idle` 內等待 `fut`；`None` 表示停用。
pub(super) async fn within_idle<T>(
    idle: Option<Duration>,
    fut: impl Future<Output = Result<T, reqwest::Error>>,
) -> Result<T, Stall> {
    match idle {
        None => fut.await.map_err(Stall::Http),
        Some(limit) => match tokio::time::timeout(limit, fut).await {
            Ok(result) => result.map_err(Stall::Http),
            Err(_) => Err(Stall::Idle(limit)),
        },
    }
}
