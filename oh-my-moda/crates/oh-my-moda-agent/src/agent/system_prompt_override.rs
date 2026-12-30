//! FR-030-01／02：`--system-prompt[-file]` 取代系統提示邏輯。
//!
//! 取代時，CLAUDE.md、技能清單、環境資訊（不查 git）、MCP 說明與輸出風格
//! 改放第一則使用者訊息（`SystemPromptParts.reminder`），不進入 system。

use crate::Agent;

/// `--system-prompt[-file]` 取代：回傳取代後的 `SystemPromptParts`。
/// 取代文字優先於 `--agent` 與 `session_prompt`（caller 在 `replacement_prompt` 之前呼叫）。
pub(super) fn parts(agent: &Agent, text: &str, skill_listing: Option<String>) -> crate::agent::system_prompt_parts::SystemPromptParts {
    let mut before: Vec<String> = Vec::new();
    let mut after: Vec<String> = Vec::new();
    let mut reminder: Vec<String> = Vec::new();
    if !text.trim().is_empty() {
        before.push(text.to_string());
    }
    if agent.bare {
        // 裸模式：reminder 是空清單，不放 CLAUDE.md、技能清單與環境資訊。
    } else {
        // 非裸模式：CLAUDE.md 與動態段落進 reminder。
        reminder.extend(skill_listing);
        if agent.mcp.is_some() {
            reminder.push(crate::tool::mcp::SECTION_SLOT.to_string());
        }
        let env_block = crate::environment_injection::render(
            &crate::environment_injection::capture_environment_no_git(),
        );
        if !env_block.is_empty() {
            reminder.push(env_block);
        }
        reminder.extend(agent.output_style_system_part());
    }
    if let Some(append_text) = &agent.system_prompt_append {
        after.push(append_text.clone());
    }
    crate::agent::system_prompt_parts::SystemPromptParts {
        before,
        after,
        reminder: Some(reminder),
    }
}
