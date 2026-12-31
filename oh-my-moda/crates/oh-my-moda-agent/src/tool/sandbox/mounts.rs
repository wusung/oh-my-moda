//! 把 [`Policy`] 轉成 `bwrap` 的掛載參數。
//!
//! 底層整個唯讀，再由淺到深逐一掛載，較深的蓋過較淺的。各路徑若位於另一個可寫目錄內，
//! 途中每一層目錄也要各自掛載：掛載點不能改名，命令才無法搬走上層目錄再建一個新的。

use super::mount_check::{lookup, Expected, View};
use super::placeholder::{Mark, Placeholder};
use super::policy::Policy;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// 同一路徑時，後面的蓋過前面的。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    /// 可寫目錄內的上層目錄：只為了讓它不能改名。
    Pin,
    Writable,
    /// 沙箱自己的 `/dev`、`/proc`。
    System,
    Visible,
    ReadOnly,
    Hidden,
}

#[derive(Default)]
pub(super) struct Mounts {
    pub args: Vec<OsString>,
    /// 命令執行期間擺在主機上的佔位檔，結束後清除。
    pub placeholders: Vec<Placeholder>,
    /// 命令能改寫、需要登記的位置與預期目標；`None` 代表不得成為連結。連結本身不能掛載。
    pub links: Vec<(PathBuf, Option<PathBuf>)>,
    /// 每個掛載應有的樣子：檢查之後仍可能被另一個會話換成連結，命令執行前要再核對。
    pub checks: Vec<Expected>,
    applied: Vec<(PathBuf, Kind)>,
    hidden_dirs: Vec<PathBuf>,
    /// 不存在時使用的佔位種類（見 `Policy::marks`）。
    marks: Vec<(PathBuf, Mark)>,
}

impl Mounts {
    pub fn build(policy: &Policy) -> io::Result<Self> {
        let mut mounts = Self::default();
        mounts.marks = policy.marks.clone();
        mounts.push(&["--ro-bind", "/", "/"], &[]);
        let mut entries = vec![(PathBuf::from("/dev"), Kind::System), (PathBuf::from("/proc"), Kind::System)];
        let mut add = |paths: &[PathBuf], kind| entries.extend(paths.iter().map(|p| (p.clone(), kind)));
        add(&policy.writable, Kind::Writable);
        add(&policy.visible, Kind::Visible);
        add(&policy.read_only, Kind::ReadOnly);
        add(&policy.hidden, Kind::Hidden);
        // 可寫目錄的上層也不能搬走，否則命令可以在原處換上指向別處的連結。
        let fixed = policy.writable.iter().chain(&policy.read_only).chain(&policy.hidden).chain(policy.links.iter().map(|(link, _)| link));
        let roots = policy.roots.iter().filter(|p| !policy.writable.contains(p));
        let pins = fixed.flat_map(|p| p.ancestors().skip(1)).chain(roots.flat_map(|p| p.ancestors()));
        // 每個位置只掛載一次，核對時才分得出這次掛載有沒有落在別處；其他掛載同樣使它不能改名。
        let mounted = |p: &Path| [&policy.writable, &policy.read_only, &policy.hidden].iter().any(|list| list.iter().any(|m| m == p));
        // 其他命令已登記的位置現在是連結（不得是連結的位置）：不能掛載，重試也不會改變；下面照樣登記，結束後移除。
        let replaced = |p: &Path| policy.shared.iter().any(|s| s == p) && p.is_symlink();
        let pins = pins.filter(|p| !mounted(p) && !replaced(p));
        let pins: Vec<PathBuf> = pins.map(Path::to_path_buf).collect();
        add(&pins, Kind::Pin);
        entries.sort_by_cached_key(|(path, kind)| (path.components().count(), path.clone(), *kind));
        entries.dedup();
        for (path, kind) in entries {
            mounts.apply(path, kind)?;
        }
        for (link, target) in &policy.links {
            mounts.watch(link, Some(target));
        }
        // 沒有掛載的位置（不存在，或是一般檔案）可以換成連結。其他命令登記的位置也要登記：
        // 它們沒有掛載該處，刪除目錄後，本命令的掛載會失效而能換上連結。
        for path in policy.roots.iter().flat_map(|root| root.ancestors()) {
            if policy.shared.iter().any(|p| p == path) || !mounts.applied.iter().any(|(applied, _)| applied == path) {
                mounts.watch(path, None);
            }
        }
        // 內層都掛載後才能把遮蓋用的空目錄改成唯讀。
        for dir in std::mem::take(&mut mounts.hidden_dirs) {
            mounts.push(&["--remount-ro"], &[&dir]);
        }
        Ok(mounts)
    }

    fn push(&mut self, options: &[&str], paths: &[&Path]) {
        self.args.extend(options.iter().map(OsString::from));
        self.args.extend(paths.iter().map(|p| p.as_os_str().to_os_string()));
    }

    /// 目前涵蓋 `path` 的最內層掛載。
    fn covering(&self, path: &Path) -> Option<Kind> {
        let within = self.applied.iter().filter(|(p, _)| path.starts_with(p));
        within.max_by_key(|(p, kind)| (p.components().count(), *kind)).map(|(_, kind)| *kind)
    }

