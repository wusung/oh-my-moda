//! 完整輸出的存檔：`<sessions 目錄>/<session-id>/tool-results/`（FR-294-07）。
//!
//! 不保存 session 時改用暫存目錄下的私有目錄，[`ToolResults`] drop 或行程結束時刪除（見 [`super::cleanup`]）。
//! 目錄 0700、檔案 0600；不覆寫既有檔案，也不經由符號連結寫入。

use super::cleanup;
use crate::scratchpad::is_own_dir;
use crate::subagent::transcript::is_own_subagent_file;
use oh_my_moda_config::permission::resolve::resolve_path;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub mod purge;

pub const DIR_NAME: &str = "tool-results";
pub const SUBAGENTS_DIR_NAME: &str = "subagents";

/// 一份存檔。
#[derive(Debug)]
pub struct Saved {
    pub path: PathBuf,
    pub total_bytes: u64,
    /// 檔案實際保留的量；小於 `total_bytes` 表示超過存檔上限的部分已捨棄。
    pub stored_bytes: u64,
}

/// 一個工作階段的存檔位置；第一次存檔時才建立目錄。
#[derive(Debug)]
pub struct ToolResults {
    parent: PathBuf,
    id: String,
    private: bool,
}

impl ToolResults {
    /// 隨 session 保存，依保留期清理。
    pub fn for_session(sessions_dir: &Path, id: &str) -> Self {
        let parent = std::path::absolute(sessions_dir).unwrap_or_else(|_| sessions_dir.to_path_buf());
        Self { parent, id: id.to_string(), private: false }
    }

    /// 沒有保存的 session（含子代理）：私有暫存目錄。
    pub fn private() -> Self {
        let temp = std::env::temp_dir();
        Self { parent: std::path::absolute(&temp).unwrap_or(temp), id: format!("ommd-{}", Uuid::new_v4()), private: true }
    }

    fn session_dir(&self) -> PathBuf {
        self.parent.join(&self.id)
    }

