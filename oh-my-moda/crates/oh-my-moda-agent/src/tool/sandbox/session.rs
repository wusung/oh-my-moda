//! 會話中已固定的路徑（FR-073-02、NFR-073-02）。
//!
//! 命令可以改掉可寫目錄內的符號連結。若每個命令都重新跟隨連結，前一個命令就能替後一個命令
//! 擴大可寫範圍，或讓受限的位置不再受限；所以可寫的路徑只解析一次，受限的位置只增不減。

use oh_my_moda_config::permission::resolve::{follow_links, resolve_path};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

pub(super) struct Session(Mutex<State>);

struct State {
    started: bool,
    /// 設定的路徑與第一次解析的結果；`None` 代表當時不存在，之後也不會加入。
    writable: BTreeMap<PathBuf, Option<PathBuf>>,
    /// `denyRead`、`denyWrite` 的設定文字與曾經指向的實際位置。
    denied: BTreeMap<String, Vec<PathBuf>>,
}

impl Session {
    pub const fn new() -> Self {
        Self(Mutex::new(State { started: false, writable: BTreeMap::new(), denied: BTreeMap::new() }))
    }

    /// `paths` 中可寫的實際位置。
    ///
    /// 命令執行過後才出現的路徑（例如切換工作目錄後的相對路徑），途中若有命令能改寫的連結就不加入；
    /// `loading` 時是使用者剛寫進設定的，照常解析。
    pub fn writable(&self, paths: &[PathBuf], cwd: &Path, loading: bool) -> Vec<PathBuf> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let trusted = loading || !state.started;
        state.started = true;
        for path in paths {
            if state.writable.contains_key(path) {
                continue;
            }
            let replaceable = |link: &PathBuf| state.writable.values().flatten().any(|root| link.starts_with(root));
            let found = follow_links(path, cwd).filter(|(real, links)| real.exists() && (trusted || !links.iter().any(replaceable)));
            state.writable.insert(path.clone(), found.map(|(real, _)| real));
        }
        // 固定的位置若被刪除或換成連結就不掛載，否則會跟到連結的目標。
        let intact = |p: &&PathBuf| p.exists() && resolve_path(p, cwd).as_ref() == Some(*p);
        paths.iter().filter_map(|p| state.writable[p].as_ref()).filter(intact).cloned().collect()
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
