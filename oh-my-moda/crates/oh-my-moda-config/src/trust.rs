//! 資料夾信任判定（REQ-292 FR-292-05～08）。endpoint 檢查與 `ultrareview` 共用同一份清單與同一個函式。
//!
//! 只讀檔案，不執行 git：未信任 repo 的 git 設定可以執行程式。任何讀取失敗都視為未信任。

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

mod git_root;

/// 單次信任的環境變數；只認 `1`，只讀啟動時的行程環境（任何設定檔的 `env` 都無效）。
pub const TRUST_ENV: &str = "OMMD_TRUST_WORKSPACE";

/// 本次執行以旗標或環境變數表示信任。
static RUN_REQUESTED: AtomicBool = AtomicBool::new(false);
/// 單次信任涵蓋的資料夾：啟動時的工作目錄（實際路徑）。
static RUN_FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// 讀取並移除 [`TRUST_ENV`]，之後啟動的子程序都不會繼承它。
///
/// # Safety
/// 會改動行程環境，須在 `main` 開頭、其他執行緒建立前呼叫。
pub unsafe fn take_env_request() {
    let requested = std::env::var_os(TRUST_ENV).is_some_and(|v| v == "1");
    // SAFETY: 由呼叫端保證此時只有單一執行緒。
    unsafe { std::env::remove_var(TRUST_ENV) };
    if requested {
        RUN_REQUESTED.store(true, Ordering::SeqCst);
    }
}

/// 併入 `--trust-workspace` 旗標，並把單次信任綁定到目前的工作目錄（`--worktree` 切換後呼叫）。
pub fn bind_run_folder(flag: bool) {
    if flag {
        RUN_REQUESTED.store(true, Ordering::SeqCst);
    }
    if let Some(dir) = std::env::current_dir().ok().and_then(|d| d.canonicalize().ok()) {
        let _ = RUN_FOLDER.set(dir);
    }
}

/// 本次執行是否以旗標或環境變數表示信任。
pub fn run_requested() -> bool {
    RUN_REQUESTED.load(Ordering::SeqCst)
}

/// `dir` 是否受信任：單次信任，或在使用者的信任清單內。
pub fn is_trusted(dir: &Path) -> bool {
    let run = run_requested()
        && RUN_FOLDER.get().is_some_and(|folder| dir.canonicalize().is_ok_and(|d| d == *folder));
    run || dirs::home_dir().is_some_and(|home| is_listed(&home, dir))
}

/// 信任清單：`~/.config/ommd/trusted-folders`，一行一個絕對路徑。
pub fn list_path(home: &Path) -> PathBuf {
    home.join(".config").join("ommd").join("trusted-folders")
}

/// `dir` 是否被信任清單涵蓋。git worktree 另以主 checkout 的根目錄判定。
pub fn is_listed(home: &Path, dir: &Path) -> bool {
    let Ok(dir) = dir.canonicalize() else { return false };
    let Ok(text) = std::fs::read(list_path(home)) else { return false };
    let entries = parse_entries(home, &text);
    covered(&entries, &dir)
        || git_root::main_checkout(&dir).is_some_and(|main| covered(&entries, &main))
}

/// 有效項目的實際路徑。只去除行尾換行；空行、`#` 開頭、相對路徑、不存在的路徑略過；
/// `/` 與家目錄涵蓋範圍過大，不採用。
fn parse_entries(home: &Path, text: &[u8]) -> Vec<PathBuf> {
    let home = home.canonicalize().ok();
    text.split(|b| *b == b'\n')
        .filter(|line| !line.is_empty() && !line.starts_with(b"#"))
        .filter_map(line_path)
        .filter(|path| path.is_absolute())
        .filter_map(|path| path.canonicalize().ok())
        .filter(|path| path.parent().is_some() && Some(path) != home.as_ref())
        .collect()
}

#[cfg(unix)]
fn line_path(line: &[u8]) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    Some(PathBuf::from(std::ffi::OsStr::from_bytes(line)))
}

#[cfg(not(unix))]
fn line_path(line: &[u8]) -> Option<PathBuf> {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    std::str::from_utf8(line).ok().map(PathBuf::from)
}

/// `dir` 是某個項目或其下層，且兩者之間（含 `dir`、不含該項目）沒有 git repo 的根目錄。
fn covered(entries: &[PathBuf], dir: &Path) -> bool {
    for folder in dir.ancestors() {
        if entries.iter().any(|entry| entry == folder) {
            return true;
        }
        if git_root::is_root(folder) {
            return false;
        }
    }
    false
}

/// 把 `dir` 寫入信任清單（目錄 0700、檔案 0600）。
/// `/` 與家目錄不會被採用，因此不寫入並回傳 `false`。
pub fn remember(home: &Path, dir: &Path) -> io::Result<bool> {
    let dir = dir.canonicalize()?;
    if dir.parent().is_none() || home.canonicalize().is_ok_and(|h| h == dir) {
        return Ok(false);
    }
    let bytes = dir.as_os_str().as_encoded_bytes();
    // 清單一行一個路徑：含換行的目錄名會多寫出一行，等於信任另一個資料夾。
    if bytes.iter().any(|b| matches!(b, b'\n' | b'\r')) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the folder path contains a line break and cannot be added to the trusted folders list",
        ));
    }
    let path = list_path(home);
    if let Some(parent) = path.parent() {
        crate::env::ensure_dir_700(parent)?;
    }
    // 既有檔案最後一行可能沒有換行，直接附加會黏成另一個路徑。
    let unterminated = std::fs::read(&path).is_ok_and(|text| text.last().is_some_and(|b| *b != b'\n'));
    let mut line = if unterminated { vec![b'\n'] } else { Vec::new() };
    line.extend_from_slice(bytes);
    line.push(b'\n');
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&path)?;
    #[cfg(unix)]
    file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    file.write_all(&line)?;
    Ok(true)
}

#[cfg(test)]
mod tests;
