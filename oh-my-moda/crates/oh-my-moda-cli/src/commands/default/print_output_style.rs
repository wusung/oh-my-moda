//! REQ-075 FR-075-07：`--print` 路徑在送模型前本地處理 `/output-style`（對標 Claude Code）。
//! 非互動模式只接受內建風格：列表與解析都以 `OutputStyleSet::builtin_only()`；自訂風格回報
//! 明確錯誤並以 rc=1 結束。解析與寫檔重用 `oh_my_moda_agent::slash_commands::output_style`。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::output_style;
use oh_my_moda_config::output_style::{DEFAULT_STYLE, OutputStyleSet};

/// prompt 去頭尾空白後為 `/output-style` 或 `/output-style <風格>` 時回傳參數（無參數為 `Some(None)`）。
fn parse(prompt: &str) -> Option<Option<&str>> {
    let rest = prompt.trim().strip_prefix("/output-style")?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(rest.split_whitespace().next())
}

/// prompt 為 `/output-style` 指令時在本地處理（不送模型）；否則回傳 `None`。
/// REQ-075 FR-075-07：非互動 `-p` 模式只列出與接受內建風格。無參數：列出內建風格。
/// 已知內建風格：寫入 `.claude/settings.local.json` 並確認。自訂風格或未知風格：`Err`。
/// 回傳（文字, 是否寫入失敗）。參數錯誤不算失敗（REQ-296：結束碼 0）；寫不進設定檔才算（D-410）。
pub(super) fn answer(prompt: &str, agent: &Agent) -> Option<(String, bool)> {
    let Some(requested) = parse(prompt)? else {
        let current = agent.settings.output_style.as_deref().unwrap_or(DEFAULT_STYLE);
        return Some((output_style::list_output_styles(&OutputStyleSet::builtin_only(), current), false));
    };
    let builtin = OutputStyleSet::builtin_only();
    let name = match output_style::resolve_output_style(&builtin, requested) {
        Ok(name) => name,
        Err(builtin_err) => match agent.output_styles.find(requested) {
            Some(style) => {
                let reason = format!(
                    "Output style '{}' is a custom style. Only built-in styles can be selected in non-interactive mode. Run /output-style to list them.",
                    style.name
                );
                return Some((reason, false));
            }
            None => return Some((builtin_err, false)),
        },
    };
    Some(match output_style::write_output_style_local_settings(&name) {
        Ok(_) => (format!("Output style set to {name}. Saved to .claude/settings.local.json.\n"), false),
        Err(e) => (format!("failed to persist output style to .claude/settings.local.json: {e}"), true),
    })
}
