//! 模型請求自訂標頭的啟動設定（REQ-303 FR-303-01、02；SA-332）。

use oh_my_moda_config::env::{legacy_names, lookup_env};

const NAME: &str = "OMMD_CUSTOM_HEADERS";

/// 讀取 `OMMD_CUSTOM_HEADERS`（未設時用 `ANTHROPIC_CUSTOM_HEADERS`）並交給模型 client。
/// 內容無效時不在這裡結束：不呼叫模型的指令不受影響，送出模型請求前才報錯。
pub(crate) fn apply() {
    let Some(text) = lookup_env(NAME) else { return };
    let has_new_name = std::env::var(NAME).is_ok_and(|v| !v.is_empty());
    let legacy = legacy_names(NAME).first().copied();
    let used = legacy.filter(|_| !has_new_name).unwrap_or(NAME);
    for line in oh_my_moda_model::custom_headers::install(used, &text) {
        oh_my_moda_config::debug::log("model", format!("{used}: line {line} ignored, it has no colon"));
    }
}
