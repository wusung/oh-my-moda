//! 重試次數設定與退避計算（FR-168-16、21、22）。

use std::time::Duration;

/// 預設重試次數（不含首次請求）；官方值。
pub const DEFAULT_MAX_RETRIES: u32 = 10;
/// `CLAUDE_CODE_MAX_RETRIES` 的上限；官方值。
pub const MAX_RETRIES_CAP: u32 = 15;
/// 覆寫重試次數的環境變數。
pub const MAX_RETRIES_ENV: &str = "CLAUDE_CODE_MAX_RETRIES";
/// 529／overloaded 退避的基準延遲環境變數：預設 500 ms，合法 500～32000 ms（僅預設重試模式）。
pub const OVERLOADED_BASE_DELAY_ENV: &str = "CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS";
/// 529／overloaded 退避的最大延遲環境變數：預設 32000 ms，合法 32000～300000 ms（僅預設重試模式）。
pub const OVERLOADED_MAX_DELAY_ENV: &str = "CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS";

const BASE_DELAY: Duration = Duration::from_millis(500);
const MAX_DELAY: Duration = Duration::from_secs(32);
/// 抖動最多加上等待值的這個比例（ommd 自訂）。
const JITTER_RATIO: f64 = 0.25;

/// 529／overloaded 退避的預設基準延遲（與 BASE_DELAY 相同，由環境變數獨立覆寫）。
const DEFAULT_OVERLOADED_BASE_DELAY: Duration = Duration::from_millis(500);
/// 529／overloaded 退避的預設最大延遲（與 MAX_DELAY 相同，由環境變數獨立覆寫）。
const DEFAULT_OVERLOADED_MAX_DELAY: Duration = Duration::from_secs(32);
/// 529／overloaded 基準延遲的合法下限／上限（ms）。
const OVERLOADED_BASE_MIN_MS: u64 = 500;
const OVERLOADED_BASE_MAX_MS: u64 = 32000;
/// 529／overloaded 最大延遲的合法下限／上限（ms）。
const OVERLOADED_MAX_MIN_MS: u64 = 32000;
const OVERLOADED_MAX_MAX_MS: u64 = 300000;

/// 重試策略；測試可把 `base_delay` 設為 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// 首次失敗後最多再試幾次。
    pub max_retries: u32,
    /// 第一次重試的基準等待；之後每次加倍，32 秒封頂。（非 529/overloaded 用）
    pub base_delay: Duration,
    /// 非 529/overloaded 重試的最大等待封頂。
    pub max_delay: Duration,
    /// 529／overloaded 重試的基準等待；之後每次加倍，由 OVERLOADED_BASE_DELAY_ENV 覆寫。
    pub overloaded_base_delay: Duration,
    /// 529／overloaded 重試的最大等待封頂；由 OVERLOADED_MAX_DELAY_ENV 覆寫。
    pub overloaded_max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: DEFAULT_MAX_RETRIES,
            base_delay: BASE_DELAY,
            max_delay: MAX_DELAY,
            overloaded_base_delay: DEFAULT_OVERLOADED_BASE_DELAY,
            overloaded_max_delay: DEFAULT_OVERLOADED_MAX_DELAY,
        }
    }
}

impl RetryPolicy {
    /// 預設值，次數可由 `CLAUDE_CODE_MAX_RETRIES` 覆寫。無效值由 CLI 啟動時報錯
    /// （[`max_retries_from_env`]）；其他嵌入端在此採預設次數。
    pub fn from_env() -> Self {
        Self {
            max_retries: max_retries_from_env().unwrap_or(DEFAULT_MAX_RETRIES),
            base_delay: BASE_DELAY,
            max_delay: MAX_DELAY,
            overloaded_base_delay: overloaded_delay_from_env(
                OVERLOADED_BASE_DELAY_ENV,
                DEFAULT_OVERLOADED_BASE_DELAY,
                OVERLOADED_BASE_MIN_MS,
                OVERLOADED_BASE_MAX_MS,
            ),
            overloaded_max_delay: overloaded_delay_from_env(
                OVERLOADED_MAX_DELAY_ENV,
                DEFAULT_OVERLOADED_MAX_DELAY,
                OVERLOADED_MAX_MIN_MS,
                OVERLOADED_MAX_MAX_MS,
            ),
        }
    }

    /// 第 `attempt` 次重試（1 起算）的等待：`max(Retry-After, 基準)` 加 0～25% 抖動。
    /// `overloaded` 為 true 時使用 529／overloaded 專用的基準與上限（OVERLOADED_*_ENV）；
    /// 否則使用預設的 `base_delay`／`max_delay`。抖動、次數與 `Retry-After` 規則不變。
    pub(super) fn delay(
        &self,
        attempt: u32,
        retry_after_secs: Option<u64>,
        jitter: f64,
        overloaded: bool,
    ) -> Duration {
        let (base, max_delay) = if overloaded {
            (self.overloaded_base_delay, self.overloaded_max_delay)
        } else {
            (self.base_delay, self.max_delay)
        };
        let factor = 1u32 << attempt.saturating_sub(1).min(16);
        let base = base.saturating_mul(factor).min(max_delay);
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

/// 讀 529／overloaded 退避的環境變數（毫秒）。未設定回預設值；數字但超出合法範圍、或非純數字，
/// 視為未設定並回傳含變數名、實際值、合法範圍的警告訊息（不截斷、不 panic）。
fn overloaded_delay_from_env(env: &str, default: Duration, min_ms: u64, max_ms: u64) -> Duration {
    match std::env::var_os(env) {
        Some(raw) => match parse_overloaded_delay_ms(&raw.to_string_lossy(), min_ms, max_ms) {
            Ok(ms) => Duration::from_millis(ms),
            Err(msg) => {
                eprintln!(
                    "warning: invalid {env} value {:?}: {msg}; expected {min_ms}～{max_ms} ms; using default {:?}",
                    raw, default
                );
                default
            }
        },
        None => default,
    }
}

/// 解析 529／overloaded 退避毫秒數：純數字且落在 [min_ms, max_ms] 內才合法；否則回錯誤。
fn parse_overloaded_delay_ms(raw: &str, min_ms: u64, max_ms: u64) -> Result<u64, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err(format!("{raw:?} is empty"));
    }
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{raw:?} is not a non-negative integer"));
    }
    let ms = value
        .parse::<u64>()
        .map_err(|_| format!("{raw:?} exceeds u64 range"))?;
    if ms < min_ms || ms > max_ms {
        return Err(format!("{ms} ms outside allowed range {min_ms}～{max_ms} ms"));
    }
    Ok(ms)
}

#[cfg(test)]
mod tests;
