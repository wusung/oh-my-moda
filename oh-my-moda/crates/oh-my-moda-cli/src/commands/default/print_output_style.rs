//! REQ-075 FR-075-07：`--print` 路徑在送模型前本地處理 `/output-style`（對標 Claude Code）。
//! 解析與寫檔重用 `oh_my_moda_agent::slash_commands::output_style`，與互動路徑同一套規則。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::output_style;
use oh_my_moda_config::output_style::DEFAULT_STYLE;

/// prompt 去頭尾空白後為 `/output-style` 或 `/output-style <風格>` 時回傳參數（無參數為 `Some(None)`）。
fn parse(prompt: &str) -> Option<Option<&str>> {
    let rest = prompt.trim().strip_prefix("/output-style")?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(rest.split_whitespace().next())
}

/// prompt 為 `/output-style` 指令時在本地處理（不送模型）；否則回傳 `None`。
/// 無參數：列出風格。已知風格：寫入 `.claude/settings.local.json` 並確認。未知風格或寫檔失敗：`Err`。
pub(super) fn answer(prompt: &str, agent: &Agent) -> Option<Result<String, String>> {
    let Some(requested) = parse(prompt)? else {
        let current = agent.settings.output_style.as_deref().unwrap_or(DEFAULT_STYLE);
        return Some(Ok(output_style::list_output_styles(&agent.output_styles, current)));
    };
    Some(output_style::resolve_output_style(&agent.output_styles, requested).and_then(|name| {
        output_style::write_output_style_local_settings(&name)
            .map(|_| format!("Output style set to {name}. Saved to .claude/settings.local.json.\n"))
            .map_err(|e| format!("failed to persist output style to .claude/settings.local.json: {e}"))
    }))
}
