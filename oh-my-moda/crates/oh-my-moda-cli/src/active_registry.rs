//! ommd 行程登記工作目錄（D-187）。
//!
//! D-187 讓 ommd 不可被其他行程讀取 `/proc/<pid>/{cwd,exe,fd}`，清理腳本（`tmp_gc.py`、`wt-cleanup.sh`）因此改讀本登記判斷目錄使用中。
//! 登記檔：`~/.local/state/oh-my-moda/active/<pid>`，內容兩行：`<pid_start>\t<cwd>\n` 與 `<pid_start>\t<exe>\n`（exe 為 `current_exe()`，即 `/proc/self/exe` 的真實路徑）。
//! `pid_start` 為 `/proc/self/stat` 第 22 欄（起始時間），腳本以它排除 pid 被重用的情形。
//! 寫入失敗只印一行警告；正常返回與 SIGTERM 時刪除；無法攔截的結束（SIGKILL、`process::exit`）留下殘檔，腳本以 pid 存活與 `pid_start` 判定為不使用。

use std::ffi::CString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// 登記目錄：`${XDG_STATE_HOME:-$HOME/.local/state}/oh-my-moda/active`（XDG 規範：非絕對路徑的 `XDG_STATE_HOME` 忽略）。
/// 兩者都沒有時回 `None`。清理腳本（`scripts/py/ommd_active.py`）採用相同規則。
pub fn dir() -> Option<PathBuf> {
    let state = match std::env::var_os("XDG_STATE_HOME") {
        Some(v) if Path::new(&v).is_absolute() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".local/state"),
    };
    Some(state.join("oh-my-moda/active"))
}

/// `/proc/self/stat` 的文字 → 第 22 欄（starttime）。comm 可含空白與括號，所以從最後一個 `)` 之後計算；其後第一欄是第 3 欄。
pub fn parse_stat_start(stat: &str) -> Option<u64> {
    stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()
}

/// 登記檔內容：先 cwd 列、後 exe 列，每列 `<pid_start>\t<路徑>\n`。
pub fn format_entry(pid_start: u64, cwd: &Path, exe: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    let mut out = Vec::new();
    for path in [cwd, exe] {
        out.extend_from_slice(format!("{pid_start}\t").as_bytes());
        out.extend_from_slice(path.as_os_str().as_bytes());
        out.push(b'\n');
    }
    out
}

/// 寫入 `<dir>/<pid>`；目錄不存在時建立。回傳登記檔路徑。
pub fn register_in(dir: &Path, pid: u32, pid_start: u64, cwd: &Path, exe: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(pid.to_string());
    fs::write(&path, format_entry(pid_start, cwd, exe))?;
    Ok(path)
}

