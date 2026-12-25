//! `rm` 的引數是否會刪除家目錄或系統目錄（REQ-328 FR-328-02、03）。
//!
//! 以裝置與 inode 比對實際的目錄，不比對路徑文字，所以 `..`、重複斜線、途中的連結與不分大小寫的
//! 檔案系統都由核心解析。這裡只查詢，不執行任何程式。

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;

use crate::permission::protected::names::SYSTEM_DIRS;

/// 第一層以外的系統目錄。
const NESTED: &[&str] = &["/System/Volumes"];
/// macOS 的 `/etc`、`/tmp`、`/var` 是連結，實際位置在這裡。
const MACOS: &[&str] = &["/private/etc", "/private/tmp", "/private/var"];

/// 一個檔案的身分：裝置與 inode。
pub type Id = (u64, u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: Id,
    pub is_dir: bool,
    pub is_link: bool,
}

/// 判定需要的檔案系統查詢；相對路徑以 `rm` 的目前目錄為準。查不到（不存在、沒有權限）時回 `None`。
pub trait Files {
    /// 不跟隨最後一段的連結。
    fn lstat(&self, path: &OsStr) -> Option<Node>;
    fn stat(&self, path: &OsStr) -> Option<Node>;
    /// 目錄中的名稱，不含 `.` 與 `..`。
    fn list(&self, path: &OsStr) -> Option<Vec<OsString>>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Root,
    Home,
    /// 家目錄的上層。
    HomeParent,
    /// 一次列出家目錄的全部可見項目或全部隱藏項目。
    HomeContents,
    System,
}

/// 要拒絕的目標，照使用者的寫法。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub kind: Kind,
    pub target: OsString,
}

/// `args` 不含程式名稱。命中任何一個目標就拒絕整個 `rm`。
pub fn judge<A: AsRef<OsStr>>(args: &[A], home: Option<&OsStr>, files: &impl Files) -> Option<Hit> {
    let targets: Vec<&OsStr> = targets(args);
    if targets.is_empty() {
        return None;
    }
    let places = Places::new(home, files);
    let mut contents = Contents::default();
    for target in targets {
        let path = Target::new(target);
        if let Some(kind) = places.kind(&path, files) {
            return Some(Hit { kind, target: target.to_os_string() });
        }
        contents.add(&path, &places, files);
    }
    let home = home.filter(|home| contents.cover(home, files))?;
    Some(Hit { kind: Kind::HomeContents, target: home.to_os_string() })
}

/// `--` 之前以 `-` 開頭的是選項，不論位置；`-` 本身是檔名。
fn targets<A: AsRef<OsStr>>(args: &[A]) -> Vec<&OsStr> {
    let mut only_targets = false;
    let mut out = Vec::new();
    for arg in args.iter().map(AsRef::as_ref) {
        if !only_targets && arg == "--" {
            only_targets = true;
        } else if !arg.is_empty() && (only_targets || arg == "-" || !arg.as_bytes().starts_with(b"-")) {
            out.push(arg);
        }
    }
    out
}

/// 拆開的目標：`parent` + `name`，與結尾的斜線。
struct Target<'a> {
    full: &'a OsStr,
    /// 去掉結尾的斜線；根目錄是空字串。
    trimmed: &'a OsStr,
    /// 上層目錄，可直接查詢。
    parent: &'a OsStr,
    name: &'a [u8],
}

impl<'a> Target<'a> {
    fn new(full: &'a OsStr) -> Self {
        let bytes = full.as_bytes();
        let end = bytes.iter().rposition(|b| *b != b'/').map_or(0, |i| i + 1);
        let trimmed = &bytes[..end];
        let start = trimmed.iter().rposition(|b| *b == b'/').map_or(0, |i| i + 1);
        let parent = if start == 0 { b"." } else { &trimmed[..start] };
        Self { full, trimmed: OsStr::from_bytes(trimmed), parent: OsStr::from_bytes(parent), name: &trimmed[start..] }
    }

    fn follows(&self) -> bool {
        self.full.len() > self.trimmed.len()
    }

    fn is_dots(&self) -> bool {
        matches!(self.name, b"." | b"..")
    }
}

