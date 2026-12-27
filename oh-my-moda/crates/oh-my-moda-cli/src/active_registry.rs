//! ommd 行程登記工作目錄（D-187）。
//!
//! D-187 讓 ommd 不可被其他行程讀取 `/proc/<pid>/{cwd,exe,fd}`，清理腳本（`tmp_gc.py`、`wt-cleanup.sh`）因此改讀本登記判斷目錄使用中。
//! 登記檔：`~/.local/state/oh-my-moda/active/<pid>`，每行 `<pid_start>\t<路徑>\n`：啟動時的 cwd、exe（`current_exe()`，即 `/proc/self/exe` 的真實路徑），
//! 之後是執行期間進入過的目錄（EnterWorktree、ExitWorktree、`--worktree`，含子代理）。
//! 目錄只增不減：行程自己的 cwd 不隨 EnterWorktree 改變，主 session 與各子代理也可能同時在不同目錄；多保留到行程結束，不會誤刪。
//! `pid_start` 為 `/proc/self/stat` 第 22 欄（起始時間），腳本以它排除 pid 被重用的情形。
//! 只在 Linux 編譯（`lib.rs`）：其他平台沒有 `/proc`，不登記，也不警告。
//! 寫入失敗只印一行警告；行程結束（`main` 返回、`process::exit`）時刪除登記檔，以及本行程建立、已為空的登記目錄；被訊號結束時留下殘檔，腳本以 pid 存活與 `pid_start` 判定為不使用。

use std::ffi::CString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Mutex, Once};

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
/// 另一個行程結束時會由深到淺刪除它建立的空目錄（`remove_created_dirs`）；背景會話的父行程正好在此時結束。
/// 目錄可能在任一步之間消失：寫檔或建上層目錄回 `NotFound`；`create_dir_all` 建立時目錄還在、回頭確認時已被刪，回 `AlreadyExists`。
/// 兩者都重試，每次讓出 1 毫秒，等對方刪完。
pub fn register_in(dir: &Path, pid: u32, pid_start: u64, paths: &[PathBuf]) -> io::Result<PathBuf> {
    const ATTEMPTS: u32 = 200;
    let path = dir.join(pid.to_string());
    let body = format_entry(pid_start, paths);
    let mut attempt = 1;
    loop {
        match fs::create_dir_all(dir).and_then(|()| fs::write(&path, &body)) {
            Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::AlreadyExists) && attempt < ATTEMPTS => {
                attempt += 1;
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            result => return result.map(|()| path),
        }
    }
}

/// `dir` 與其上層中不存在的目錄，由深到淺排列（先刪子目錄才能刪父目錄）。
/// `enroll` 在建立登記目錄前呼叫，結束時只刪除這些目錄中仍為空的部分（D-187：不留下使用者 HOME 的殘留目錄）。
pub fn missing_dirs(dir: &Path) -> Vec<PathBuf> {
    let mut missing = Vec::new();
    let mut cur = Some(dir);
    while let Some(d) = cur {
        if d.exists() {
            break;
        }
        missing.push(d.to_path_buf());
        cur = d.parent();
    }
    missing
}

/// 依序刪除空目錄；非空或已不存在的略過。
pub fn remove_created_dirs(dirs: &[PathBuf]) {
    for d in dirs {
        let _ = fs::remove_dir(d);
    }
}

/// 刪除 pid 已不存在、或 `pid_start` 不符（pid 被重用）的殘檔；行程仍在而內容無法解析的保留（清理腳本據此不刪除任何目錄）。
/// 被訊號結束的行程不會刪除登記，由下一次啟動清理。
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

/// 結束時要刪除的登記檔（`CString::into_raw`，不釋放）；daemon 分岔後重新登記時換成自己的。
static ENTRY: AtomicPtr<libc::c_char> = AtomicPtr::new(std::ptr::null_mut());
static AT_EXIT: Once = Once::new();
/// 本行程建立的登記目錄（深到淺）；結束時只刪空目錄。
static CREATED_DIRS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

extern "C" fn unlink_entry() {
    let path = ENTRY.load(Ordering::Acquire);
    if !path.is_null() {
        // SAFETY: 指向 `CString::into_raw` 的內容，從不釋放或改動。
        unsafe { libc::unlink(path) };
    }
    let dirs = CREATED_DIRS.lock().unwrap_or_else(|e| e.into_inner());
    remove_created_dirs(&dirs);
}

/// 結束時刪除登記檔：許多路徑以 `process::exit` 結束，不會執行 `Drop`，所以用 `atexit`。
/// 不攔截訊號：先裝的處理函式會讓 MCP 的清理（`child_registry` 只在預設處置時安裝）失效，留下伺服器行程；
/// 被訊號結束而留下的殘檔由下一次啟動清理，清理腳本也不會把它當成使用中。
fn remove_on_exit(path: CString) {
    ENTRY.store(path.into_raw(), Ordering::Release);
    // SAFETY: 只登記一個函式；失敗時留下殘檔，由下一次啟動清理。分岔出的行程沿用，不必再登記。
    AT_EXIT.call_once(|| unsafe {
        libc::atexit(unlink_entry);
    });
}

/// 登記本行程的工作目錄，結束時刪除。失敗只印一行警告，不中止。
/// 分岔後繼續執行的行程（`--background` 的 daemon）pid 不同，原登記也已隨父行程結束而刪除，必須再呼叫一次。
pub fn enroll() {
    // 沒有 HOME（也沒有絕對路徑的 XDG_STATE_HOME）即沒有登記目錄；清理工具也找不到，屬預期環境，不印警告（D-187）。
    let Some(root) = dir() else { return };
    let result = (|| -> io::Result<PathBuf> {
        let start = std::fs::read_to_string("/proc/self/stat")
            .ok()
            .and_then(|s| parse_stat_start(&s))
            .ok_or_else(|| io::Error::other("讀不到 /proc/self/stat"))?;
        let paths = vec![std::env::current_dir()?, std::env::current_exe()?];
        prune_stale(&root);
        let created = missing_dirs(&root);
        let path = register_in(&root, std::process::id(), start, &paths)?;
        *CREATED_DIRS.lock().unwrap_or_else(|e| e.into_inner()) = created;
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

#[cfg(test)]
mod tests;
