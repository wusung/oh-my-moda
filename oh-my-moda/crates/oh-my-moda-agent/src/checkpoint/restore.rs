//! 把追蹤中的檔案換回某個檢查點的版本。
//!
//! 寫入與刪除都相對於逐層開啟、不跟隨連結的目錄 fd：檢查之後才換掉上層目錄，也不會寫到別處。

use super::{Checkpoints, Skip, Version, capture, store};
use std::fmt;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix::apply;
#[cfg(not(unix))]
mod portable;
#[cfg(not(unix))]
use portable::apply;

/// 一個要換回的檔案；`to` 是 `File` 或 `Absent`。
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub path: PathBuf,
    pub to: Version,
}

#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub changes: Vec<Change>,
    pub skipped: Vec<(PathBuf, Skip)>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Restored {
    pub written: usize,
    pub skipped: Vec<(PathBuf, Skip)>,
    pub failed: Vec<(PathBuf, String)>,
}

/// 快照不齊：一個檔案都不還原。
#[derive(Debug, PartialEq, Eq)]
pub struct RestoreError {
    pub missing: usize,
}

impl fmt::Display for RestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No files were restored: {} file(s) failed (backup missing)", self.missing)
    }
}

impl std::error::Error for RestoreError {}

/// 單一檔案的結果。
enum Outcome {
    Done,
    Skip(Skip),
    Failed(String),
}

impl Checkpoints {
    /// 與目前內容、權限都相同的檔案不列入。檢查點不存在時為 `None`。
    pub fn plan(&self, id: Uuid) -> Option<Plan> {
        let at = self.manifest.points.iter().position(|p| p.id == id)?;
        let mut plan = Plan::default();
        for path in self.manifest.first.keys() {
            match self.recorded(at, path)? {
                Version::Skipped(reason) => plan.skipped.push((path.clone(), *reason)),
                to if current(path).as_ref() == Some(to) => {}
                to => plan.changes.push(Change { path: path.clone(), to: to.clone() }),
            }
        }
        Some(plan)
    }

    /// 這個檢查點到下一個（或目前）之間改變過的檔案。
    pub fn changed_between(&self, id: Uuid) -> Option<Vec<PathBuf>> {
        let at = self.manifest.points.iter().position(|p| p.id == id)?;
        let last = at + 1 == self.manifest.points.len();
        let changed = self.manifest.first.keys().filter(|path| {
            let after = if last { current(path) } else { self.recorded(at + 1, path).cloned() };
            self.recorded(at, path) != after.as_ref()
        });
        Some(changed.cloned().collect())
    }

    /// 第 `at` 個檢查點時的版本；當時還沒追蹤的用第一版。
    fn recorded(&self, at: usize, path: &Path) -> Option<&Version> {
        self.manifest.points.get(at)?.files.get(path).or_else(|| self.manifest.first.get(path))
    }

    /// 快照有一份不在或內容不符時，什麼都不改。單一檔案失敗時繼續處理其他檔案。
    pub fn restore(&self, plan: &Plan) -> Result<Restored, RestoreError> {
        self.restore_with(plan, |_| {})
    }

    /// `checked` 在檢查目標之後、寫入之前呼叫，供測試插入變動。
    #[doc(hidden)]
    pub fn restore_with(&self, plan: &Plan, mut checked: impl FnMut(&Path)) -> Result<Restored, RestoreError> {
        let missing = plan.changes.iter().filter(|c| self.content(&c.to).is_none() && matches!(c.to, Version::File { .. })).count();
        if missing > 0 {
            return Err(RestoreError { missing });
        }
        let mut out = Restored { skipped: plan.skipped.clone(), ..Restored::default() };
        for Change { path, to } in &plan.changes {
            let outcome = match to {
                Version::File { mode, parent, .. } => match self.content(to) {
                    Some(bytes) => apply(path, parent, Some((&bytes, *mode)), &mut checked),
                    None => Outcome::Failed("backup missing".into()),
                },
                Version::Absent { parent } => apply(path, parent, None, &mut checked),
                Version::Skipped(reason) => Outcome::Skip(*reason),
            };
            match outcome {
                Outcome::Done => out.written += 1,
                Outcome::Skip(reason) => out.skipped.push((path.clone(), reason)),
                Outcome::Failed(reason) => out.failed.push((path.clone(), reason)),
            }
        }
        Ok(out)
    }

    /// 快照內容；不在或雜湊不符時為 `None`。
    fn content(&self, version: &Version) -> Option<Vec<u8>> {
        let Version::File { hash, .. } = version else { return None };
        store::get(&self.dir, hash)
    }
}

/// 目前的版本（不保存內容）。
fn current(path: &Path) -> Option<Version> {
    capture::capture(path, |_, _| Ok(())).ok()
}

/// 把 `src` 的快照帶到分支會話的 `dst`。快照檔不會被改寫，所以先試硬連結；清單最後寫。
pub fn copy_to(src: &Path, dst: &Path) -> std::io::Result<()> {
    let manifest = store::load(src);
    if manifest.points.is_empty() {
        return Ok(());
    }
    store::prepare(dst)?;
    let versions = manifest.first.values().chain(manifest.points.iter().flat_map(|p| p.files.values()));
    for version in versions {
        let Version::File { hash, .. } = version else { continue };
        let (from, to) = (src.join(hash), dst.join(hash));
        if to.exists() || std::fs::hard_link(&from, &to).is_ok() {
            continue;
        }
        let bytes = store::get(src, hash).ok_or_else(|| std::io::Error::other("backup missing"))?;
        store::put(dst, hash, &bytes)?;
    }
    store::save(dst, &manifest)
}
