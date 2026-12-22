//! D-106：模型請求重試的啟動設定（REQ-168 FR-168-16、23）。

/// 驗證 `CLAUDE_CODE_MAX_RETRIES`（無效值印錯誤並以非零碼結束），並登記重試提示的顯示。
pub(crate) fn apply() {
    if let Err(msg) = oh_my_moda_model::retry::max_retries_from_env() {
        eprintln!("Error: {msg}");
        std::process::exit(1);
    }
    oh_my_moda_agent::retry_notice::install();
}
