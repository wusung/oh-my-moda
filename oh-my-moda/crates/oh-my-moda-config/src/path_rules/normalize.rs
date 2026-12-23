//! 路徑正規化與規則起點（FR-298-01、FR-298-02）。只處理字串與工作目錄，不讀檔案系統。

use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// 會話的起始目錄；模型執行中切換目錄不改變（CC C13）。
static SESSION_ROOT: RwLock<Option<PathBuf>> = RwLock::new(None);

/// 以目前目錄為會話起始目錄。啟動時呼叫；`--worktree` 切換目錄後再呼叫一次。
pub fn set_session_root() {
    if let Ok(cwd) = std::env::current_dir() {
        *SESSION_ROOT.write().unwrap_or_else(|e| e.into_inner()) = Some(cwd);
    }
}

/// 相對規則與 `~/` 規則的起點。
#[derive(Debug, Clone, Default)]
pub struct Roots {
    /// 會話起始目錄：deny、ask、allow 共用。
    pub start: PathBuf,
    /// 只給 deny、ask：附加目錄（CC C9），以及切換 worktree 後的目前目錄。
    pub extra: Vec<PathBuf>,
    pub home: Option<PathBuf>,
}

impl Roots {
    /// 目前會話的起點；未登記起始目錄時（例如測試）以 `cwd` 代替。
    pub fn current(cwd: &Path, home: Option<&Path>) -> Self {
        let start = SESSION_ROOT.read().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| cwd.to_path_buf());
        let mut extra: Vec<PathBuf> = crate::add_dir::cli_dirs().to_vec();
        extra.extend(crate::block::block_extra_dirs().iter().map(|d| absolute(&d.to_string_lossy(), &start, home)));
        if cwd != start {
            extra.push(cwd.to_path_buf());
        }
        Self { start, extra, home: home.map(Path::to_path_buf) }
    }
}

/// `raw` 相對 `cwd` 的絕對路徑：展開 `~/`，處理 `.`、`..`、重複與結尾斜線。
pub fn absolute(raw: &str, cwd: &Path, home: Option<&Path>) -> PathBuf {
    crate::permission::normalize_path(raw, cwd, home)
}

/// 規則要比對的路徑。階段 A 只有要求的路徑。
/// SA-321（階段 B）在此加上 `permission::resolve::resolve_path` 的結果，並讓 allow 要求全部符合。
pub(super) fn candidates(path: &Path) -> Vec<PathBuf> {
    vec![path.to_path_buf()]
}
