//! 快照目錄：`manifest.json` 與以 SHA-256 命名的檔案原文。目錄 0700、檔案 0600。

use super::{MAX_FILE, Manifest, Version};
use crate::scratchpad::is_own_dir;
use crate::tool::output_limit::store::create_own_dir;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, DirEntry, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

pub(crate) const DIR_NAME: &str = "checkpoints";
const MANIFEST: &str = "manifest.json";
const TEMP_PREFIX: &str = ".tmp-";
const VERSION: u32 = 1;
/// 清單的讀取上限；100 個檢查點遠小於此。
const MAX_MANIFEST: u64 = 64 * 1024 * 1024;

/// 建立 `<sessions>/<id>` 與其下的快照目錄；連結或他人的目錄回錯誤。
pub(super) fn prepare(dir: &Path) -> io::Result<()> {
    let Some(session) = dir.parent() else { return Err(io::Error::other("invalid checkpoint location")) };
    if let Some(sessions) = session.parent() {
        fs::create_dir_all(sessions)?;
    }
    create_own_dir(session)?;
    create_own_dir(dir)
}

/// 讀不到、不是自己的目錄或內容不合格時，當成沒有快照。
pub(super) fn load(dir: &Path) -> Manifest {
    let empty = Manifest { version: VERSION, ..Manifest::default() };
    if !dir.parent().is_some_and(is_own_dir) || !is_own_dir(dir) {
        return empty;
    }
    let read = || -> io::Result<Manifest> {
        let mut text = String::new();
        open_read(&dir.join(MANIFEST))?.take(MAX_MANIFEST).read_to_string(&mut text)?;
        serde_json::from_str(&text).map_err(io::Error::other)
    };
    read().ok().filter(is_valid).unwrap_or(empty)
}

/// 不跟隨連結開啟一般檔案。
fn open_read(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    Ok(file)
}

/// 絕對路徑且不含 `..`。
pub(super) fn is_plain_absolute(path: &Path) -> bool {
    path.is_absolute() && !path.components().any(|c| c == Component::ParentDir)
}

fn is_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// 清單決定還原時寫哪些路徑：路徑與雜湊有一項不合格就整份不用。
fn is_valid(manifest: &Manifest) -> bool {
    let entries = manifest.first.iter().chain(manifest.points.iter().flat_map(|p| &p.files));
    manifest.version == VERSION
        && entries.into_iter().all(|(path, version)| {
            is_plain_absolute(path)
                && match version {
                    Version::File { hash, parent, .. } => is_hash(hash) && is_plain_absolute(parent),
                    Version::Absent { parent } => is_plain_absolute(parent),
                    Version::Skipped(_) => true,
                }
        })
}

pub(super) fn save(dir: &Path, manifest: &Manifest) -> io::Result<()> {
    let text = serde_json::to_vec(manifest).map_err(io::Error::other)?;
    replace(dir, MANIFEST, &text)
}

/// 保存一份內容；已經有相同內容時不重寫。
pub(super) fn put(dir: &Path, hash: &str, bytes: &[u8]) -> io::Result<()> {
    if fs::symlink_metadata(dir.join(hash)).is_ok_and(|m| m.is_file() && m.len() == bytes.len() as u64) {
        return Ok(());
    }
    replace(dir, hash, bytes)
}

/// 讀回一份內容；不在、是連結或雜湊不符時為 `None`。
pub(super) fn get(dir: &Path, hash: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    open_read(&dir.join(hash)).ok()?.take(MAX_FILE + 1).read_to_end(&mut bytes).ok()?;
    (super::capture::hex(&Sha256::digest(&bytes)) == hash).then_some(bytes)
}

/// `version` 引用的快照檔仍在。
pub(super) fn has(dir: &Path, version: &Version) -> bool {
    match version {
        Version::File { hash, .. } => fs::symlink_metadata(dir.join(hash)).is_ok_and(|m| m.is_file()),
        _ => true,
    }
}

/// 暫存檔寫入、`fsync`、改名取代。
fn replace(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let temp: PathBuf = dir.join(format!("{TEMP_PREFIX}{}", Uuid::new_v4()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = options.open(&temp).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temp, dir.join(name))
    });
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

/// 刪除沒有任何版本引用的快照檔。
pub(super) fn sweep(dir: &Path, manifest: &Manifest) -> io::Result<()> {
    let versions = manifest.first.values().chain(manifest.points.iter().flat_map(|p| p.files.values()));
    let used: HashSet<&str> = versions
        .filter_map(|v| match v {
            Version::File { hash, .. } => Some(hash.as_str()),
            _ => None,
        })
        .collect();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_name().to_str().is_some_and(|name| is_hash(name) && !used.contains(name)) {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// 清理時認得的檔案：快照、清單與寫到一半留下的暫存檔。
pub(crate) fn is_own_checkpoint_file(entry: &DirEntry) -> io::Result<bool> {
    let name = entry.file_name();
    let Some(name) = name.to_str() else { return Ok(false) };
    let temp = name.strip_prefix(TEMP_PREFIX).is_some_and(|rest| Uuid::try_parse(rest).is_ok());
    Ok(entry.file_type()?.is_file() && (name == MANIFEST || is_hash(name) || temp))
}
