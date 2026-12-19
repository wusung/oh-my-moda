//! 檢查點設定區段（REQ-074）：`checkpoint.enabled`、`checkpoint.max_checkpoints`、
//! `checkpoint.cleanup_period_days`。

use serde::Deserialize;

/// 檢查點行為設定。
#[derive(Debug, Deserialize, Clone, Default)]
pub struct CheckpointSettings {
    /// 是否啟用檢查點建立與還原。
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// 每會話檢查點上限（FR-074-06；超限回收最舊，首份快照保留）。
    #[serde(default = "default_max_checkpoints")]
    pub max_checkpoints: u64,
    /// 快照保留天數，過期清理（NFR-074-02）。
    #[serde(default = "default_cleanup_period_days")]
    pub cleanup_period_days: u64,
}

fn default_enabled() -> bool {
    true
}

fn default_max_checkpoints() -> u64 {
    100
}

fn default_cleanup_period_days() -> u64 {
    30
}