    /// 以 `write` 寫入新檔並回傳路徑；檔名以 `prefix`（工具名稱）開頭。失敗時不留下檔案。
    pub fn save(&self, prefix: &str, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<PathBuf> {
        let dir = self.session_dir().join(DIR_NAME);
        if !self.private {
            fs::create_dir_all(&self.parent)?;
        }
        for dir in [self.session_dir().as_path(), &dir] {
            if self.private {
                cleanup::register(dir);
            }
            create_own_dir(dir)?;
        }
        let path = dir.join(format!("{prefix}-{}.txt", Uuid::new_v4()));
        if self.private {
            cleanup::register(&path);
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&path)?;
        if let Err(e) = write(&mut file) {
            let _ = fs::remove_file(&path);
            return Err(e);
        }
        Ok(path)
    }

    /// 存檔目錄的實際位置。只解析 sessions 目錄：`<id>` 或 `tool-results` 被換成連結時，
    /// 連結目標不在回傳的位置之內，也就得不到豁免。
    pub(super) fn resolved_dir(&self, cwd: &Path) -> Option<PathBuf> {
        Some(resolve_path(&self.parent, cwd)?.join(&self.id).join(DIR_NAME))
    }

    /// `path` 解析 `..` 與連結後是否為存檔目錄內的一般檔案。
    pub(crate) fn contains_file(&self, path: &Path, cwd: &Path) -> bool {
        let (Some(dir), Some(target)) = (self.resolved_dir(cwd), resolve_path(path, cwd)) else { return false };
        target.starts_with(dir) && fs::symlink_metadata(&target).is_ok_and(|m| m.is_file())
    }
}

impl Drop for ToolResults {
    fn drop(&mut self) {
        if self.private {
            let _ = fs::remove_dir_all(self.session_dir());
        }
    }
}

/// 建立目錄；已存在時必須是自己的目錄（不是連結），並收回他人的權限。
/// 供子代理紀錄檔目錄建立使用（REQ-310 FR-310-30 第 10 點）。
pub(crate) fn create_own_dir(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    match builder.create(dir) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        other => return other,
    }
    if !is_own_dir(dir) {
        return Err(io::Error::other("the tool-results location is not a directory owned by the current user"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::symlink_metadata(dir)?.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            fs::set_permissions(dir, fs::Permissions::from_mode(mode & 0o700))?;
        }
    }
    Ok(())
}

/// `<session 目錄>/<id>/` 內有 ommd 建立的資料（`tool-results` 或 `subagents` 任一是自己的目錄）。
pub fn has_own_data(session_dir: &Path) -> bool {
    is_own_dir(session_dir) && (is_own_dir(&session_dir.join(DIR_NAME)) || is_own_dir(&session_dir.join(SUBAGENTS_DIR_NAME)))
}

/// 保留期清理：刪除 `sessions_dir` 中一個 session 的存檔，回傳是否刪除了任何檔案或目錄。`ommd purge` 用 [`purge::remove`]。
///
/// 只刪 ommd 建立的檔案，之後移除已空的 `tool-results` 與 `subagents` 與 `<id>`；不跟隨符號連結，不認得的內容保留。
/// 一個目錄留有別人的檔案時，另一個目錄仍要清理。
pub fn remove_session_results(sessions_dir: &Path, id: &str) -> io::Result<bool> {
    remove_matching(sessions_dir, id, is_own_file, is_own_subagent_file)
}

/// [`ToolResults::save`] 建立的一般檔案（`tool-results` 目錄內）。
fn is_own_file(entry: &fs::DirEntry) -> io::Result<bool> {
    Ok(entry.file_type()?.is_file() && entry.file_name().to_str().is_some_and(is_result_name))
}

/// 移除 `tool-results` 與 `subagents` 中符合各自 `matches` 的檔案或連結（不含目錄），
/// 之後移除已空的目錄；最後 `<id>` 空了才移除。一個目錄留有別人的檔案時，
/// 另一個目錄仍要清理。
fn remove_matching(
    sessions_dir: &Path,
    id: &str,
    tool_matches: impl Fn(&fs::DirEntry) -> io::Result<bool>,
    subagent_matches: impl Fn(&fs::DirEntry) -> io::Result<bool>,
) -> io::Result<bool> {
    let session_dir = sessions_dir.join(id);
    // `id` 必須是單一目錄名稱，不能指向 sessions 目錄本身或外部。
    if Path::new(id).file_name() != Some(id.as_ref()) || !has_own_data(&session_dir) {
        return Ok(false);
    }
    let mut removed = false;
    removed |= clear_dir(&session_dir.join(DIR_NAME), &tool_matches)?;
    removed |= clear_dir(&session_dir.join(SUBAGENTS_DIR_NAME), &subagent_matches)?;
    // 最後 `<id>` 空了才移除。
    if fs::read_dir(&session_dir)?.next().is_none() {
        removed |= ignore_missing(fs::remove_dir(&session_dir))?;
    }
    Ok(removed)
}

/// 清理單一目錄：刪除符合 `matches` 的檔案或連結，若目錄已空則移除目錄本身。
fn clear_dir<F>(dir: &Path, matches: F) -> io::Result<bool>
where
    F: Fn(&fs::DirEntry) -> io::Result<bool>,
{
    let mut removed = false;
    let Ok(entries) = fs::read_dir(dir) else { return Ok(false) };
    for entry in entries.flatten() {
        if matches(&entry)? {
            removed |= ignore_missing(fs::remove_file(entry.path()))?;
        }
    }
    // 只刪自己的目錄：若目錄內沒有任何內容，移除已空的目錄。
    if fs::read_dir(dir)?.next().is_none() {
        removed |= ignore_missing(fs::remove_dir(dir))?;
    }
    Ok(removed)
}

/// 並行的清理可能已先刪除。
fn ignore_missing(result: io::Result<()>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// [`ToolResults::save`] 產生的檔名：`<工具>-<uuid>.txt`。
fn is_result_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".txt") else { return false };
    let Some(at) = stem.len().checked_sub(uuid::fmt::Hyphenated::LENGTH) else { return false };
    stem.is_char_boundary(at) && stem[..at].len() > 1 && stem[..at].ends_with('-') && Uuid::try_parse(&stem[at..]).is_ok()
}

#[cfg(all(test, unix))]
mod tests;
