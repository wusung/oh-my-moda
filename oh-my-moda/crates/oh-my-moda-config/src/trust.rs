//! 資料夾信任判定（REQ-292 FR-292-05～08）。endpoint 檢查與 `ultrareview` 共用同一份清單與同一個函式。
//!
//! 只讀檔案，不執行 git：未信任 repo 的 git 設定可以執行程式。任何讀取失敗都視為未信任。

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

mod forget;
mod git_root;
mod session;
pub use forget::{folders, forget, trusted_without};
pub use session::{project_allow_applies, rebind, session_level, start, TrustLevel};

/// 單次信任的環境變數；只認 `1`，只讀啟動時的行程環境（任何設定檔的 `env` 都無效）。
pub const TRUST_ENV: &str = "OMMD_TRUST_WORKSPACE";

/// 本次執行以旗標或環境變數表示信任。
static RUN_REQUESTED: AtomicBool = AtomicBool::new(false);

/// 讀取並移除 [`TRUST_ENV`]，之後啟動的子程序都不會繼承它。
///
/// # Safety
/// 會改動行程環境，須在 `main` 開頭、其他執行緒建立前呼叫。
pub unsafe fn take_env_request() {
    let requested = std::env::var_os(TRUST_ENV).is_some_and(|v| v == "1");
    // SAFETY: 由呼叫端保證此時只有單一執行緒。
    unsafe { std::env::remove_var(TRUST_ENV) };
    if requested {
        request_run_trust();
    }
}

/// 本次執行帶有 `--trust-workspace` 旗標。
pub fn request_run_trust() {
    RUN_REQUESTED.store(true, Ordering::SeqCst);
}

/// 本次執行是否以旗標或環境變數表示信任。
pub fn run_requested() -> bool {
    RUN_REQUESTED.load(Ordering::SeqCst)
}

/// 重新判定 `dir`：單次信任優先，其次為使用者的信任清單。只讀檔案。
/// 啟動後要查目前的結果，用 [`session_level`] 或 [`is_trusted`]。
pub fn evaluate(dir: &Path) -> TrustLevel {
    if run_requested() {
        return TrustLevel::Exact;
    }
    dirs::home_dir().map_or(TrustLevel::Untrusted, |home| listed_level(&home, dir))
}

/// `dir` 的信任等級。與本次執行的資料夾屬於同一個信任單位時（例如在 repo 子目錄啟動、查 repo 根目錄），
/// 用啟動時的判定；其他資料夾查信任清單。不可用 [`evaluate`]：帶 `--trust-workspace` 時它對任何資料夾都回傳 `Exact`。
pub fn level(dir: &Path) -> TrustLevel {
    level_in(session::current(), dirs::home_dir().as_deref(), dir)
}

fn level_in(session: Option<(PathBuf, TrustLevel)>, home: Option<&Path>, dir: &Path) -> TrustLevel {
    let Ok(dir) = dir.canonicalize() else { return TrustLevel::Untrusted };
    match session {
        Some((folder, level)) if trust_unit(&folder) == trust_unit(&dir) => level,
        _ => home.map_or(TrustLevel::Untrusted, |home| listed_level(home, &dir)),
    }
}

/// `dir` 是否受信任：本次執行的資料夾用啟動時的判定，其他資料夾查信任清單。
pub fn is_trusted(dir: &Path) -> bool {
    match session::level_for(dir) {
        Some(level) => level != TrustLevel::Untrusted,
        None => dirs::home_dir().is_some_and(|home| is_listed(&home, dir)),
    }
}

/// 信任單位：worktree 為主 checkout 的根目錄，repo 內為 repo 根目錄，其他為 `dir` 本身。
pub fn trust_unit(dir: &Path) -> PathBuf {
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    git_root::main_checkout(&dir)
        .or_else(|| dir.ancestors().find(|folder| git_root::is_root(folder)).map(Path::to_path_buf))
        .unwrap_or(dir)
}

/// 信任清單：`~/.config/ommd/trusted-folders`，一行一個絕對路徑。
pub fn list_path(home: &Path) -> PathBuf {
    home.join(".config").join("ommd").join("trusted-folders")
}

/// `dir` 是否被信任清單涵蓋。git worktree 另以主 checkout 的根目錄判定。
pub fn is_listed(home: &Path, dir: &Path) -> bool {
    listed_level(home, dir) != TrustLevel::Untrusted
}

/// 信任清單對 `dir` 的判定。
fn listed_level(home: &Path, dir: &Path) -> TrustLevel {
    let Ok(dir) = dir.canonicalize() else { return TrustLevel::Untrusted };
    let Ok(text) = crate::link_registry::read(&list_path(home)) else { return TrustLevel::Untrusted };
    level_in_list(home, &text, &dir)
}

/// 內容為 `text` 的清單對 `dir`（實際路徑）的判定。
fn level_in_list(home: &Path, text: &[u8], dir: &Path) -> TrustLevel {
    let entries = parse_entries(home, text);
    if covered(&entries, dir) {
        // repo 內：`covered` 不會越過 repo 根目錄，該項目必在信任單位之內。
        let exact = entries.iter().any(|entry| entry == dir) || dir.ancestors().any(git_root::is_root);
        return if exact { TrustLevel::Exact } else { TrustLevel::Parent };
    }
    match git_root::main_checkout(dir) {
        Some(main) if covered(&entries, &main) => TrustLevel::Exact,
        _ => TrustLevel::Untrusted,
    }
}

/// 有效項目的實際路徑。只去除行尾換行；空行、`#` 開頭、相對路徑、不存在的路徑略過；
/// `/` 與家目錄涵蓋範圍過大，不採用。
fn parse_entries(home: &Path, text: &[u8]) -> Vec<PathBuf> {
    let home = home.canonicalize().ok();
    text.split(|b| *b == b'\n')
        .filter(|line| !line.is_empty() && !line.starts_with(b"#"))
        .filter_map(line_path)
        .filter(|path| path.is_absolute())
        .filter_map(|path| crate::link_registry::canonicalize(&path).ok())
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
    // `ommd purge` 會整份換掉清單：不持鎖的話，附加的行可能寫進已被換掉的舊檔。
    let _lock = crate::file_update::lock(&path)?;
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
