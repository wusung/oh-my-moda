//! 附加目錄（D-227）：行程啟動時解析符號連結一次並固定，沙箱與工作目錄判斷共用。
//!
//! 每次重新解析的話，命令換掉連結就能把任意目錄變成附加目錄。相對路徑也以啟動時的目錄為準。

use crate::link_registry;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// 一個附加目錄。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedDir {
    /// 使用者寫的位置（絕對路徑，未解析連結）。
    pub path: PathBuf,
    /// 啟動時的實際位置；當時不存在的部分照字面接上。
    pub real: PathBuf,
}

impl FixedDir {
    pub(crate) fn new(path: PathBuf) -> Self {
        let real = link_registry::resolve(&path).unwrap_or_else(|| path.clone());
        Self { path, real }
    }
}

/// 設定檔的 `permissions.additionalDirectories`；第一次呼叫時固定。
fn from_settings(cwd: &Path) -> &'static [FixedDir] {
    static DIRS: OnceLock<Vec<FixedDir>> = OnceLock::new();
    DIRS.get_or_init(|| super::block_extra_dirs().into_iter().map(|dir| FixedDir::new(cwd.join(dir))).collect())
}

/// 所有附加目錄（設定檔與 `--add-dir`）。
///
/// 載入設定後、執行任何命令前要先呼叫一次，之後的結果才不受命令影響。
pub fn additional_directories(cwd: &Path) -> Vec<FixedDir> {
    from_settings(cwd).iter().chain(crate::add_dir::fixed_dirs()).cloned().collect()
}
