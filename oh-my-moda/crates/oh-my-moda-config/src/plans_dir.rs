//! `permissions.plansDirectory` 解析（D-059）：ExitPlanMode 寫入與 session 保留期清理共用，
//! 兩邊必須得到同一個目錄。

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// 未設定 plansDirectory 時的預設值。
pub const DEFAULT_PLANS_DIR: &str = "~/.moda/plans";

/// 解析 plansDirectory：
/// - 空字串＝`<HOME>/.moda/plans`；
/// - `~` 或 `~/…` 展開為 HOME（HOME 取不到時回錯，不退回 cwd 相對路徑）；
/// - 其他（絕對或相對路徑）原樣回傳，相對路徑以 cwd 為準（沿用既有語意）。
pub fn resolve_plans_dir(setting: &str) -> anyhow::Result<PathBuf> {
    let raw = if setting.is_empty() { DEFAULT_PLANS_DIR } else { setting };
    let rest = match raw.strip_prefix('~') {
        Some("") => "",
        Some(r) if r.starts_with('/') => r.trim_start_matches('/'),
        _ => return Ok(PathBuf::from(raw)),
    };
    let home = dirs::home_dir()
        .filter(|h| !h.as_os_str().is_empty())
        .ok_or_else(|| anyhow::anyhow!("cannot resolve plansDirectory {raw:?}: HOME directory not found"))?;
    Ok(if rest.is_empty() { home } else { home.join(rest) })
}

/// 計畫檔的目標可否免詢問寫入：不存在，或是只有一個名稱的一般檔（不是連結、不是硬連結）。
pub fn is_new_or_sole_file(path: &Path) -> bool {
    match std::fs::symlink_metadata(path) {
        Ok(meta) => meta.is_file() && single_link(&meta),
        Err(e) => e.kind() == ErrorKind::NotFound,
    }
}

#[cfg(unix)]
fn single_link(meta: &std::fs::Metadata) -> bool {
    std::os::unix::fs::MetadataExt::nlink(meta) == 1
}

#[cfg(not(unix))]
fn single_link(_: &std::fs::Metadata) -> bool {
    true
}
