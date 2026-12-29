//! 附加目錄（D-227）：行程啟動時解析符號連結一次並固定，沙箱與工作目錄判斷共用。
//!
//! 每次重新解析的話，命令換掉連結就能把任意目錄變成附加目錄。相對路徑也以啟動時的目錄為準。

use crate::link_registry;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, PoisonError, RwLock};

/// 沙箱生效時不開放寫入的附加目錄（D-237），以 [`FixedDir::path`] 記錄；沙箱關閉時是空的。
static CLOSED: RwLock<BTreeSet<PathBuf>> = RwLock::new(BTreeSet::new());

/// 一個附加目錄。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedDir {
    /// 使用者寫的文字。
    pub text: String,
    /// 使用者寫的位置（絕對路徑，未解析連結）。
    pub path: PathBuf,
    /// 啟動時的實際位置；當時不存在的部分照字面接上。
    pub real: PathBuf,
}

impl FixedDir {
    pub(crate) fn new(given: &Path, cwd: &Path) -> Self {
        let path = cwd.join(given);
        let real = link_registry::resolve(&path).unwrap_or_else(|| path.clone());
        Self { text: given.display().to_string(), path, real }
    }

    /// 可以寫入：沒有被 [`close_directories`] 排除。
    pub(super) fn is_open(&self) -> bool {
        !CLOSED.read().unwrap_or_else(PoisonError::into_inner).contains(&self.path)
    }
}

/// 設定檔的 `permissions.additionalDirectories`；第一次呼叫時固定。
fn from_settings(cwd: &Path) -> &'static [FixedDir] {
    static DIRS: OnceLock<Vec<FixedDir>> = OnceLock::new();
    DIRS.get_or_init(|| super::block_extra_dirs().iter().map(|dir| FixedDir::new(dir, cwd)).collect())
}

/// 沙箱不開放的路徑：其中的附加目錄對寫入不算工作目錄，讀取不變（REQ-073 FR-073-21）。取代先前的設定。
pub fn close_directories(paths: BTreeSet<PathBuf>) {
    *CLOSED.write().unwrap_or_else(PoisonError::into_inner) = paths;
}

/// 所有附加目錄（設定檔與 `--add-dir`）。
///
/// 載入設定後、執行任何命令前要先呼叫一次，之後的結果才不受命令影響。
pub fn additional_directories(cwd: &Path) -> Vec<FixedDir> {
    from_settings(cwd).iter().chain(crate::add_dir::fixed_dirs()).cloned().collect()
}
