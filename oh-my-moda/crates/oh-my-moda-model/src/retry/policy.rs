//! 重試次數設定與退避計算（FR-168-16、21、22）。

use std::time::Duration;

/// 預設重試次數（不含首次請求）；官方值。
pub const DEFAULT_MAX_RETRIES: u32 = 10;
/// `CLAUDE_CODE_MAX_RETRIES` 的上限；官方值。
pub const MAX_RETRIES_CAP: u32 = 15;
/// 覆寫重試次數的環境變數。
pub const MAX_RETRIES_ENV: &str = "CLAUDE_CODE_MAX_RETRIES";

const BASE_DELAY: Duration = Duration::from_millis(500);
const MAX_DELAY: Duration = Duration::from_secs(32);
/// 抖動最多加上等待值的這個比例（ommd 自訂）。
const JITTER_RATIO: f64 = 0.25;

/// 重試策略；測試可把 `base_delay` 設為 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// 首次失敗後最多再試幾次。
    pub max_retries: u32,
    /// 第一次重試的基準等待；之後每次加倍，32 秒封頂。
    pub base_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self { max_retries: DEFAULT_MAX_RETRIES, base_delay: BASE_DELAY }
    }
}

impl RetryPolicy {
    /// 預設值，次數可由 `CLAUDE_CODE_MAX_RETRIES` 覆寫。無效值由 CLI 啟動時報錯
    /// （[`max_retries_from_env`]）；其他嵌入端在此採預設次數。
    pub fn from_env() -> Self {
        Self {
            max_retries: max_retries_from_env().unwrap_or(DEFAULT_MAX_RETRIES),
            ..Self::default()
        }
    }

    /// 第 `attempt` 次重試（1 起算）的等待：`max(Retry-After, 基準)` 加 0～25% 抖動。
    pub(super) fn delay(&self, attempt: u32, retry_after_secs: Option<u64>, jitter: f64) -> Duration {
        let factor = 1u32 << attempt.saturating_sub(1).min(16);
        let base = self.base_delay.saturating_mul(factor).min(MAX_DELAY);
        let floor = base.max(Duration::from_secs(retry_after_secs.unwrap_or(0)));
        floor + floor.mul_f64(JITTER_RATIO * jitter.clamp(0.0, 1.0))
    }
}

/// 讀 `CLAUDE_CODE_MAX_RETRIES`；未設定或空字串回預設值，無效值回錯誤訊息。
pub fn max_retries_from_env() -> Result<u32, String> {
    match std::env::var_os(MAX_RETRIES_ENV) {
        Some(raw) => parse_max_retries(&raw.to_string_lossy()),
        None => Ok(DEFAULT_MAX_RETRIES),
    }
}

/// 解析重試次數：正整數，大於 15 以 15 計；其他值回含變數名、實際值與合法範圍的訊息。
pub fn parse_max_retries(raw: &str) -> Result<u32, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Ok(DEFAULT_MAX_RETRIES);
    }
    let digits = value.bytes().all(|b| b.is_ascii_digit());
    if !digits || value.bytes().all(|b| b == b'0') {
        return Err(format!(
            "invalid {MAX_RETRIES_ENV} value {raw:?}: expected a positive integer (1 or more; values above {MAX_RETRIES_CAP} are treated as {MAX_RETRIES_CAP})"
        ));
    }
    // 全為數字仍解析失敗＝超出 u32，同樣以上限計。
    Ok(value.parse::<u32>().unwrap_or(u32::MAX).min(MAX_RETRIES_CAP))
}

#[cfg(test)]
mod tests;
