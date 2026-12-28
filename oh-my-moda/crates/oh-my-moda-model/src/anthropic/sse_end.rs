//! D-109：判斷串流讀取失敗是否屬於「中斷」（REQ-168 FR-168-28）。
//!
//! 模型已送出 `stop_reason` 之後才中斷時，回應已經完整，回合照常結束。

use super::sse_error::StreamApiError;
use crate::error::{TransportError, TransportKind};

/// 連線中斷、讀取逾時、串流中的伺服器錯誤回 `true`；其他錯誤（例如憑證、請求無效）回 `false`。
pub(super) fn is_interruption(err: &anyhow::Error) -> bool {
    if let Some(e) = err.downcast_ref::<StreamApiError>() {
        return e.http_status().is_some();
    }
    let kind = err.downcast_ref::<TransportError>().map(|e| e.kind);
    matches!(kind, Some(TransportKind::Connection | TransportKind::ReadTimeout))
}

#[cfg(test)]
mod tests;
