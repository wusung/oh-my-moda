//! D-077：注入歷史時保留 user／assistant 角色。
//!
//! `Generation` 沒有角色欄位；既有協定以 text 前綴哨兵區分特殊訊息
//! （`TRUNCATION_MARKER_PREFIX` → system、`\0TOOL_CALL_ID:` → tool）。
//! 純文字（無 tool_calls）的 assistant 歷史以 [`ASSISTANT_TEXT_PREFIX`] 標記，
//! `format_messages_for_openai` 依 [`plain_role`] 送成 `role: "assistant"`，
//! 不再與 user 訊息混同（anthropic 路徑也因此不會把它併進相鄰的 user）。

use oh_my_moda_model::traits::Generation;

use super::TRUNCATION_MARKER_PREFIX;

/// 純文字 assistant 歷史的前綴哨兵（送出前剝除，不會出現在請求內容）。
pub const ASSISTANT_TEXT_PREFIX: &str = "\u{0}ommd:assistant-text\u{0} ";

/// 以 assistant 角色注入的純文字訊息。
pub fn assistant_text(text: &str) -> Generation {
    Generation {
        usage: None,
        text: format!("{ASSISTANT_TEXT_PREFIX}{text}"),
        tool_calls: Vec::new(),
    }
}

/// 無 tool_calls 訊息的角色與內容（tool 哨兵由呼叫端另行處理）。
///
/// - 截斷標記 → `system`（NFR-010-06）
/// - assistant 文字哨兵 → `assistant`
/// - `system_slot`（第一則且有 system prompt）→ `system`
/// - 其他 → `user`
pub fn plain_role(text: &str, system_slot: bool) -> (&'static str, String) {
    if let Some(rest) = text.strip_prefix(TRUNCATION_MARKER_PREFIX) {
        ("system", rest.to_string())
    } else if let Some(rest) = text.strip_prefix(ASSISTANT_TEXT_PREFIX) {
        ("assistant", rest.to_string())
    } else if system_slot {
        ("system", text.to_string())
    } else {
        ("user", text.to_string())
    }
}

#[cfg(test)]
mod tests;
