//! 讀取一個檔案目前的版本。

use super::{MAX_FILE, Skip, Version};
use sha2::{Digest, Sha256};
use std::fs::{self, Metadata, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// 大小、修改時間（秒、奈秒）與權限；unix 另含 `ctime`、`ino`、`dev`，`cp -p`、`touch -r` 換掉內容也看得出來。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stamp {
    size: u64,
    modified: (i64, i64),
    mode: u32,
    /// `ctime`（秒、奈秒）、`ino`、`dev`；非 unix 為 0。
    identity: (i64, i64, u64, u64),
}

/// 只給一般檔案；其他情形每次都重新判定。
pub(super) fn stamp(path: &Path) -> Option<Stamp> {
    let meta = fs::symlink_metadata(path).ok().filter(|m| m.is_file() && links(m) == 1)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let identity = (meta.ctime(), meta.ctime_nsec(), meta.ino(), meta.dev());
        Some(Stamp { size: meta.len(), modified: (meta.mtime(), meta.mtime_nsec()), mode: mode(&meta), identity })
    }
    #[cfg(not(unix))]
    {
        let since = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
        Some(Stamp { size: meta.len(), modified: (since.as_secs() as i64, i64::from(since.subsec_nanos())), mode: mode(&meta), identity: (0, 0, 0, 0) })
    }
}

/// `keep` 保存內容（雜湊、位元組）；保存失敗回傳錯誤。
pub(super) fn capture(path: &Path, keep: impl FnOnce(&str, &[u8]) -> io::Result<()>) -> io::Result<Version> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Ok(Version::Skipped(Skip::Unreadable));
    };
    let parent = real_dir(parent);
    let target = parent.join(name);
    let meta = match fs::symlink_metadata(&target) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Version::Absent { parent }),
        Err(_) => return Ok(Version::Skipped(Skip::Unreadable)),
    };
    let skip = if meta.file_type().is_symlink() {
        Some(Skip::Symlink)
    } else if !meta.is_file() {
        Some(Skip::Unreadable)
    } else if links(&meta) > 1 {
        Some(Skip::HardLink)
    } else if meta.len() > MAX_FILE {
        Some(Skip::TooLarge)
    } else {
        None
    };
    if let Some(skip) = skip {
        return Ok(Version::Skipped(skip));
    }
    let bytes = match read(&target) {
        Ok(bytes) if bytes.len() as u64 > MAX_FILE => return Ok(Version::Skipped(Skip::TooLarge)),
        Ok(bytes) => bytes,
        Err(_) => return Ok(Version::Skipped(Skip::Unreadable)),
    };
    let hash = hex(&Sha256::digest(&bytes));
    keep(&hash, &bytes)?;
    Ok(Version::File { hash, size: bytes.len() as u64, mode: mode(&meta), parent })
}

/// 解析連結後的目錄；不存在的部分照原樣接在最近的既有目錄後。
fn real_dir(dir: &Path) -> PathBuf {
    for base in dir.ancestors() {
        if let Ok(real) = base.canonicalize() {
            return real.join(dir.strip_prefix(base).unwrap_or(Path::new("")));
        }
    }
    dir.to_path_buf()
}

/// 不跟隨連結，也不在 FIFO 上停住；最多讀到上限多 1 個位元組。
fn read(path: &Path) -> io::Result<Vec<u8>> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn links(meta: &Metadata) -> u64 {
    #[cfg(unix)]
    {
        std::os::unix::fs::MetadataExt::nlink(meta)
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        1
    }
}

fn mode(meta: &Metadata) -> u32 {
    #[cfg(unix)]
    {
        std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o777
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        0o600
    }
}
