//! D-060：主迴圈 `max_tokens` 解析（anthropic／moda 兩條路徑共用）。
//!
//! 優先序：`--max-tokens`（由 CLI 寫入 `OMMD_MAX_TOKENS`）> `OMMD_MAX_TOKENS`
//! > `CLAUDE_CODE_MAX_OUTPUT_TOKENS` > `default`。只採用 ≥1 的整數，無效值忽略。

/// 未設定任何覆寫時的輸出上限（對標 Claude Code 主回合預設 32000）。
pub const DEFAULT_MAX_TOKENS: u32 = 32_000;

/// 依優先序取 `max_tokens`；兩個環境變數都無效或未設時回 `default`。
pub fn resolve_max_tokens(default: u32) -> u32 {
    ["OMMD_MAX_TOKENS", "CLAUDE_CODE_MAX_OUTPUT_TOKENS"]
        .iter()
        .find_map(|name| parse_positive(std::env::var(name).ok()?.trim()))
        .unwrap_or(default)
}

fn parse_positive(raw: &str) -> Option<u32> {
    raw.parse::<u32>().ok().filter(|&n| n >= 1)
}
