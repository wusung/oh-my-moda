//! 路徑正規化（只處理字串）與規則起點（FR-298-01、FR-298-02、FR-298-07）。

use std::path::{Component, Path, PathBuf};
use std::sync::RwLock;

use super::links::real;

/// 會話的起始目錄與啟動時經過的連結路徑；模型執行中切換目錄不改變（CC C13）。
static SESSION_ROOT: RwLock<Option<(PathBuf, Option<PathBuf>)>> = RwLock::new(None);

/// 以目前目錄為會話起始目錄。啟動時呼叫；`--worktree` 切換目錄後再呼叫一次。
pub fn set_session_root() {
    if let Ok(cwd) = std::env::current_dir() {
        let link = std::env::var_os("PWD").and_then(|pwd| linked_start(Path::new(&pwd), &cwd));
        *SESSION_ROOT.write().unwrap_or_else(|e| e.into_inner()) = Some((cwd, link));
    }
}

/// 從連結目錄啟動時，`current_dir` 只有實際位置，經過的連結要從 shell 的 `PWD` 得知。
/// `PWD` 可能過期，實際位置與 `cwd` 相同才採用。
fn linked_start(pwd: &Path, cwd: &Path) -> Option<PathBuf> {
    let plain = pwd.is_absolute() && !pwd.components().any(|c| c == Component::ParentDir);
    let pwd: PathBuf = pwd.components().collect();
    (plain && pwd != cwd && real(&pwd)? == real(cwd)?).then_some(pwd)
}

/// 相對規則與 `~/` 規則的起點。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Roots {
    /// 會話起始目錄：deny、ask、allow 共用。
    pub start: PathBuf,
    /// 啟動時經過的連結路徑（與 `start` 是同一個目錄）。
    pub start_link: Option<PathBuf>,
    /// 只給 deny、ask：附加目錄（CC C9），以及切換 worktree 後的目前目錄。
    pub extra: Vec<PathBuf>,
    pub home: Option<PathBuf>,
}

impl Roots {
    /// 目前會話的起點；未登記起始目錄時（例如測試）以 `cwd` 代替。
    pub fn current(cwd: &Path, home: Option<&Path>) -> Self {
        let session = SESSION_ROOT.read().unwrap_or_else(|e| e.into_inner()).clone();
        let (start, start_link) = session.unwrap_or_else(|| (cwd.to_path_buf(), None));
        let mut extra: Vec<PathBuf> = crate::add_dir::cli_dirs().to_vec();
        extra.extend(crate::block::block_extra_dirs().iter().map(|d| absolute(&d.to_string_lossy(), &start, home)));
        if cwd != start {
            extra.push(cwd.to_path_buf());
        }
        Self { start, start_link, extra, home: home.map(Path::to_path_buf) }
    }

    /// 比對用的各種起點：原樣、啟動時的連結路徑、連結展開後的實際位置。只解析起點，不解析規則內的目錄。
    pub(super) fn views(&self) -> Vec<Self> {
        let follow = |p: &PathBuf| real(p).unwrap_or_else(|| p.clone());
        let mut views = vec![Self { start_link: None, ..self.clone() }];
        let actual = Self {
            start: follow(&self.start),
            start_link: None,
            extra: self.extra.iter().map(follow).collect(),
            home: self.home.as_ref().map(follow),
        };
        if actual != views[0] {
            views.push(actual);
        }
        views.extend(self.start_link.iter().map(|link| Self { start: link.clone(), ..Self::default() }));
        views
    }
}

/// `raw` 相對 `cwd` 的絕對路徑：展開 `~/`，處理 `.`、`..`、重複與結尾斜線。
pub fn absolute(raw: &str, cwd: &Path, home: Option<&Path>) -> PathBuf {
    crate::permission::normalize_path(raw, cwd, home)
}

#[cfg(all(test, unix))]
mod tests;
