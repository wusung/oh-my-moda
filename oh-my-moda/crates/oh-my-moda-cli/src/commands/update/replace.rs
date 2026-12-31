//! 執行檔替換（FR-072-08、NFR-072-02）：任何時點中斷，`ommd` 都能啟動。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
#[cfg(unix)]
use std::sync::atomic::{AtomicPtr, Ordering};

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

/// 目前正在下載的暫存檔路徑（NUL 結尾），供 SIGINT 處理器刪除。
/// 指向的字串刻意不釋放：處理器可能正在讀取；每次更新只有一筆。
#[cfg(unix)]
static CURRENT_TEMP: AtomicPtr<libc::c_char> = AtomicPtr::new(std::ptr::null_mut());

/// SIGINT 處理器：刪除自己的暫存檔，以非零結束。只用可在訊號處理器內呼叫的函式。
#[cfg(unix)]
extern "C" fn sigint_handler(_signum: libc::c_int) {
    let path = CURRENT_TEMP.load(Ordering::Acquire);
    if !path.is_null() {
        unsafe { libc::unlink(path) };
    }
    unsafe { libc::_exit(2) };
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
    use std::os::unix::ffi::OsStrExt;
    if let Ok(path) = std::ffi::CString::new(path.as_os_str().as_bytes()) {
        CURRENT_TEMP.store(path.into_raw(), Ordering::Release);
    }
}

/// 解除暫存檔註冊（替換成功後呼叫）。
#[cfg(unix)]
pub(super) fn clear_current_temp() {
    CURRENT_TEMP.store(std::ptr::null_mut(), Ordering::Release);
}

#[cfg(not(unix))]
pub(super) fn set_current_temp(_path: &Path) {}

#[cfg(not(unix))]
pub(super) fn clear_current_temp() {}

/// PID 是否仍在執行；無法確定時回傳 true（不刪別人的檔案）。
#[cfg(unix)]
fn pid_alive(pid: u32) -> bool {
    match libc::pid_t::try_from(pid) {
        // 訊號 0 只檢查行程是否存在；只有 ESRCH 表示不存在（EPERM 是別的使用者的行程）。
        Ok(pid) if pid > 0 => {
            let found = unsafe { libc::kill(pid, 0) } == 0;
            found || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
        }
        _ => true,
    }
}

/// 沒有可靠的檢查方式：一律視為仍在執行，不清理。
#[cfg(not(unix))]
fn pid_alive(_pid: u32) -> bool {
    true
}

/// 清除同目錄中符合 `.ommd-update-<pid>.new.tmp` 格式、且 PID 已不存在的舊暫存檔。
/// 不動非本格式的檔案，也不動 PID 仍在執行（另一個更新進行中）的暫存檔。
/// 盡力而為：讀不到目錄或刪不掉時略過，不影響更新。
pub(super) fn clear_stale_temps(dir: &Path) {
    let own_pid = process::id();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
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
