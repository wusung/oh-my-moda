//! ommd 行程登記工作目錄（D-187）。
//!
//! D-187 讓 ommd 不可被其他行程讀取 `/proc/<pid>/{cwd,exe,fd}`，清理腳本（`tmp_gc.py`、`wt-cleanup.sh`）因此改讀本登記判斷目錄使用中。
//! 登記檔：`~/.local/state/oh-my-moda/active/<pid>`，每行 `<pid_start>\t<路徑>\n`：啟動時的 cwd、exe（`current_exe()`，即 `/proc/self/exe` 的真實路徑），
//! 之後是執行期間進入過的目錄（EnterWorktree、ExitWorktree、`--worktree`，含子代理）。
//! 目錄只增不減：行程自己的 cwd 不隨 EnterWorktree 改變，主 session 與各子代理也可能同時在不同目錄；多保留到行程結束，不會誤刪。
//! `pid_start` 為 `/proc/self/stat` 第 22 欄（起始時間），腳本以它排除 pid 被重用的情形。
//! 寫入失敗只印一行警告；行程結束（`main` 返回、`process::exit`）與 SIGTERM 時刪除；無法攔截的結束（SIGKILL）留下殘檔，腳本以 pid 存活與 `pid_start` 判定為不使用。

use std::ffi::CString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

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

/// 登記檔內容：每個路徑一行 `<pid_start>\t<路徑>\n`。
pub fn format_entry(pid_start: u64, paths: &[PathBuf]) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    let mut out = Vec::new();
    for path in paths {
        out.extend_from_slice(format!("{pid_start}\t").as_bytes());
        out.extend_from_slice(path.as_os_str().as_bytes());
        out.push(b'\n');
    }
    out
}

/// 寫入 `<dir>/<pid>`；目錄不存在時建立。回傳登記檔路徑。
pub fn register_in(dir: &Path, pid: u32, pid_start: u64, paths: &[PathBuf]) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(pid.to_string());
    fs::write(&path, format_entry(pid_start, paths))?;
    Ok(path)
}

/// 刪除 pid 已不存在、或 `pid_start` 不符（pid 被重用）的殘檔；行程仍在而內容無法解析的保留（清理腳本據此不刪除任何目錄）。
/// SIGKILL 不會刪除登記，由下一次啟動清理。
pub fn prune_stale(dir: &Path) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for entry in read.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let line = fs::read_to_string(entry.path()).unwrap_or_default();
        let recorded = line.split('\t').next().and_then(|s| s.trim().parse::<u64>().ok());
        let live = fs::read_to_string(format!("/proc/{pid}/stat")).ok().and_then(|s| parse_stat_start(&s));
        if live.is_none() || (recorded.is_some() && live != recorded) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// 本行程的登記；`paths` 為已登記的全部路徑。
struct Registration {
    file: PathBuf,
    pid_start: u64,
    paths: Vec<PathBuf>,
}

impl Registration {
    /// 加入 `dir` 並改寫登記檔。失敗時改寫成無法解析的內容：清理腳本讀到格式錯誤即不刪除任何目錄。
    fn add(&mut self, dir: &Path) -> io::Result<()> {
        if self.paths.iter().any(|p| p == dir) {
            return Ok(());
        }
        self.paths.push(dir.to_path_buf());
        fs::write(&self.file, format_entry(self.pid_start, &self.paths)).inspect_err(|_| {
            let _ = fs::write(&self.file, b"unparseable\n");
        })
    }
}

static REGISTRATION: Mutex<Option<Registration>> = Mutex::new(None);

/// `cwd_observer` 的觀察者。寫入失敗只印一行警告。
fn on_enter(dir: &Path) {
    let mut current = REGISTRATION.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(Err(e)) = current.as_mut().map(|r| r.add(dir)) {
        let _ = std::io::Write::write_fmt(
            &mut std::io::stderr(),
            format_args!("Warning: could not update the working directory registered for cleanup tools: {e}\n"),
        );
    }
}

static TERM_PATH: OnceLock<CString> = OnceLock::new();
static OLD_TERM: OnceLock<libc::sigaction> = OnceLock::new();

/// 刪除登記檔；只用 async-signal-safe 的呼叫。
extern "C" fn unlink_entry() {
    if let Some(path) = TERM_PATH.get() {
        // SAFETY: unlink 為 async-signal-safe；路徑在安裝時已建立且不再改動。
        unsafe { libc::unlink(path.as_ptr()) };
    }
}

/// SIGTERM：刪除登記檔後交回原處置。只用 async-signal-safe 的呼叫（unlink、sigaction、raise）。
extern "C" fn on_term(sig: libc::c_int) {
    unlink_entry();
    if let Some(old) = OLD_TERM.get() {
        // SAFETY: sigaction／raise 為 async-signal-safe；處理函式返回後訊號依原處置送達。
        unsafe {
            libc::sigaction(sig, old, std::ptr::null_mut());
            libc::raise(sig);
        }
    }
}

/// 結束時刪除登記檔：許多路徑以 `process::exit` 結束，不會執行 `Drop`，所以用 `atexit`。
/// 另外安裝 SIGTERM 處理函式；原本忽略時不接管。與 `bottom_bar::term` 的處理函式互相銜接：後裝者記下前者為舊處置。
fn remove_on_exit(path: CString) {
    let _ = TERM_PATH.set(path);
    // SAFETY: 處理函式只讀取已建立的靜態資料；登記失敗時留下殘檔，由下一次啟動清理。
    unsafe { libc::atexit(unlink_entry) };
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

/// 登記本行程的工作目錄並安裝 SIGTERM 清除。失敗只印一行警告，不中止。
#[cfg(target_os = "linux")]
pub fn enroll() {
    let result = (|| -> io::Result<PathBuf> {
        let root = dir().ok_or_else(|| io::Error::other("沒有 HOME"))?;
        let start = std::fs::read_to_string("/proc/self/stat")
            .ok()
            .and_then(|s| parse_stat_start(&s))
            .ok_or_else(|| io::Error::other("讀不到 /proc/self/stat"))?;
        let paths = vec![std::env::current_dir()?, std::env::current_exe()?];
        prune_stale(&root);
        let path = register_in(&root, std::process::id(), start, &paths)?;
        *REGISTRATION.lock().unwrap_or_else(|e| e.into_inner()) = Some(Registration { file: path.clone(), pid_start: start, paths });
        Ok(path)
    })();
    match result {
        Ok(path) => {
            if let Ok(c) = CString::new(path.as_os_str().as_encoded_bytes()) {
                remove_on_exit(c);
            }
            oh_my_moda_agent::cwd_observer::install(on_enter);
        }
        Err(e) => {
            // 不用 `eprintln!`：stderr 已關閉時會 panic。
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr(),
                format_args!("Warning: could not register this process's working directory for cleanup tools: {e}\n"),
            );
        }
    }
}

/// 沒有 `/proc` 的平台不登記，也不警告。
#[cfg(not(target_os = "linux"))]
pub fn enroll() {}

#[cfg(test)]
mod tests;
