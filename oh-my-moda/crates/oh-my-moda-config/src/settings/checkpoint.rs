use serde::Deserialize;

/// Checkpointing/rewind 設定區段（REQ-074 / FR-074-01～08）。
///
/// 定義檢查點功能的各項參數：是否啟用、每會話上限、快照清理週期。
/// 所有欄位皆可選、缺省為安全預設。
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct CheckpointSettings {
    /// 是否啟用檢查點（預設 false）。
    #[serde(default)]
    pub enabled: bool,
    /// 每會話最多保留的檢查點數（預設 100；超限捨棄最舊，保留每檔首份快照，FR-074-06）。
    #[serde(default = "default_max_checkpoints")]
    pub max_checkpoints: usize,
    /// 快照清理週期（天；預設 30 天，對應 cleanupPeriodDays，NFR-074-02）。
    #[serde(default = "default_cleanup_days")]
    pub cleanup_period_days: u64,
}

fn default_max_checkpoints() -> usize {
    100
}

fn default_cleanup_days() -> u64 {
    30
}

impl Default for CheckpointSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            max_checkpoints: default_max_checkpoints(),
            cleanup_period_days: default_cleanup_days(),
        }
    }
}

#[cfg(test)]
mod tests;
