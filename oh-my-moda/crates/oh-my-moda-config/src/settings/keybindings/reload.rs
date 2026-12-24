//! keybindings 檔熱載入 (REQ-078 FR-078-06)。
//!
//! 偵測機制採 metadata 輪詢（修改時間＋檔案大小），只看單一檔案，開銷固定（回應開放問題：
//! 不用 inotify，避免平台相依）。UI 在閒置迴圈呼叫 [`KeybindingsWatcher::poll`]，
//! 變更時取得新的有效綁定與驗證報告，交給 [`super::KeyResolver::set_bindings`]。
//! 檔案不存在 → 只用預設；讀取或 JSON 失敗 → 退回預設並回報警告 (NFR-078-02)。

use super::defaults::EffectiveBindings;
use super::{load_keybindings_lenient, ValidationReport};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// 檔案狀態指紋；`None` 表示檔案不存在。
type Stamp = Option<(Option<SystemTime>, u64)>;

/// 監看單一 keybindings 檔。
#[derive(Debug, Clone)]
pub struct KeybindingsWatcher {
    path: PathBuf,
    stamp: Option<Stamp>,
}

impl KeybindingsWatcher {
    /// 建立監看器；第一次 [`poll`](Self::poll) 必定回傳載入結果。
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into(), stamp: None }
    }

    /// 監看的路徑。
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 檔案自上次載入後有變（含首次、新建、刪除）時重新載入並回傳。
    pub fn poll(&mut self) -> Option<(EffectiveBindings, ValidationReport)> {
        let now = stamp(&self.path);
        if self.stamp.as_ref() == Some(&now) {
            return None;
        }
        self.stamp = Some(now);
        Some(load_effective(&self.path))
    }
}

fn stamp(path: &Path) -> Stamp {
    fs::metadata(path).ok().map(|m| (m.modified().ok(), m.len()))
}

/// 載入並合併有效綁定。檔案不存在時只用預設、不產生警告。
pub fn load_effective(path: &Path) -> (EffectiveBindings, ValidationReport) {
    if !crate::link_registry::exists(path) {
        return (EffectiveBindings::defaults(), ValidationReport::default());
    }
    let (_file, report) = load_keybindings_lenient(path);
    (EffectiveBindings::from_report(&report), report)
}

#[cfg(test)]
mod tests;
