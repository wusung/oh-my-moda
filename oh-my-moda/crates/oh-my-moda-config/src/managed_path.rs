//! managed settings 檔的位置（REQ-051 FR-051-06，D-174）。所有讀取 managed 設定的程式都用本檔。
//!
//! 系統檔存在就一律用系統檔；`OMMD_MANAGED_SETTINGS_FILE`（舊名 `OMD_MANAGED_SETTINGS_FILE`）
//! 只在系統檔不存在時採用，否則使用者設一個環境變數就能換掉組織政策。
//! 系統檔存在但讀不到或損毀時仍回傳系統檔，由讀取端 fail-closed，不改用環境變數。

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// 系統管理者部署的 managed settings 檔。
pub const SYSTEM_MANAGED_SETTINGS: &str = "/etc/oh-my-moda/managed-settings.json";
const ENV_VAR: &str = "OMMD_MANAGED_SETTINGS_FILE";

static IGNORED_ENV_WARNED: AtomicBool = AtomicBool::new(false);

/// 實際採用的 managed settings 檔；沒有設定時回 `None`。
/// 回傳的檔案不保證存在或可讀（環境變數可能指向不存在的檔）。
pub fn managed_settings_path() -> Option<PathBuf> {
    let chosen = choose(Path::new(SYSTEM_MANAGED_SETTINGS), from_env());
    if let Some(warning) = chosen.warning {
        if !IGNORED_ENV_WARNED.swap(true, Ordering::SeqCst) {
            eprintln!("warning: {warning}");
        }
    }
    chosen.path
}

/// 同 [`managed_settings_path`]，附 layer 標籤 `"managed"`。
pub(crate) fn resolve_managed_settings() -> Option<(String, PathBuf)> {
    managed_settings_path().map(|path| ("managed".to_string(), path))
}

#[derive(Debug, PartialEq)]
pub(crate) struct Chosen {
    pub(crate) path: Option<PathBuf>,
    /// 環境變數因系統檔存在而被忽略時的警告。
    pub(crate) warning: Option<String>,
}

/// 環境變數指定的檔（含舊名後備）。
pub(crate) fn from_env() -> Option<PathBuf> {
    crate::env::lookup_env(ENV_VAR).map(PathBuf::from)
}

/// 判斷規則本體；`system` 由參數傳入，測試才能不寫 `/etc`。
pub(crate) fn choose(system: &Path, from_env: Option<PathBuf>) -> Chosen {
    if is_absent(system) {
        return Chosen { path: from_env, warning: None };
    }
    let warning = from_env.filter(|p| p != system).map(|_| {
        format!("已忽略環境變數 {ENV_VAR}：系統的 managed settings 檔 {} 存在，一律以它為準", system.display())
    });
    Chosen { path: Some(system.to_path_buf()), warning }
}

/// 只有確定不存在才算不存在。權限不足、斷掉的符號連結等都算存在，
/// 後續讀取失敗即 fail-closed。
pub(crate) fn is_absent(path: &Path) -> bool {
    crate::managed_policy::snapshot_text(path).is_none()
        && matches!(path.symlink_metadata(), Err(e) if e.kind() == ErrorKind::NotFound)
}

#[cfg(test)]
mod tests;