/// 刪除 pid 已不存在、或 `pid_start` 不符（pid 被重用）的殘檔。`process::exit` 與 SIGKILL 不會刪除登記，由下一次啟動清理。
pub fn prune_stale(dir: &Path) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for entry in read.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let line = fs::read_to_string(entry.path()).unwrap_or_default();
        let recorded = line.split('\t').next().and_then(|s| s.trim().parse::<u64>().ok());
        let live = fs::read_to_string(format!("/proc/{pid}/stat")).ok().and_then(|s| parse_stat_start(&s));
        if recorded.is_none() || live != recorded {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// 改寫登記 cwd 所需的資料：登記檔路徑、pid_start、exe（啟動後不變）。
static REGISTRATION: OnceLock<(PathBuf, u64, PathBuf)> = OnceLock::new();

/// 以新的 cwd 改寫登記檔（pid_start 與 exe 不變）。格式完整寫入；失敗時改寫成無法解析的內容，讓清理腳本失敗關閉。
pub fn rewrite_entry(path: &Path, pid_start: u64, cwd: &Path, exe: &Path) -> io::Result<()> {
    fs::write(path, format_entry(pid_start, cwd, exe))
}

/// 登記改寫失敗時的標記：清理腳本讀到格式錯誤即退出 1，不刪除任何目錄。
pub fn fail_closed(path: &Path) {
    let _ = fs::write(path, b"unparseable\n");
}

/// `cwd_observer` 的觀察者：目前目錄改變（EnterWorktree、ExitWorktree、`--worktree`）時更新登記。
/// 寫入失敗只印一行警告，並把登記改成失敗關閉的內容。
pub fn on_cwd_change(cwd: &Path) {
    let Some((path, pid_start, exe)) = REGISTRATION.get() else { return };
    if let Err(e) = rewrite_entry(path, *pid_start, cwd, exe) {
        fail_closed(path);
        let _ = std::io::Write::write_fmt(
            &mut std::io::stderr(),
            format_args!("Warning: could not update the working directory registered for cleanup tools: {e}\n"),
        );
    }
}

/// 持有期間登記有效；離開作用域時刪除登記檔。
pub struct Entry {
    path: PathBuf,
}

impl Drop for Entry {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

static TERM_PATH: OnceLock<CString> = OnceLock::new();
static OLD_TERM: OnceLock<libc::sigaction> = OnceLock::new();

/// SIGTERM：刪除登記檔後交回原處置。只用 async-signal-safe 的呼叫（unlink、sigaction、raise）。
extern "C" fn on_term(sig: libc::c_int) {
    if let Some(path) = TERM_PATH.get() {
        // SAFETY: unlink 為 async-signal-safe；路徑在安裝時已建立且不再改動。
        unsafe { libc::unlink(path.as_ptr()) };
    }
    if let Some(old) = OLD_TERM.get() {
        // SAFETY: sigaction／raise 為 async-signal-safe；處理函式返回後訊號依原處置送達。
        unsafe {
            libc::sigaction(sig, old, std::ptr::null_mut());
            libc::raise(sig);
        }
    }
}

/// 安裝 SIGTERM 處理函式；原本忽略時不接管。與 `bottom_bar::term` 的處理函式互相銜接：後裝者記下前者為舊處置。
fn trap_term(path: CString) {
    let _ = TERM_PATH.set(path);
    // SAFETY: sigaction 以零初始化後填入處理函式。
    unsafe {
        let mut old: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(libc::SIGTERM, std::ptr::null(), &mut old) != 0 || old.sa_sigaction == libc::SIG_IGN {
            return;
        }
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = on_term as *const () as libc::sighandler_t;
        libc::sigemptyset(&mut action.sa_mask);
        if libc::sigaction(libc::SIGTERM, &action, std::ptr::null_mut()) == 0 {
            let _ = OLD_TERM.set(old);
        }
    }
}

/// 登記本行程的工作目錄並安裝 SIGTERM 清除。失敗只印一行警告，回 `None`（不中止）。
#[cfg(target_os = "linux")]
pub fn enroll() -> Option<Entry> {
    let result = (|| -> io::Result<PathBuf> {
        let root = dir().ok_or_else(|| io::Error::other("沒有 HOME"))?;
        let start = std::fs::read_to_string("/proc/self/stat")
            .ok()
            .and_then(|s| parse_stat_start(&s))
            .ok_or_else(|| io::Error::other("讀不到 /proc/self/stat"))?;
        let cwd = std::env::current_dir()?;
        let exe = std::env::current_exe()?;
        prune_stale(&root);
        let path = register_in(&root, std::process::id(), start, &cwd, &exe)?;
        let _ = REGISTRATION.set((path.clone(), start, exe));
        Ok(path)
    })();
    match result {
        Ok(path) => {
            if let Ok(c) = CString::new(path.as_os_str().as_encoded_bytes()) {
                trap_term(c);
            }
            oh_my_moda_agent::cwd_observer::install(on_cwd_change);
            Some(Entry { path })
        }
        Err(e) => {
            // 不用 `eprintln!`：stderr 已關閉時會 panic。
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("Warning: could not register this process's working directory for cleanup tools: {e}\n"),
            );
            None
        }
    }
}

/// 沒有 `/proc` 的平台不登記，也不警告。
#[cfg(not(target_os = "linux"))]
pub fn enroll() -> Option<Entry> {
    None
}

#[cfg(test)]
mod tests;
