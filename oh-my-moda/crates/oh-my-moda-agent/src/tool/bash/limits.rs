//! Bash 輸出上限（SA-314；REQ-294 FR-294-03）。

use oh_my_moda_config::settings::BashOutputMaxChars;

pub(super) const MAX_LENGTH_ENV: &str = "BASH_MAX_OUTPUT_LENGTH";
const DEFAULT_CHARS: usize = 30_000;
/// `BASH_MAX_OUTPUT_LENGTH` 的上限，也是所有設定中最大的讀回範圍。
pub(super) const MAX_READ_BACK: usize = 150_000;

/// 上限（字元）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CharLimits {
    /// 有效結果超過就存檔。
    pub valid: usize,
    /// 失敗結果從輸出開頭讀回的範圍。
    pub read_back: usize,
}

/// `setting` 優先；沒有設定才看環境變數，且環境變數只能調低有效結果的上限。
pub(super) fn resolve(setting: Option<BashOutputMaxChars>, env: Option<&str>) -> CharLimits {
    if let Some(chars) = setting {
        return CharLimits { valid: chars.get(), read_back: chars.get() };
    }
    let env = env.and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| *n > 0);
    let read_back = env.unwrap_or(DEFAULT_CHARS).min(MAX_READ_BACK);
    CharLimits { valid: read_back.min(DEFAULT_CHARS), read_back }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precedence_and_bounds() {
        let setting = |n: u32| serde_json::from_value(serde_json::json!(n)).ok();
        for (set, env, valid, read_back) in [
            (None, None, 30_000, 30_000),
            (None, Some("5000"), 5_000, 5_000),
            (None, Some("150000"), 30_000, 150_000),
            (None, Some("999999"), 30_000, 150_000),
            (None, Some("0"), 30_000, 30_000),
            (None, Some("many"), 30_000, 30_000),
            (setting(100_000), Some("5000"), 100_000, 100_000),
            (setting(1_000), None, 4_000, 4_000),
        ] {
            assert_eq!(resolve(set, env), CharLimits { valid, read_back }, "{env:?}");
        }
    }
}
