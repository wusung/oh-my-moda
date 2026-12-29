//! 全域忽略檔（REQ-316 FR-316-17、OQ-5）：新建 `settings.local.json` 後，若 git 沒有忽略它，
//! 把 [`PATTERN`] 加入全域忽略檔。只用於忽略判定；主 checkout 的判定不經過 git（見 `trust/git_root.rs`）。

use crate::env::subprocess::sensitive_command;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// 加入全域忽略檔的樣式。
pub const PATTERN: &str = "**/.claude/settings.local.json";

/// 新建設定檔後呼叫。不在 git repo 內、或 git 已忽略該檔時不做任何事。
/// 回傳是否實際加入了樣式；錯誤只說明原因，呼叫端顯示為警告，不影響規則存檔。
pub fn after_create(root: &Path) -> Result<bool, String> {
    if git_ignores(root) != Some(false) {
        return Ok(false);
    }
    let file = global_ignore_path()?;
    add_pattern(&file)
}

/// `root/.claude/settings.local.json` 是否已被 git 忽略；不在 repo 內或無法判定時為 `None`。
/// `core.fsmonitor` 由 repo 設定控制，關閉以免執行 repo 指定的程式。
fn git_ignores(root: &Path) -> Option<bool> {
    let status = sensitive_command("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "core.fsmonitor=false", "check-ignore", "-q", "--", ".claude/settings.local.json"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    match status.code()? {
        0 => Some(true),
        1 => Some(false),
        _ => None,
    }
}

/// 全域忽略檔的位置。只讀使用者層的 git 設定（`--global`，展開 `[include]`），repo 的 `.git/config` 不參與，
/// 避免不受信任的 repo 指定要改寫的檔案。未設定 `core.excludesFile` 時為 `$XDG_CONFIG_HOME/git/ignore`，
/// 再退到 `~/.config/git/ignore`。設定值不是絕對路徑、或 git 讀取失敗時回傳錯誤。
pub fn global_ignore_path() -> Result<PathBuf, String> {
    let out = sensitive_command("git")
        .args(["config", "--global", "--includes", "--type=path", "--get", "core.excludesFile"])
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("無法執行 git 讀取 core.excludesFile：{e}"))?;
    match out.status.code() {
        Some(0) => {
            let text = String::from_utf8(out.stdout).map_err(|_| "core.excludesFile 不是 UTF-8".to_string())?;
            let value = text.trim_end_matches(['\n', '\r']);
            let path = PathBuf::from(value);
            if path.is_absolute() {
                Ok(path)
            } else {
                Err(format!("core.excludesFile 不是絕對路徑：{value}"))
            }
        }
        // `git config --get` 在未設定時以 1 結束。
        Some(1) => default_ignore_path().ok_or_else(|| "無法決定全域忽略檔的位置".to_string()),
        _ => Err("git config 讀取 core.excludesFile 失敗".to_string()),
    }
}

fn default_ignore_path() -> Option<PathBuf> {
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| pick_home(crate::settings_env::settings_home(), dirs::home_dir()).map(|home| home.join(".config")))?;
    Some(config_home.join("git").join("ignore"))
}

/// 家目錄的選擇：設定檔 `HOME` 優先，與 [`sensitive_command`] 交給 git 的 `HOME` 一致；沒有才用系統家目錄。
fn pick_home(settings_home: Option<&str>, system_home: Option<PathBuf>) -> Option<PathBuf> {
    settings_home.map(PathBuf::from).or(system_home)
}

#[cfg(test)]
mod tests;

/// 在 `file` 末尾加入 [`PATTERN`]；已有相同行則不改動（回傳 `false`）。
/// 全域忽略檔的位置只來自使用者自己的 git 設定，repo 無法控制，因此符號連結要跟隨：寫入連結指向的檔案，
/// 連結本身不動。檔案不存在時新建，父目錄也一併建立。
pub fn add_pattern(file: &Path) -> Result<bool, String> {
    let file = if std::fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink()) {
        std::fs::canonicalize(file).map_err(|e| format!("無法解析全域忽略檔的符號連結 {}：{e}", file.display()))?
    } else {
        file.to_path_buf()
    };
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("無法讀取全域忽略檔 {}：{e}", file.display())),
    };
    if text.lines().any(|line| line.trim() == PATTERN) {
        return Ok(false);
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("無法建立 {}：{e}", dir.display()))?;
    }
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .map_err(|e| format!("無法寫入全域忽略檔 {}：{e}", file.display()))?;
    let lead = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    writeln!(out, "{lead}{PATTERN}").map_err(|e| format!("無法寫入全域忽略檔 {}：{e}", file.display()))?;
    Ok(true)
}
