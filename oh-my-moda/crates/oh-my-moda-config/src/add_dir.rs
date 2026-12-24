//! SA-015（REQ-015）：`--add-dir <directories...>` 額外工作目錄（對標 Claude Code）。
//!
//! 啟動時註冊一次：相對路徑以啟動時的 cwd 解析並 canonicalize，之後切換 cwd
//! （如 `--worktree`）不影響結果。不存在、非目錄或無法讀取者略過並各回一行警告
//! （NFR-015-03）。`block::working_directories` 併入這份清單，權限範圍判斷共用。

use crate::block::FixedDir;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static CLI_DIRS: OnceLock<Vec<PathBuf>> = OnceLock::new();
/// 同一份清單，保留使用者寫的位置：沙箱要登記途中的連結（D-227）。
static FIXED_DIRS: OnceLock<Vec<FixedDir>> = OnceLock::new();

/// 解析旗標值：回傳（可用目錄〔canonicalize、去重〕, 警告）。
pub fn resolve_dirs(raw: &[PathBuf], cwd: &Path) -> (Vec<PathBuf>, Vec<String>) {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut warnings = Vec::new();
    for entry in raw {
        // `join` 對絕對路徑直接取代，相對路徑接在 cwd 後。
        let checked = crate::link_registry::canonicalize(&cwd.join(entry)).and_then(|dir| std::fs::read_dir(&dir).map(|_| dir));
        match checked {
            Ok(dir) if dirs.contains(&dir) => {}
            Ok(dir) => dirs.push(dir),
            Err(e) => warnings.push(format!("ommd: warning: --add-dir: ignoring '{}': {e}", entry.display())),
        }
    }
    (dirs, warnings)
}

/// 註冊本次啟動的 `--add-dir`（僅第一次生效），回傳要印到 stderr 的警告。
pub fn register(raw: &[PathBuf]) -> Vec<String> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (dirs, warnings) = resolve_dirs(raw, &cwd);
    let given = raw.iter().map(|entry| FixedDir::new(cwd.join(entry))).filter(|dir| dirs.contains(&dir.real));
    let _ = FIXED_DIRS.set(given.collect());
    let _ = CLI_DIRS.set(dirs);
    warnings
}

/// 已註冊的 `--add-dir` 目錄；未註冊時為空。
pub fn cli_dirs() -> &'static [PathBuf] {
    CLI_DIRS.get().map(Vec::as_slice).unwrap_or(&[])
}

/// 同 [`cli_dirs`]，附使用者寫的位置。
pub(crate) fn fixed_dirs() -> &'static [FixedDir] {
    FIXED_DIRS.get().map(Vec::as_slice).unwrap_or(&[])
}

/// `/permissions` 顯示用：目前的額外工作目錄，分列旗標與 settings 來源（FR-015-05）。
pub fn render() -> String {
    let fmt = |dirs: &[PathBuf]| {
        if dirs.is_empty() {
            return "（未設定）".to_string();
        }
        dirs.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", ")
    };
    format!(
        "額外工作目錄（--add-dir）：{}\n額外工作目錄（permissions.additionalDirectories）：{}\n",
        fmt(cli_dirs()),
        fmt(&crate::block::block_extra_dirs())
    )
}
