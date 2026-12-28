//! 全域忽略檔（REQ-316 FR-316-17、OQ-5）：新建 `settings.local.json` 後，若 git 沒有忽略它，
//! 把 [`PATTERN`] 加入全域忽略檔。只用於忽略判定；主 checkout 的判定不經過 git（見 `trust/git_root.rs`）。

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// 加入全域忽略檔的樣式。
pub const PATTERN: &str = "**/.claude/settings.local.json";

/// 新建設定檔後呼叫。不在 git repo 內、或 git 已忽略該檔時不做任何事。
/// 回傳是否實際加入了樣式；錯誤只說明原因，呼叫端顯示為警告。
pub fn after_create(root: &Path) -> Result<bool, String> {
    if git_ignores(root) != Some(false) {
        return Ok(false);
    }
    let file = global_ignore_path().ok_or_else(|| "無法決定全域忽略檔的位置".to_string())?;
    add_pattern(&file)
}

/// `root/.claude/settings.local.json` 是否已被 git 忽略；不在 repo 內或無法判定時為 `None`。
fn git_ignores(root: &Path) -> Option<bool> {
    let status = Command::new("git")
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

/// 全域忽略檔的位置：`core.excludesFile`（由 git 解析，含 `GIT_CONFIG_GLOBAL`）；未設定時為
/// `$XDG_CONFIG_HOME/git/ignore`，再退到 `~/.config/git/ignore`。
pub fn global_ignore_path() -> Option<PathBuf> {
    let configured = Command::new("git")
        .args(["config", "--global", "--type=path", "--get", "core.excludesFile"])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|text| text.trim_end_matches(['\n', '\r']).to_string())
        .filter(|text| !text.is_empty());
    if let Some(path) = configured {
        return Some(PathBuf::from(path));
    }
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".config")))?;
    Some(config_home.join("git").join("ignore"))
}

/// 在 `file` 末尾加入 [`PATTERN`]；已有相同行則不改動（回傳 `false`）。
/// 符號連結不跟隨。檔案不存在時新建，父目錄也一併建立。
pub fn add_pattern(file: &Path) -> Result<bool, String> {
    if std::fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(format!("全域忽略檔是符號連結，不跟隨：{}", file.display()));
    }
    let text = match std::fs::read_to_string(file) {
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
        .open(file)
        .map_err(|e| format!("無法寫入全域忽略檔 {}：{e}", file.display()))?;
    let lead = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    writeln!(out, "{lead}{PATTERN}").map_err(|e| format!("無法寫入全域忽略檔 {}：{e}", file.display()))?;
    Ok(true)
}
