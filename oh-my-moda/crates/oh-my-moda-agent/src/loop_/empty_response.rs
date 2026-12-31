//! D-048：模型回應 text 與 tool_calls 都空時視為錯誤，不當成最終答案靜默結束回合。
//!
//! 錯誤由 `run`／`run_streaming` 往上傳：互動模式顯示 `Error: ...`，`-p` 模式非零結束。
//! 空回應不自動重試（lead 裁決；model 層的預設重試只處理暫時性錯誤，見 `oh_my_moda_model::retry`）。
//! 錯誤訊息帶 stop_reason 與 usage 供診斷（空回應不寫入 transcript，避免 resume 時送出空的
//! assistant 文字區塊）。

use oh_my_moda_model::error::ResponseError;
use oh_my_moda_model::traits::Generation;

/// 空回應的錯誤訊息開頭。
pub(crate) const EMPTY_RESPONSE: &str = "model returned an empty response";

/// 通過非空回應；text（去空白後）與 tool_calls 都空 → Err（附 stop_reason／usage）。
pub(crate) fn reject_empty(generation: Generation) -> Result<Generation, anyhow::Error> {
    if !generation.text.trim().is_empty() || !generation.tool_calls.is_empty() {
        return Ok(generation);
    }
    let detail = match generation.usage {
        Some(u) => format!(
            "stop_reason={}, input_tokens={}, output_tokens={}",
            u.stop_reason.map(|r| r.as_str()).unwrap_or("none"),
            u.input_tokens,
            u.output_tokens
        ),
        None => "stop_reason=none".to_string(),
    };
    Err(anyhow::Error::new(ResponseError(format!("{EMPTY_RESPONSE} ({detail})"))))
}