/// 要保護的目錄。
struct Places {
    root: Option<Id>,
    home: Option<Id>,
    home_parents: Vec<Id>,
    system: HashSet<Id>,
}

impl Places {
    fn new(home: Option<&OsStr>, files: &impl Files) -> Self {
        let root = files.stat("/".as_ref()).map(|n| n.id);
        let home_node = home.and_then(|home| files.stat(home)).filter(|n| n.is_dir);
        let home_parents = home.filter(|_| home_node.is_some()).map_or(Vec::new(), |home| parents(home, root, files));
        let nested = NESTED.iter().chain(if cfg!(target_os = "macos") { MACOS } else { &[] }).map(|p| p.to_string());
        let system = SYSTEM_DIRS.iter().map(|name| format!("/{name}")).chain(nested);
        let system = system.filter_map(|p| files.lstat(p.as_ref())).filter(|n| n.is_dir || n.is_link).map(|n| n.id).collect();
        Self { root, home: home_node.map(|n| n.id), home_parents, system }
    }

    fn kind(&self, target: &Target, files: &impl Files) -> Option<Kind> {
        if target.trimmed.is_empty() {
            return Some(Kind::Root);
        }
        // 真正的 `rm` 會拒絕這種寫法；加上斜線時各版本不同，所以仍要判定
        if target.is_dots() && !target.follows() {
            return None;
        }
        let itself = files.lstat(target.trimmed)?;
        let node = if target.follows() { files.stat(target.full) } else { Some(itself) };
        if let Some(node) = node.filter(|n| n.is_dir) {
            if Some(node.id) == self.root {
                return Some(Kind::Root);
            }
            if Some(node.id) == self.home {
                return Some(Kind::Home);
            }
            if self.home_parents.contains(&node.id) {
                return Some(Kind::HomeParent);
            }
            if self.system.contains(&node.id) {
                return Some(Kind::System);
            }
        }
        // `/bin` 等可能是連結，不加斜線也攔截
        self.system.contains(&itself.id).then_some(Kind::System)
    }
}

/// 家目錄實際位置的每一層上層，不含根目錄。
fn parents(home: &OsStr, root: Option<Id>, files: &impl Files) -> Vec<Id> {
    let mut out = Vec::new();
    let mut path = home.to_os_string();
    loop {
        path.push("/..");
        match files.stat(&path) {
            Some(node) if Some(node.id) != root && out.last() != Some(&node.id) => out.push(node.id),
            _ => return out,
        }
    }
}

/// 目標中屬於家目錄的項目。
#[derive(Default)]
struct Contents {
    names: HashSet<Vec<u8>>,
    /// 上層目錄是不是家目錄；同一個目錄下的上千個檔案只查一次。
    parents: HashMap<OsString, bool>,
}

impl Contents {
    fn add(&mut self, target: &Target, places: &Places, files: &impl Files) {
        if places.home.is_none() || target.is_dots() {
            return;
        }
        let in_home = match self.parents.get(target.parent) {
            Some(known) => *known,
            None => {
                let in_home = files.stat(target.parent).map(|n| n.id) == places.home;
                self.parents.insert(target.parent.to_os_string(), in_home);
                in_home
            }
        };
        if in_home {
            self.names.insert(same_case(target.name));
        }
    }

    /// 是否含家目錄的全部可見項目，或全部隱藏項目；該類只有一項時不算。
    fn cover(&self, home: &OsStr, files: &impl Files) -> bool {
        if self.names.len() < 2 {
            return false;
        }
        let Some(all) = files.list(home) else { return false };
        [false, true].into_iter().any(|hidden| {
            let group: Vec<&[u8]> = all.iter().map(|n| n.as_bytes()).filter(|n| n.starts_with(b".") == hidden).collect();
            group.len() >= 2 && group.iter().all(|name| self.names.contains(&same_case(name)))
        })
    }
}

/// macOS 的檔案系統通常不分大小寫。
fn same_case(name: &[u8]) -> Vec<u8> {
    if cfg!(target_os = "macos") { String::from_utf8_lossy(name).to_lowercase().into_bytes() } else { name.to_vec() }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
