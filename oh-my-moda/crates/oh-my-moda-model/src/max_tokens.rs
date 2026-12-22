//! D-060：`max_tokens` 解析（anthropic／moda 兩條路徑共用）。
//!
//! 主迴圈（[`resolve_max_tokens`]）：
//! 1. 使用者明確設定時照設定、不夾：`--max-tokens`（由 CLI 寫入 `OMMD_MAX_TOKENS`）
//!    > `OMMD_MAX_TOKENS` > `CLAUDE_CODE_MAX_OUTPUT_TOKENS`；只採用 ≥1 的整數，無效值忽略。
//! 2. 沒有設定時取模型清單的輸出上限（不超過 context）；清單沒有輸出上限就取
//!    [`DEFAULT_MAX_TOKENS`]，有 context 時再取 `min(32000, context/2)`，保留一半給輸入。
//!
//! 固定預設（[`fixed_default_max_tokens`]，critique 用，恢復 rc.11 行為）：
//! 只認 `OMMD_MAX_TOKENS`，否則用呼叫端給的預設；不讀 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`、不套用清單。

use crate::model_limits::{ModelLimits, limits_for};
use reqwest::Client;

/// 未設定任何覆寫、模型清單也沒有輸出上限時的 `max_tokens`（對標 Claude Code 主回合預設 32000）。
pub const DEFAULT_MAX_TOKENS: u32 = 32_000;

/// 使用者明確設定的上限（`OMMD_MAX_TOKENS` > `CLAUDE_CODE_MAX_OUTPUT_TOKENS`）；都沒有回 `None`。
pub fn explicit_max_tokens() -> Option<u32> {
    ["OMMD_MAX_TOKENS", "CLAUDE_CODE_MAX_OUTPUT_TOKENS"]
        .iter()
        .find_map(|name| env_positive(name))
}

/// 固定預設：只認 `OMMD_MAX_TOKENS`（含 `--max-tokens`），否則 `default`。
pub fn fixed_default_max_tokens(default: u32) -> u32 {
    env_positive("OMMD_MAX_TOKENS").unwrap_or(default)
}

/// 沒有明確設定時的預設，一律不超過 context：
/// - 清單有輸出上限：取該值（有 context 時 `min(該值, context)`；驗收 1b：8192／context 16000 → 8192）；
/// - 清單沒有輸出上限：取 32000，有 context 時 `min(32000, context/2)`，保留一半給輸入（1c：8000 → 4000）。
pub fn default_from_limits(limits: ModelLimits) -> u32 {
    match (limits.max_output_tokens, limits.context_window) {
        (Some(out), Some(context)) => out.min(context),
        (Some(out), None) => out,
        (None, Some(context)) => DEFAULT_MAX_TOKENS.min((context / 2).max(1)),
        (None, None) => DEFAULT_MAX_TOKENS,
    }
}

/// 主迴圈的 `max_tokens`：有明確設定就照設定（不抓清單）；否則依 `endpoint` 模型清單上 `model` 的上限。
pub async fn resolve_max_tokens(
    client: &Client,
    endpoint: &str,
    api_key: Option<&str>,
    model: &str,
) -> u32 {
    if let Some(n) = explicit_max_tokens() {
        return n;
    }
    default_from_limits(limits_for(client, endpoint, api_key, model).await)
}

fn env_positive(name: &str) -> Option<u32> {
    std::env::var(name)
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|&n| n >= 1)
}

#[cfg(test)]
mod tests;
