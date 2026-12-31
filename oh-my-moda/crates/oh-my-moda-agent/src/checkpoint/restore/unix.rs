//! 以目錄 fd 寫入與刪除。

use super::{Outcome, Skip};
use crate::nofollow::open_in;
use std::ffi::{CStr, CString, OsStr};
use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use uuid::Uuid;

/// `content` 為 `None` 時刪除 `parent` 內的同名檔案。
pub(super) fn apply(path: &Path, parent: &Path, content: Option<(&[u8], u32)>, checked: &mut dyn FnMut(&Path)) -> Outcome {
    let mut run = || -> io::Result<Outcome> {
        let name = c_name(path.file_name().ok_or(ErrorKind::InvalidInput)?)?;
        let dir = match open_in("/", parent) {
            Ok(dir) => dir,
            Err(e) if e.kind() == ErrorKind::NotFound && content.is_none() => return Ok(Outcome::Done),
            Err(e) if e.kind() == ErrorKind::NotFound => create_dirs(parent)?,
            Err(e) => return Err(e),
        };
        let exists = match inspect(&dir, &name)? {
            Found::Missing => false,
            Found::Writable => true,
            Found::Refused(outcome) => return Ok(outcome),
        };
        checked(path);
        match content {
            Some((bytes, mode)) => write(&dir, &name, bytes, mode)?,
            None if exists => check(unsafe { libc::unlinkat(dir.as_raw_fd(), name.as_ptr(), 0) })?,
            None => {}
        }
        Ok(Outcome::Done)
    };
    run().unwrap_or_else(|e| match e.kind() {
        ErrorKind::Interrupted => Outcome::Skip(Skip::Symlink),
        _ => Outcome::Failed(e.to_string()),
    })
}

enum Found {
    Missing,
    Writable,
    Refused(Outcome),
}

/// 目標必須是自己的、可寫的、只有一個名字的一般檔案。改名取代不受檔案的唯讀權限限制，所以要另外檢查。
fn inspect(dir: &File, name: &CStr) -> io::Result<Found> {
    // SAFETY: stat 全為整數，零值有效；fd 與 C 字串在呼叫期間有效。
    let mut stat: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatat(dir.as_raw_fd(), name.as_ptr(), &mut stat, libc::AT_SYMLINK_NOFOLLOW) } != 0 {
        let e = io::Error::last_os_error();
        return if e.kind() == ErrorKind::NotFound { Ok(Found::Missing) } else { Err(e) };
    }
    let refused = match stat.st_mode & libc::S_IFMT {
        libc::S_IFLNK => Some(Outcome::Skip(Skip::Symlink)),
        libc::S_IFREG if stat.st_nlink > 1 => Some(Outcome::Skip(Skip::HardLink)),
        libc::S_IFREG if stat.st_uid != unsafe { libc::getuid() } => Some(Outcome::Failed("owned by another user".into())),
        libc::S_IFREG => None,
        _ => Some(Outcome::Skip(Skip::Unreadable)),
    };
    if let Some(outcome) = refused {
        return Ok(Found::Refused(outcome));
    }
    check(unsafe { libc::faccessat(dir.as_raw_fd(), name.as_ptr(), libc::W_OK, 0) })?;
    Ok(Found::Writable)
}

/// 暫存檔寫入、設權限、`fsync`、改名取代，全部相對於同一個目錄 fd。
fn write(dir: &File, name: &CStr, bytes: &[u8], mode: u32) -> io::Result<()> {
    let temp = c_name(OsStr::new(&format!(".ommd-restore-{}", Uuid::new_v4())))?;
    let flags = libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: fd 與 C 字串在呼叫期間有效；成功時回傳新的 fd，由 File 接手。
    let mut file = match unsafe { libc::openat(dir.as_raw_fd(), temp.as_ptr(), flags, 0o600) } {
        -1 => return Err(io::Error::last_os_error()),
        fd => unsafe { File::from_raw_fd(fd) },
    };
    let written = (|| {
        file.write_all(bytes)?;
        check(unsafe { libc::fchmod(file.as_raw_fd(), (mode & 0o777) as libc::mode_t) })?;
        file.sync_all()?;
        check(unsafe { libc::renameat(dir.as_raw_fd(), temp.as_ptr(), dir.as_raw_fd(), name.as_ptr()) })
    })();
    if written.is_err() {
        unsafe { libc::unlinkat(dir.as_raw_fd(), temp.as_ptr(), 0) };
    }
    written
}

/// 從還在的那一層逐層建立，每層都不跟隨連結。
fn create_dirs(parent: &Path) -> io::Result<File> {
    let mut missing = Vec::new();
    let mut base = parent;
    let mut dir = loop {
        match open_in("/", base) {
            Ok(dir) => break dir,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                missing.push(base.file_name().ok_or(ErrorKind::InvalidInput)?);
                base = base.parent().ok_or(ErrorKind::InvalidInput)?;
            }
            Err(e) => return Err(e),
        }
    };
    for name in missing.into_iter().rev() {
        let name = c_name(name)?;
        if unsafe { libc::mkdirat(dir.as_raw_fd(), name.as_ptr(), 0o777) } != 0 {
            let e = io::Error::last_os_error();
            if e.kind() != ErrorKind::AlreadyExists {
                return Err(e);
            }
        }
        let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
        // SAFETY: 同上。
        dir = match unsafe { libc::openat(dir.as_raw_fd(), name.as_ptr(), flags) } {
            -1 => return Err(ErrorKind::Interrupted.into()),
            fd => unsafe { File::from_raw_fd(fd) },
        };
    }
    Ok(dir)
}

fn c_name(name: &OsStr) -> io::Result<CString> {
    Ok(CString::new(name.as_bytes())?)
}

fn check(result: libc::c_int) -> io::Result<()> {
    if result == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}
