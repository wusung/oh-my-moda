//! `ommd context [all]` — context window usage visualization (REQ-080).
//!
//! CLI 入口僅做引數分派與輸出；計算與渲染邏輯（含測試）皆在 agent crate
//! 的 `context_command` 模組，與 slash `/context` 共用單一實作，避免重複。

use oh_my_moda_agent::context_command::handle_context_command;

/// `ommd context [all]` 進入點。本地 token 計算，不發 API 請求（NFR-080-01）。
/// CLI 路徑沒有 agent，視窗用假設值（端點尚未回報時 128,000）。
pub(crate) async fn run(mode: String, bare: bool) {
    match handle_context_command(mode == "all", bare).await {
        Ok(Some(out)) => print!("{out}"),
        Ok(None) => eprintln!("context: 無可用的會話資料"),
        Err(e) => eprintln!("context: {e}"),
    }
}
