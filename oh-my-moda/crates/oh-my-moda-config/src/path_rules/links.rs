//! SA-321／REQ-298 階段 B（FR-298-07）：符號連結。
//!
//! 每次存取比對兩個位置：要求的路徑，以及連結展開後的實際路徑。deny、ask 任一符合就生效；
//! allow 兩者都要有規則涵蓋。一律在判定當下解析，因為連結可能在會話中才建立。

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::matcher::{is_under, PathPattern};
use super::{AccessKind, Roots};
use crate::permission::resolve::resolve_path;
use crate::permission_rules::RuleList;

/// 解析絕對路徑；連結迴圈或無法讀取時回 `None`。
pub(super) fn real(path: &Path) -> Option<PathBuf> {
    resolve_path(path, Path::new("/"))
}

/// 路徑無法解析（連結迴圈、無法讀取）時的拒絕訊息；與規則、權限模式無關，一律拒絕。
pub fn unresolvable(path: &Path) -> Option<String> {
    real(path).is_none().then(|| {
        format!("permission denied: cannot resolve path {} (symbolic link loop or unreadable component)", path.display())
    })
}

/// 一次判定要比對的路徑與起點。
pub(super) struct Places {
    /// 要求的路徑；實際路徑不同時排在後面。
    pub paths: Vec<PathBuf>,
    /// 路徑可以解析。否則 allow 不得生效。
    pub resolved: bool,
    pub roots: Vec<Roots>,
    /// 各規則的固定部分常在同一個目錄下；同一次判定只解析一次（NFR-298-03）。
    dirs: DirCache,
}

impl Places {
    pub(super) fn new(path: &Path, roots: &Roots) -> Self {
        let (paths, resolved) = Self::locate(path);
        Self { paths, resolved, roots: roots.views(), dirs: DirCache::default() }
    }

    /// 要比對的路徑，以及能否解析。
    pub(super) fn locate(path: &Path) -> (Vec<PathBuf>, bool) {
        let actual = real(path);
        let resolved = actual.is_some();
        let mut paths = vec![path.to_path_buf()];
        paths.extend(actual.filter(|p| p != path));
        (paths, resolved)
    }

    /// deny、ask：任一位置符合規則，或符合規則經過連結後的實際位置。
    pub(super) fn any_hit(&self, pattern: &PathPattern, list: RuleList, kind: AccessKind) -> bool {
        let hit = |pattern: &PathPattern| self.paths.iter().any(|p| matches(pattern, p, &self.roots, list, kind));
        // 實際位置之外的路徑不可能符合，不必產生規則
        let near = |actual: &Path| self.paths.iter().any(|p| is_under(p, actual));
        hit(pattern) || through_links(pattern, &self.roots, &self.dirs, near).iter().any(hit)
    }
}

/// 以任一種起點比對。`//` 規則與起點無關，只比對一次。
pub(super) fn matches(pattern: &PathPattern, path: &Path, roots: &[Roots], list: RuleList, kind: AccessKind) -> bool {
    relevant(pattern, roots).iter().any(|r| pattern.matches(path, r, list, kind))
}

/// 同上；`names` 是該路徑的各層名稱。
pub(super) fn matches_split(pattern: &PathPattern, names: &[Cow<str>], roots: &[Roots], list: RuleList, kind: AccessKind) -> bool {
    relevant(pattern, roots).iter().any(|r| pattern.matches_split(names, r, list, kind))
}

fn relevant<'a>(pattern: &PathPattern, roots: &'a [Roots]) -> &'a [Roots] {
    if pattern.ignores_roots() { &roots[..roots.len().min(1)] } else { roots }
}

/// 規則開頭的固定部分經過連結時，改以實際位置為起點的規則（CC C32）。相對規則沒有。
/// 固定部分無法解析時不產生，由原規則照常比對。
/// `wanted` 判斷某個實際位置的規則是否需要。
pub(super) fn through_links(pattern: &PathPattern, roots: &[Roots], dirs: &DirCache, wanted: impl Fn(&Path) -> bool) -> Vec<PathPattern> {
    let mut found = Vec::new();
    for fixed in pattern.fixed_dirs(roots) {
        if let Some(actual) = dirs.real(&fixed).filter(|p| *p != fixed && wanted(p)) {
            found.push(pattern.moved_to(&actual));
        }
    }
    found
}

/// 單次判定或單次搜尋內的解析；同一目錄只解析一次。不得跨判定保留，連結可能改變。
#[derive(Debug, Default)]
pub(super) struct DirCache(Mutex<HashMap<PathBuf, Option<PathBuf>>>);

impl DirCache {
    /// 同 `real`；`path` 可含 `..`，依檔案系統的走法處理。
    pub(super) fn real(&self, path: &Path) -> Option<PathBuf> {
        let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return real(path) };
        let mut known = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let dir = match known.get(dir) {
            Some(found) => found.clone(),
            None => known.entry(dir.to_path_buf()).or_insert(real(dir)).clone(),
        };
        drop(known);
        let file = dir?.join(name);
        let is_link = std::fs::symlink_metadata(&file).is_ok_and(|m| m.file_type().is_symlink());
        if is_link { real(&file) } else { Some(file) }
    }
}

#[cfg(all(test, unix))]
mod tests;
