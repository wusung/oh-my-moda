//! 遠端可用的斜線指令（SA-047）。
//!
//! 遠端會話沒有任何工具（FR-047-05）。斜線指令不經過模型，`/run`、`/skill` 會直接在本機執行程式，
//! 其他指令會改本機設定、讀本機終端或印出設定內容，因此只放行下列只顯示資訊的指令。
//! 新增的指令預設不放行。

use oh_my_moda_agent::slash_commands::registry;

/// 依字母序。
const ALLOWED: &[&str] =
    &["/clear", "/context", "/debug", "/exit", "/help", "/mcp", "/new", "/quit", "/reset", "/skill-doctor"];

/// 不開放給遠端的指令回傳拒絕訊息；不認得的名稱交給原處理程式回報。
pub(super) fn refusal(input: &str) -> Option<String> {
    let command = registry::find(input.split_whitespace().next()?)?;
    (!ALLOWED.contains(&command.name))
        .then(|| format!("{} is not available over remote control; run it in a local ommd session.", command.name))
}

#[cfg(test)]
mod tests;
