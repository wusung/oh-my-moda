//! 建立與核對攔截程式（FR-328-12、13、15）。
//!
//! 目錄屬於目前使用者、別人不能寫，途中沒有連結；內容與執行中的 `ommd` 相同。同一個 `ommd` 的
//! 各會話使用同一個路徑，`PATH` 才不會改變。修改一律持有鎖，先寫暫存檔再改名。

use std::ffi::{OsStr, OsString};
use std::fs::{DirBuilder, File, Metadata, OpenOptions, Permissions};
use std::io::{self, ErrorKind};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use sha2::{Digest, Sha256};

use super::image::Image;
use super::intercept::{CHECK, CHECK_OK};
use super::location;

const PRIVATE: u32 = 0o700;
const LOCK: &str = ".lock";
/// 建立中的目錄。
const NEW: &str = ".new-";
const LOCK_WAIT: Duration = Duration::from_secs(5);
/// 這麼久以前改變過的檔案，再次修改時 ctime 一定不同。
const SETTLED: Duration = Duration::from_secs(1);
const OLD: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const ABANDONED: Duration = Duration::from_secs(24 * 60 * 60);

type Outcome<T = ()> = Result<T, String>;

fn failed(path: &Path) -> impl FnOnce(io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

/// 執行中的 `ommd` 與它的攔截程式的位置。
pub struct Install {
    source: File,
    /// `<家目錄>/.ommd/rm-guard`
    root: PathBuf,
    /// `root/<id>`
    dir: PathBuf,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// 上次核對過的內容。
    verified: Option<Signature>,
    /// 會話期間持有的共享鎖：其他會話不會刪除這個目錄。
    in_use: Option<(u64, File)>,
}

/// 沒有改變時，內容也沒有改變。
#[derive(Debug, Clone, PartialEq)]
struct Signature([Stamp; 2]);

#[derive(Debug, Clone, PartialEq)]
struct Stamp {
    id: (u64, u64),
    changed: (i64, i64),
    size: u64,
    mode: u32,
    owner: u32,
}

impl Stamp {
    fn new(meta: &Metadata) -> Self {
        Self { id: (meta.dev(), meta.ino()), changed: (meta.ctime(), meta.ctime_nsec()), size: meta.size(), mode: meta.mode(), owner: meta.uid() }
    }

    fn is_settled(&self) -> bool {
        let changed = SystemTime::UNIX_EPOCH + Duration::from_secs(self.changed.0.max(0) as u64) + Duration::from_nanos(self.changed.1 as u64);
        SystemTime::now().duration_since(changed).is_ok_and(|age| age > SETTLED)
    }
}

fn my_uid() -> u32 {
    // SAFETY: geteuid 沒有前提條件，也不會失敗。
    unsafe { libc::geteuid() }
}

impl Install {
    /// `source` 是啟動時開啟的執行檔；之後更新 ommd 不影響這個會話。
    pub fn new(source: File, version: &str, home: &Path) -> Outcome<Self> {
        let home = home.canonicalize().map_err(failed(home))?;
        if home.as_os_str().as_bytes().contains(&b':') {
            return Err(format!("{}: a path containing ':' cannot be added to PATH", home.display()));
        }
        let meta = source.metadata().map_err(|e| format!("cannot read the ommd program: {e}"))?;
        // 不含裝置編號：有些檔案系統每次掛載都不同
        let hash = Sha256::digest(format!("{} {} {} {}", meta.size(), meta.mtime(), meta.mtime_nsec(), meta.ino()));
        let hash: String = hash[..8].iter().map(|b| format!("{b:02x}")).collect();
        let version: String = version.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '-' }).collect();
        let root = location::directory(&home);
        let dir = root.join(format!("{version}-{hash}"));
        Ok(Self { source, root, dir, state: Mutex::default() })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn program(&self) -> PathBuf {
        self.dir.join(location::PROGRAM)
    }

    /// 核對攔截程式，不符時重新建立；回傳要放進 `PATH` 的目錄。每次執行命令前呼叫。
    pub fn ensure(&self) -> Outcome<&Path> {
        let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        self.check_layers()?;
        if state.verified.is_none() || state.verified != self.signature() {
            state.verified = None;
            let signature = match self.verify() {
                Ok(signature) => signature,
                Err(_) => {
                    let _lock = self.lock(LOCK_WAIT)?;
                    // 等鎖的期間，另一個會話可能已經建好
                    self.verify().or_else(|_| self.rebuild().and_then(|()| self.verify()))?
                }
            };
            self.try_run()?;
            state.verified = Some(signature).filter(|s| s.0.iter().all(Stamp::is_settled));
        }
        self.mark_in_use(&mut state)?;
        Ok(&self.dir)
    }

    /// `.ommd` 與 `rm-guard`；不存在時建立。
    fn check_layers(&self) -> Outcome {
        let config = self.root.parent().unwrap_or(&self.root);
        own_directory(config, false)?;
        own_directory(&self.root, true)
    }

    fn signature(&self) -> Option<Signature> {
        let stamp = |path: &Path| path.symlink_metadata().ok().map(|meta| Stamp::new(&meta));
        Some(Signature([stamp(&self.dir)?, stamp(&self.program())?]))
    }

    /// 完整核對：權限、擁有者、內容，以及目錄中沒有其他檔案（目錄在 `PATH` 最前面）。
    fn verify(&self) -> Outcome<Signature> {
        let wrong = || format!("{}: not the expected content", self.dir.display());
        let before = self.signature().ok_or_else(wrong)?;
        let private = |stamp: &Stamp, kind: u32| stamp.mode == kind | PRIVATE && stamp.owner == my_uid();
        let [dir, program] = &before.0;
        if !private(dir, libc::S_IFDIR as u32) || !private(program, libc::S_IFREG as u32) {
            return Err(wrong());
        }
        let names: Vec<OsString> = names(&self.dir).map_err(failed(&self.dir))?;
        let path = self.program();
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(&path).map_err(failed(&path))?;
        let same = Image::new(&self.source).and_then(|image| image.matches(&file)).map_err(failed(&path))?;
        if names != [location::PROGRAM] || !same || self.signature().as_ref() != Some(&before) {
            return Err(wrong());
        }
        Ok(before)
    }

    /// 呼叫時持有鎖。
    fn rebuild(&self) -> Outcome {
        let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let new = self.root.join(format!("{NEW}{}-{nanos}", std::process::id()));
        let result = self.build(&new);
        if new.symlink_metadata().is_ok() {
            let _ = std::fs::remove_dir_all(&new);
        }
        result
    }

    fn build(&self, new: &Path) -> Outcome {
        DirBuilder::new().mode(PRIVATE).create(new).map_err(failed(new))?;
        let program = new.join(location::PROGRAM);
        let mut file = OpenOptions::new().write(true).create_new(true).mode(PRIVATE).open(&program).map_err(failed(&program))?;
        Image::new(&self.source).and_then(|image| image.write_to(&mut file)).map_err(failed(&program))?;
        file.set_permissions(Permissions::from_mode(PRIVATE)).map_err(failed(&program))?;
        drop(file);
        match self.dir.symlink_metadata() {
            Err(e) if e.kind() == ErrorKind::NotFound => return std::fs::rename(new, &self.dir).map_err(failed(&self.dir)),
            Err(e) => return Err(failed(&self.dir)(e)),
            Ok(meta) if !meta.is_dir() => {
                std::fs::remove_file(&self.dir).map_err(failed(&self.dir))?;
                return std::fs::rename(new, &self.dir).map_err(failed(&self.dir));
            }
            Ok(_) => {}
        }
        // 目錄可能正由其他會話使用，所以留下目錄，只換掉內容
        own_directory(&self.dir, true)?;
        for name in names(&self.dir).map_err(failed(&self.dir))? {
            let path = self.dir.join(&name);
            let is_dir = path.symlink_metadata().is_ok_and(|meta| meta.is_dir());
            if is_dir {
                std::fs::remove_dir_all(&path).map_err(failed(&path))?;
            } else if name != location::PROGRAM {
                std::fs::remove_file(&path).map_err(failed(&path))?;
            }
        }
        std::fs::rename(&program, self.program()).map_err(failed(&self.dir))
    }

    /// 確認能執行：檔案系統可能是 `noexec`，或安全模組不允許。
    fn try_run(&self) -> Outcome {
        let program = self.program();
        for attempt in 0.. {
            let out = crate::env::subprocess::sensitive_command(&program).arg(CHECK).stdin(Stdio::null()).output();
            match out {
                Ok(out) if out.stdout.trim_ascii_end() == CHECK_OK.as_bytes() => return Ok(()),
                Ok(out) => return Err(format!("{}: unexpected result when run ({})", program.display(), out.status)),
                // 其他執行緒剛 fork 的行程可能還持有寫入用的 fd
                Err(e) if e.raw_os_error() == Some(libc::ETXTBSY) && attempt < 50 => std::thread::sleep(Duration::from_millis(20)),
                Err(e) => return Err(format!("{}: cannot be run: {e}", program.display())),
            }
        }
        unreachable!()
    }

    fn mark_in_use(&self, state: &mut State) -> Outcome {
        let inode = self.dir.symlink_metadata().map_err(failed(&self.dir))?.ino();
        if state.in_use.as_ref().is_none_or(|(held, _)| *held != inode) {
            let dir = File::open(&self.dir).map_err(failed(&self.dir))?;
            // 只有清理舊目錄的會話會取得獨占鎖，而且很快放開；失敗時仍可使用
            state.in_use = flock(&dir, libc::LOCK_SH | libc::LOCK_NB).then_some((inode, dir));
        }
        Ok(())
    }

    /// 修改 `root` 之內的檔案時持有。
    fn lock(&self, wait: Duration) -> Outcome<File> {
        let path = self.root.join(LOCK);
        let options = OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&path);
        let file = options.map_err(failed(&path))?;
        let start = Instant::now();
        while !flock(&file, libc::LOCK_EX | libc::LOCK_NB) {
            if start.elapsed() >= wait {
                return Err(format!("{}: locked by another process", path.display()));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(file)
    }

    /// 刪除其他版本的目錄：沒有會話使用，而且超過 30 天。只在 `rm-guard` 已存在而且符合條件時進行。
    pub fn clean_up(&self) {
        let is_ours = |meta: Metadata| meta.is_dir() && meta.uid() == my_uid() && meta.mode() & 0o7777 == PRIVATE;
        let config = self.root.parent().unwrap_or(&self.root);
        if !config.symlink_metadata().is_ok_and(|m| m.is_dir()) || !self.root.symlink_metadata().is_ok_and(is_ours) {
            return;
        }
        let (Ok(_lock), Ok(names)) = (self.lock(Duration::ZERO), names(&self.root)) else { return };
        for path in names.iter().filter(|name| *name != LOCK).map(|name| self.root.join(name)).filter(|path| *path != self.dir) {
            let limit = if path.file_name().is_some_and(|n| n.as_bytes().starts_with(NEW.as_bytes())) { ABANDONED } else { OLD };
            let Ok(meta) = path.symlink_metadata() else { continue };
            let is_old = meta.modified().is_ok_and(|t| t.elapsed().is_ok_and(|age| age > limit));
            if meta.is_dir() && is_old && File::open(&path).is_ok_and(|dir| flock(&dir, libc::LOCK_EX | libc::LOCK_NB)) {
                let _ = std::fs::remove_dir_all(&path);
            }
        }
    }
}

fn flock(file: &File, operation: libc::c_int) -> bool {
    // SAFETY: fd 在呼叫期間有效。
    unsafe { libc::flock(file.as_raw_fd(), operation) == 0 }
}

fn names(dir: &Path) -> io::Result<Vec<OsString>> {
    std::fs::read_dir(dir)?.map(|entry| entry.map(|e| e.file_name())).collect()
}

/// 屬於目前使用者、不是連結的目錄；不存在時建立。`private` 時別人不能進入，否則只要求別人不能寫。
fn own_directory(path: &Path, private: bool) -> Outcome {
    match DirBuilder::new().mode(PRIVATE).create(path) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists && path.symlink_metadata().is_err() => return Err(failed(path)(e)),
        _ => {}
    }
    let meta = path.symlink_metadata().map_err(failed(path))?;
    let problem = if meta.is_symlink() {
        "is a symbolic link"
    } else if !meta.is_dir() {
        "is not a directory"
    } else if meta.uid() != my_uid() {
        "is owned by another user"
    } else if !private && meta.mode() & 0o002 != 0 {
        "can be written by other users"
    } else {
        if private && meta.mode() & 0o7777 != PRIVATE {
            std::fs::set_permissions(path, Permissions::from_mode(PRIVATE)).map_err(failed(path))?;
        }
        return Ok(());
    };
    Err(format!("{} {problem}", path.display()))
}

/// `dir` 放在 `path` 最前面；已在最前面時不變。
pub fn prepend(dir: &Path, path: OsString) -> OsString {
    let (dir, path) = (dir.as_os_str().as_bytes(), path.into_vec());
    if path.split(|b| *b == b':').next() == Some(dir) {
        return OsString::from_vec(path);
    }
    let mut out = OsStr::from_bytes(dir).to_os_string();
    out.push(":");
    out.push(OsStr::from_bytes(&path));
    out
}

#[cfg(test)]
mod tests;
