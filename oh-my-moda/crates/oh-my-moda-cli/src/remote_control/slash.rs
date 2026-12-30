//! 遠端可用的斜線指令（SA-047）。
//!
//! 遠端會話的工具每次都要由本機使用者核准（FR-047-07）。斜線指令不經過模型，也不經過核准，`/run`、`/skill` 會直接在本機執行程式，
//! 其他指令會改本機設定、讀本機終端或印出設定內容，因此只放行下列只顯示資訊的指令。
//! `/context` 會讀取本機最近的會話紀錄，也不放行（D-281；遠端可見的範圍由 SA-395 另定）。
//! 新增的指令預設不放行。判定表外的名稱（含頂層 `/<技能>`，D-102 起可解析為本機技能）同樣不放行，
//! 且不交給處理程式，避免遠端觸發本機技能腳本。

use oh_my_moda_agent::slash_commands::registry;

/// 依字母序。
const ALLOWED: &[&str] =
    &["/clear", "/debug", "/exit", "/help", "/mcp", "/new", "/quit", "/reset", "/skill-doctor"];

/// 只有 ALLOWED 內的指令放行；其餘（含判定表外名稱）回傳拒絕訊息。
pub(super) fn refusal(input: &str) -> Option<String> {
    let token = input.split_whitespace().next()?;
    let name = registry::find(token).map_or(token, |command| command.name);
    (!ALLOWED.contains(&name))
        .then(|| format!("{name} is not available over remote control; run it in a local ommd session."))
}

/// 清除對話的指令；回覆只有清除畫面的控制碼，對話由呼叫端換新。
pub(super) fn starts_new_conversation(input: &str) -> bool {
    matches!(input.split_whitespace().next(), Some("/clear" | "/new" | "/reset"))
}

#[cfg(test)]
mod tests;
