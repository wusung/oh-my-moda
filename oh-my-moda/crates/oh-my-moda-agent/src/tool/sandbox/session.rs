//! 會話中已固定的路徑（FR-073-02、NFR-073-02）。
//!
//! 命令可以改掉可寫目錄內的符號連結。若每個命令都重新跟隨連結，前一個命令就能替後一個命令
//! 擴大可寫範圍，或讓受限的位置不再受限；所以可寫的路徑只解析一次，受限的位置只增不減。

use super::policy::Reason;
use oh_my_moda_config::link_registry::Expected;
use oh_my_moda_config::permission::resolve::resolve_path;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

pub(super) struct Session(Mutex<State>);

struct State {
    started: bool,
    /// 設定的路徑與第一次解析的結果；`None` 代表當時不存在，之後也不會加入。
    writable: BTreeMap<PathBuf, Option<PathBuf>>,
    /// 不開放的 `allowWrite` 與附加目錄（D-237）：會話中不重新判斷，重新載入設定時才重新判斷。
    closed: BTreeMap<PathBuf, Reason>,
    /// 已警告過的項目，與還沒印出的警告。
    warned: BTreeSet<String>,
    warnings: Vec<String>,
    /// `denyRead`、`denyWrite` 的設定文字與曾經指向的實際位置。
    denied: BTreeMap<String, Vec<PathBuf>>,
    /// 曾經判定為 git 目錄的可寫根目錄（SA-353）：之後即使 `refs` 等被移走，仍視為 git 目錄。
    gitdirs: BTreeSet<PathBuf>,
    /// 每個工作目錄的 `.git` 項目（SA-353 裁決 5）：每個會話只掃描一次；每個命令執行前由呼叫端確認還在。
    nested: BTreeMap<PathBuf, Vec<PathBuf>>,
}

impl Session {
    pub const fn new() -> Self {
        Self(Mutex::new(State {
            started: false,
            writable: BTreeMap::new(),
            closed: BTreeMap::new(),
            warned: BTreeSet::new(),
            warnings: Vec::new(),
            denied: BTreeMap::new(),
            gitdirs: BTreeSet::new(),
            nested: BTreeMap::new(),
        }))
    }

    /// 設定列出的 `path` 不開放的原因；`now` 為這次檢查的結果。一旦不開放就維持，`loading` 時重新判斷。
    pub fn closed(&self, path: &Path, now: Option<Reason>, loading: bool) -> Option<Reason> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if loading {
            state.closed.remove(path);
        }
        if let Some(reason) = now {
            state.closed.entry(path.to_path_buf()).or_insert(reason);
        }
        state.closed.get(path).cloned()
    }

    /// 目前不開放的所有路徑（設定的位置，未解析）。
    pub fn closed_paths(&self) -> BTreeSet<PathBuf> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).closed.keys().cloned().collect()
    }

    /// 記下 `item` 的警告；同一個項目每個會話只有一次。
    pub fn warn(&self, item: &str, text: impl FnOnce() -> String) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if state.warned.insert(item.to_string()) {
            state.warnings.push(text());
        }
    }

    /// 取出還沒印出的警告。
    pub fn take_warnings(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner).warnings)
    }

    /// `paths` 中可寫的實際位置。途中已登記的連結用 `links` 的目標。
    ///
    /// 命令執行過後才出現的路徑（例如切換工作目錄後的相對路徑），途中若有命令能改寫的連結就不加入；
    /// `loading` 時是使用者剛寫進設定的，照常解析。
    pub fn writable(&self, paths: &[PathBuf], links: &Expected, cwd: &Path, loading: bool) -> Vec<PathBuf> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let trusted = loading || !state.started;
        state.started = true;
        for path in paths {
            if state.writable.contains_key(path) {
                continue;
            }
            let replaceable = |link: &PathBuf| state.writable.values().flatten().any(|root| link.starts_with(root));
            let found = links.walk(path, cwd).ok().filter(|w| w.path.exists() && (trusted || !w.links.iter().any(|(link, _)| replaceable(link))));
            state.writable.insert(path.clone(), found.map(|w| w.path));
        }
        // 固定的位置若被刪除或換成連結就不掛載，否則會跟到連結的目標。
        let intact = |p: &&PathBuf| p.exists() && resolve_path(p, cwd).as_ref() == Some(*p);
        paths.iter().filter_map(|p| state.writable[p].as_ref()).filter(intact).cloned().collect()
    }

    /// `root` 之下的 `.git` 項目：第一次呼叫時以 `scan` 掃描並記住；之後不再掃描。
    pub fn nested(&self, root: &Path, scan: impl FnOnce(&Path) -> Vec<PathBuf>) -> Vec<PathBuf> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.nested.entry(root.to_path_buf()).or_insert_with(|| scan(root)).clone()
    }

    /// `path` 曾經是 git 目錄：`now` 為本次判定結果，判定為 true 即記下，之後不再因判定改變而解除。
    pub fn gitdir(&self, path: &Path, now: bool) -> bool {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if now {
            state.gitdirs.insert(path.to_path_buf());
        }
        state.gitdirs.contains(path)
    }

    /// 記下 `entry` 目前指向 `now`，並回傳它曾經指向的所有位置。
    pub fn denied(&self, entry: &str, now: PathBuf) -> Vec<PathBuf> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let seen = state.denied.entry(entry.to_string()).or_default();
        if !seen.contains(&now) {
            seen.push(now);
        }
        seen.clone()
    }
}

#[cfg(test)]
mod tests;
