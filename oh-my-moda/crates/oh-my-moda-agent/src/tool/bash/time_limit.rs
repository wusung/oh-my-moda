//! 背景命令時限解析（FR-191-04、05；lead 裁決 5）。
//!
//! 時限分級（只針對背景命令，前景時限維持 `OMMD_BASH_TIMEOUT_SECS` 不變）：
//! - 互動會話：不設時限（`limit_ms = None`）。
//! - 純文字 `-p`（無人值守）：預設 10 分鐘（600_000 ms）。
//! - 其他無人值守（CI、SDK 等）：預設 30 分鐘（1_800_000 ms）。
//! - `timeout` 參數（毫秒）可覆蓋，上限 2 小時（7_200_000 ms），超過時截到上限並 debug log。
//! - `BASH_DEFAULT_TIMEOUT_MS`：只能調高，低於預設不生效，無法解析時忽略並 debug log。
//! - `BASH_MAX_TIMEOUT_MS`：調高上限；`BASH_DEFAULT_TIMEOUT_MS` 超過上限亦同步推高上限。

use std::time::Duration;

/// 純文字 `-p` 預設時限：10 分鐘（毫秒）。
const DEFAULT_TEXT_TIMEOUT_MS: u64 = 600_000;
/// 一般無人值守預設時限：30 分鐘（毫秒）。
const DEFAULT_UNATTENDED_TIMEOUT_MS: u64 = 1_800_000;
/// 時限上限：2 小時（毫秒）。
const MAX_TIMEOUT_MS: u64 = 7_200_000;

/// 背景時限的解析結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackgroundTimeLimit {
    /// 時限；`None` 表示不設時限（互動會話）。
    pub limit_ms: Option<u64>,
    /// 使用者是否明確傳入了 `timeout` 參數。
    pub explicit: bool,
}

impl BackgroundTimeLimit {
    /// 以 `Duration` 形式回傳時限；`None` 時不設時限。
    pub fn as_duration(&self) -> Option<Duration> {
        self.limit_ms.map(Duration::from_millis)
    }
}

/// 解析背景命令的時限（讀取程序環境變數）。
pub fn resolve(unattended: bool, text_prompt: bool, timeout_ms: Option<u64>) -> BackgroundTimeLimit {
    resolve_with_env(
        unattended,
        text_prompt,
        timeout_ms,
        std::env::var("BASH_DEFAULT_TIMEOUT_MS").ok(),
        std::env::var("BASH_MAX_TIMEOUT_MS").ok(),
    )
}

/// 可注入環境變數的時限解析（供測試使用，不污染 process env）。
pub(super) fn resolve_with_env(
    unattended: bool,
    text_prompt: bool,
    timeout_ms: Option<u64>,
    default_env: Option<String>,
    max_env: Option<String>,
) -> BackgroundTimeLimit {
    // 互動會話：不設時限（explicit 恆為 false）。
    if !unattended {
        return BackgroundTimeLimit { limit_ms: None, explicit: false };
    }

    let mut default_ms = if text_prompt {
        DEFAULT_TEXT_TIMEOUT_MS
    } else {
        DEFAULT_UNATTENDED_TIMEOUT_MS
    };
    let mut max_ms = MAX_TIMEOUT_MS;

    // BASH_DEFAULT_TIMEOUT_MS：只能調高；無法解析時忽略並 debug log。
    if let Some(v) = parse_u64(&default_env) {
        if v > default_ms {
            default_ms = v;
        }
        if v > max_ms {
            max_ms = v;
        }
    } else if let Some(raw) = &default_env {
        tracing::debug!(
            "invalid BASH_DEFAULT_TIMEOUT_MS=\"{raw}\"; ignoring and keeping default {default_ms}ms"
        );
    }

    // BASH_MAX_TIMEOUT_MS：調高上限；無法解析時忽略並 debug log。
    if let Some(v) = parse_u64(&max_env) {
        if v > max_ms {
            max_ms = v;
        }
    } else if let Some(raw) = &max_env {
        tracing::debug!(
            "invalid BASH_MAX_TIMEOUT_MS=\"{raw}\"; ignoring and keeping max {max_ms}ms"
        );
    }

    let limit_ms = match timeout_ms {
        // 使用者明確給了 timeout：上限截斷，超過時截到上限並 debug log。
        Some(t) if t > 0 => {
            let limited = t.min(max_ms);
            if t > max_ms {
                tracing::debug!(
                    "background timeout {t}ms exceeds max {max_ms}ms; clamped to {max_ms}ms"
                );
            }
            Some(limited)
        }
        // timeout = 0 或不合理：視為未給，用預設。
        _ => Some(default_ms),
    };

    BackgroundTimeLimit {
        limit_ms,
        explicit: timeout_ms.filter(|t| *t > 0).is_some(),
    }
}

fn parse_u64(raw: &Option<String>) -> Option<u64> {
    raw.as_deref().and_then(|s| s.trim().parse::<u64>().ok()).filter(|n| *n > 0)
}

#[cfg(test)]
mod tests;