    fn watch(&mut self, path: &Path, target: Option<&PathBuf>) {
        if self.is_writable(path) && !self.links.iter().any(|(seen, _)| seen == path) {
            self.links.push((path.to_path_buf(), target.cloned()));
        }
    }

    pub fn is_writable(&self, path: &Path) -> bool {
        matches!(self.covering(path), Some(Kind::Pin | Kind::Writable))
    }

    /// 記下 `path` 現在的內容與掛載後應有的樣子。已被換成連結或移走時回 `Interrupted`，由呼叫端重新判斷。
    fn expect(&mut self, path: &Path, view: View) -> io::Result<()> {
        let original = lookup(path)?.ok_or(ErrorKind::Interrupted)?;
        self.checks.retain(|check| check.path != path); // 同一處較早的掛載會被蓋住
        self.checks.push(Expected { path: path.to_path_buf(), view, original });
        Ok(())
    }

    fn apply(&mut self, path: PathBuf, kind: Kind) -> io::Result<()> {
        match kind {
            Kind::System => {
                let option = if path.ends_with("proc") { "--proc" } else { "--dev" };
                self.push(&[option], &[&path]);
                self.checks.retain(|check| check.path != path);
            }
            Kind::Pin if !self.is_writable(&path) || !lookup(&path)?.is_some_and(|node| node.is_dir) => return Ok(()),
            Kind::Writable | Kind::Pin => {
                self.expect(&path, View::Writable)?;
                self.push(&["--bind"], &[&path, &path]);
            }
            Kind::Visible => {
                self.expect(&path, View::ReadOnly)?;
                self.push(&["--ro-bind"], &[&path, &path]);
            }
            Kind::ReadOnly if self.is_writable(&path) => return self.read_only(path),
            Kind::Hidden if self.covering(&path) != Some(Kind::Hidden) && path != Path::new("/dev/null") => {
                let node = match lookup(&path) {
                    Err(e) if e.kind() == ErrorKind::InvalidFilename => return Ok(()), // 不可能存在
                    other => other?,
                };
                let Some(node) = node else { return Ok(()) }; // 沒有內容可遮
                self.expect(&path, View::Masked)?;
                if node.is_dir {
                    self.push(&["--tmpfs"], &[&path]);
                    self.hidden_dirs.push(path.clone());
                } else {
                    self.push(&["--ro-bind", "/dev/null"], &[&path]);
                }
            }
            _ => return Ok(()),
        }
        self.applied.push((path, kind));
        Ok(())
    }

    /// 不存在的路徑以佔位的檔案或目錄擋住，否則命令可以自行建立。
    fn read_only(&mut self, path: PathBuf) -> io::Result<()> {
        let mut first = path.as_path();
        while let Some(parent) = first.parent().filter(|p| p.symlink_metadata().is_err()) {
            first = parent;
        }
        let first = first.to_path_buf();
        // 佔位種類由 `Policy` 指定（不由檔名判斷）；上層的不存在目錄一律是目錄。
        let mark = if first == path { self.marks.iter().find(|(p, _)| *p == path).map_or(Mark::Json, |(_, mark)| *mark) } else { Mark::Dir };
        // 預先持有上層目錄（如 .claude）：Mounts::drop 由後往前釋放，檔案先刪，目錄才空，才能刪除。
        self.placeholders.extend(Placeholder::hold_parents(&first)?);
        let placeholder = match first.symlink_metadata() {
            Ok(meta) if meta.is_file() => Placeholder::join(&first)?,
            Ok(meta) if meta.is_dir() => Placeholder::join_dir(&first)?,
            Ok(_) => None,
            Err(e) if e.kind() == ErrorKind::NotFound => match Placeholder::create(&first, mark) {
                Ok(placeholder) => Some(placeholder),
                // 使用者自己也不能在這裡建立檔案，沙箱內同樣不能。
                Err(e) if matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) => return Ok(()),
                Err(e) => return Err(e),
            },
            Err(e) if e.kind() == ErrorKind::NotADirectory => return Ok(()),
            Err(e) => return Err(e),
        };
        let is_file = placeholder.as_ref().is_some_and(|p| !p.is_dir());
        self.placeholders.extend(placeholder); // 先交給 `self`，之後失敗時才會清除
        // JSON 佔位以 `/dev/null` 蓋住；git 的佔位與既有檔案一律自身唯讀。
        if is_file && mark == Mark::Json {
            self.expect(&first, View::Placeholder)?;
            self.push(&["--ro-bind", "/dev/null"], &[&first]);
        } else {
            self.expect(&first, View::ReadOnly)?;
            self.push(&["--ro-bind"], &[&first, &first]);
        }
        self.applied.push((first, Kind::ReadOnly));
        Ok(())
    }
}

impl Drop for Mounts {
    /// 由深到淺刪除，目錄才會是空的。
    fn drop(&mut self) {
        self.placeholders.drain(..).rev().for_each(Placeholder::release);
    }
}

#[cfg(test)]
mod tests;
