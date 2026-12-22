//! 執行檔替換（FR-072-08、NFR-072-02）：任何時點中斷，`ommd` 都能啟動。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;

/// 與執行檔同目錄的暫存檔；離開作用域時刪除（已改名則不存在，不影響）。
pub(super) struct TempFile(PathBuf);

impl TempFile {
    pub(super) fn beside(exe: &Path, kind: &str) -> Self {
        TempFile(exe.with_file_name(format!(".ommd-update-{}.{kind}.tmp", process::id())))
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// 新檔沿用現行檔的權限並確保可執行，然後 fsync。
pub(super) fn prepare_new_binary(exe: &Path, new: &Path) -> io::Result<()> {
    // 設定權限前先開檔：沿用唯讀權限後就不能再以寫入模式開啟。
    let file = fs::OpenOptions::new().write(true).open(new)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(exe)?.permissions().mode() & 0o777;
        // 擁有者一定可執行；群組與其他人可讀者也可執行。
        let mode = mode | 0o100 | ((mode & 0o444) >> 2);
        file.set_permissions(fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    let _ = exe;
    file.sync_all()
}

/// 備份現行檔為 `.prev`，再以一次 rename 用新檔覆蓋；現行檔的路徑在過程中一直存在。
/// 備份失敗時不替換。
#[cfg(unix)]
pub(super) fn atomic_replace_with_backup(exe: &Path, new: &Path, prev: &Path) -> io::Result<()> {
    let had_prev = prev.exists();
    backup_current(exe, prev)?;
    if let Err(e) = fs::rename(new, exe) {
        if !had_prev {
            let _ = fs::remove_file(prev);
        }
        return Err(e);
    }
    sync_parent(exe);
    Ok(())
}

/// 複製現行檔（含權限）到暫存檔並 fsync，再改名為 `.prev`；不動現行檔。
#[cfg(unix)]
fn backup_current(exe: &Path, prev: &Path) -> io::Result<()> {
    let temp = TempFile::beside(exe, "prev");
    fs::copy(exe, temp.path())?;
    fs::File::open(temp.path())?.sync_all()?;
    fs::rename(temp.path(), prev)?;
    sync_parent(exe);
    Ok(())
}

/// Windows 不能覆蓋執行中的檔案：現行檔改名為 `.prev`，新檔改名為現行檔，失敗時還原。
#[cfg(not(unix))]
pub(super) fn atomic_replace_with_backup(exe: &Path, new: &Path, prev: &Path) -> io::Result<()> {
    fs::rename(exe, prev)?;
    if let Err(e) = fs::rename(new, exe) {
        let _ = fs::rename(prev, exe);
        return Err(e);
    }
    sync_parent(exe);
    Ok(())
}

/// fsync 父目錄，使更名持久化。
fn sync_parent(path: &Path) {
    if let Some(Ok(dir)) = path.parent().map(fs::File::open) {
        let _ = dir.sync_all();
    }
}

#[cfg(all(test, unix))]
mod tests;
