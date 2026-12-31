//! D-390：哪些回合錯誤屬於 API 錯誤（`-p` 的 `result.subtype` 照 Claude Code 為 `success`）。
//! 只看錯誤型別，不比對文字。

use crate::loop_::FallbackExhausted;
use crate::InterruptedOutput;
use oh_my_moda_model::anthropic::sse_error::{MaxTokensError, StreamApiError};
use oh_my_moda_model::error::{HttpStatusError, ResponseError, TransportError};

/// 端點回錯、傳輸失敗、備援全部失敗或回應不可用。
pub fn is_api_error(err: &anyhow::Error) -> bool {
    err.downcast_ref::<HttpStatusError>().is_some()
        || err.downcast_ref::<StreamApiError>().is_some()
        || err.downcast_ref::<TransportError>().is_some()
        || err.downcast_ref::<FallbackExhausted>().is_some()
        || err.downcast_ref::<InterruptedOutput>().is_some()
        || err.downcast_ref::<MaxTokensError>().is_some()
        || err.downcast_ref::<ResponseError>().is_some()
}

#[cfg(test)]
mod tests;
