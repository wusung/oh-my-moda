//! 執行檔替換（FR-072-08、NFR-072-02）：任何時點中斷，`ommd` 都能啟動。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicPtr, Ordering};

#[cfg(unix)]
use libc;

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

/// 目前正在操作的暫存檔路徑，供 SIGINT 處理器在被中斷時清除。
/// 只在下載期間設定；替換成功後清除，失敗時由 TempFile::Drop 負責刪除檔案。
#[cfg(unix)]
static CURRENT_TEMP: AtomicPtr<PathBuf> = AtomicPtr::new(std::ptr::null_mut());

/// SIGINT 處理器：刪除自己的暫存檔，以非零結束。
#[cfg(unix)]
extern "C" fn sigint_handler(_signum: libc::c_int) {
    let ptr = CURRENT_TEMP.load(Ordering::Relaxed);
    if !ptr.is_null() {
        let path = unsafe { &*ptr };
        let _ = fs::remove_file(path);
    }
    unsafe { libc::_exit(2); }
}

/// 安裝 SIGINT 處理器，讓 `ommd update` 被 Ctrl+C 中斷時刪除自己的暫存檔。
#[cfg(unix)]
pub(super) fn install_sigint_handler() {
    unsafe { libc::signal(libc::SIGINT, sigint_handler as *const () as usize) };
}

#[cfg(not(unix))]
pub(super) fn install_sigint_handler() {}

/// 註冊目前的暫存檔路徑，供 SIGINT 處理器清除。
#[cfg(unix)]
pub(super) fn set_current_temp(path: &Path) {
    let ptr = Box::into_raw(Box::new(path.to_path_buf()));
    let old = CURRENT_TEMP.swap(ptr, Ordering::Relaxed);
    if !old.is_null() {
        drop(unsafe { Box::from_raw(old) });
    }
}

/// 解除暫存檔註冊（替換成功後呼叫）。
#[cfg(unix)]
pub(super) fn clear_current_temp() {
    let ptr = CURRENT_TEMP.swap(std::ptr::null_mut(), Ordering::Relaxed);
    if !ptr.is_null() {
        drop(unsafe { Box::from_raw(ptr) });
    }
}

#[cfg(not(unix))]
pub(super) fn set_current_temp(_path: &Path) {}

#[cfg(not(unix))]
pub(super) fn clear_current_temp() {}

/// 檢查作業系統中 PID 是否仍在執行（Linux：`/proc/<pid>` 是否存在）。
#[cfg(unix)]
fn pid_alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(not(unix))]
fn pid_alive(_pid: u32) -> bool {
    false
}

/// 清除同目錄中符合 `.ommd-update-<pid>.new.tmp` 格式、且 PID 已不存在的舊暫存檔。
/// 不動非本格式的檔案，也不動 PID 仍在執行（另一個更新進行中）的暫存檔。
pub(super) fn clear_stale_temps(dir: &Path) -> io::Result<()> {
    let own_pid = process::id();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = match name.to_str() {
            Some(s) => s,
            None => continue,
        };
        // 檔名格式：.ommd-update-<pid>.new.tmp
        let Some(rest) = name_str.strip_prefix(".ommd-update-") else {
            continue;
        };
        let Some((pid_str, suffix)) = rest.split_once('.') else {
            continue;
        };
        if suffix != "new.tmp" {
            continue;
        }
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };
        if pid == own_pid {
            continue;
        }
        if pid_alive(pid) {
            continue;
        }
        let _ = fs::remove_file(entry.path());
    }
    Ok(())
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
