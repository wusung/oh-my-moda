//! 檔案檢查點（SA-199，REQ-199）：每個使用者回合之前與第一次編輯之前的檔案版本。
//!
//! 存在 `<sessions>/<session-id>/checkpoints/`。沒有呼叫 [`Checkpoints::begin`] 的程序不寫任何東西。

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

mod capture;
mod restore;
pub(crate) mod store;

pub use restore::{Change, Plan, RestoreError, Restored, copy_to};

/// 保留的檢查點數。
pub const MAX_POINTS: usize = 100;
/// 單一檔案的快照上限。
pub const MAX_FILE: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    /// 每個檔案第一次編輯之前的版本，不隨舊檢查點刪除。
    pub first: BTreeMap<PathBuf, Version>,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub id: Uuid,
    pub at: u64,
    pub files: BTreeMap<PathBuf, Version>,
}

/// 一個檔案在某個時間點的樣子。`parent` 是上層目錄解析連結後的實際路徑。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Version {
    File { hash: String, size: u64, mode: u32, parent: PathBuf },
    Absent { parent: PathBuf },
    Skipped(Skip),
}

/// 沒有保存內容的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skip {
    Symlink,
    HardLink,
    TooLarge,
    Unreadable,
}

/// 一個會話的檢查點。
#[derive(Debug)]
pub struct Checkpoints {
    dir: PathBuf,
    manifest: Manifest,
    /// 這個程序呼叫過 `begin`。
    active: bool,
    /// 上次讀到的大小、修改時間與權限；相同時沿用版本，不重讀內容。
    seen: HashMap<PathBuf, (capture::Stamp, Version)>,
    warned: bool,
}

impl Checkpoints {
    /// 只讀 manifest，不建立目錄。`dir` 是 `<sessions>/<session-id>/checkpoints`。
    pub fn open(dir: PathBuf) -> Self {
        let manifest = store::load(&dir);
        Self { dir, manifest, active: false, seen: HashMap::new(), warned: false }
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// 開始一個檢查點：記下每個追蹤中檔案目前的版本。
    pub fn begin(&mut self, id: Uuid) -> io::Result<()> {
        store::prepare(&self.dir)?;
        let tracked: Vec<PathBuf> = self.manifest.first.keys().cloned().collect();
        let mut files = BTreeMap::new();
        for path in tracked {
            let version = self.version_of(&path)?;
            files.insert(path, version);
        }
        let mut next = self.manifest.clone();
        let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        next.points.push(Point { id, at, files });
        let excess = next.points.len().saturating_sub(MAX_POINTS);
        next.points.drain(..excess);
        self.commit(next)?;
        self.active = true;
        if excess > 0 {
            store::sweep(&self.dir, &self.manifest)?;
        }
        Ok(())
    }

    /// 編輯 `path`（絕對路徑）之前呼叫。還沒有 `begin` 過，或檔案已在追蹤中時不做事。
    pub fn before_edit(&mut self, path: &Path) -> io::Result<()> {
        if !self.active || self.manifest.first.contains_key(path) {
            return Ok(());
        }
        if !store::is_plain_absolute(path) || path.to_str().is_none() {
            return Err(io::Error::other(format!("cannot keep a checkpoint of {}", path.display())));
        }
        store::prepare(&self.dir)?;
        let version = self.version_of(path)?;
        let mut next = self.manifest.clone();
        next.first.insert(path.to_path_buf(), version.clone());
        if let Some(point) = next.points.last_mut() {
            point.files.insert(path.to_path_buf(), version);
        }
        self.commit(next)
    }

    /// 第一次失敗時回傳 true，之後都是 false：每個會話只警告一次。
    pub(crate) fn warn_once(&mut self) -> bool {
        !std::mem::replace(&mut self.warned, true)
    }

    /// 寫入成功後才換掉記憶體中的清單。
    fn commit(&mut self, next: Manifest) -> io::Result<()> {
        store::save(&self.dir, &next)?;
        self.manifest = next;
        Ok(())
    }

    /// 目前版本；內容先寫成快照檔。
    fn version_of(&mut self, path: &Path) -> io::Result<Version> {
        let stamp = capture::stamp(path);
        if let (Some(stamp), Some((seen, version))) = (stamp, self.seen.get(path)) {
            if *seen == stamp && store::has(&self.dir, version) {
                return Ok(version.clone());
            }
        }
        let version = capture::capture(path, |hash, bytes| store::put(&self.dir, hash, bytes))?;
        match stamp {
            Some(stamp) => self.seen.insert(path.to_path_buf(), (stamp, version.clone())),
            None => self.seen.remove(path),
        };
        Ok(version)
    }
}
