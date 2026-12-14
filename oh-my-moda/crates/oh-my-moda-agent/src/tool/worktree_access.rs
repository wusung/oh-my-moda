//! Worktree 存取控制（REQ-189 FR-189-04/08/09/10）。
//!
//! 在 worktree 內部執行的工具呼叫，預設僅允許存取當前 worktree 路徑下的檔案。
//! 提供：
//! - 讀取 `.claude/worktrees/.enter_worktree_state.json` 取得當前 worktree 路徑
//! - 讀取 worktree 根目錄下的 `.worktreeinclude` 安全名單
//! - 檢查 `permissions.blockWritesOutsideWorkingDirectories` 設定
//! - 判斷給定路徑是否允許在當前 worktree 內存取

use oh_my_moda_config::settings::Settings;
use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const STATE_FILE: &str = ".enter_worktree_state.json";
const WORKTREES_DIR: &str = ".claude/worktrees";
const WORKTREE_INCLUDE: &str = ".worktreeinclude";

/// 詞法正規化路徑（不碰檔案系統）。
fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(s) => out.push(s),
            Component::RootDir => out.push(Path::new("/")),
            Component::Prefix(p) => out.push(p.as_os_str()),
        }
    }
    out
}

/// 路徑是否位於 root 之內（含 root 本身）；以元件為界。
fn path_within(path: &Path, root: &Path) -> bool {
    let root = lexical_normalize(root);
    path.starts_with(&root)
}

/// 狀態檔所在目錄：`<git 庫根目錄>/.claude/worktrees/`。
///
/// 優先以 `git rev-parse --git-common-dir` 定位庫根；在 linked worktree
/// 內執行仍會回到主庫的 `.git`，因此 EnterWorktreeTool 儲存狀態的位置
/// 與 ExitWorktreeTool／worktree_access 讀取的位置一致。非 git 目錄則
/// 退回處理序目前工作目錄（保留舊行為）。
pub fn state_dir() -> Option<PathBuf> {
    let output = Command::new("git")
        .arg("rev-parse")
        .arg("--git-common-dir")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let git_dir = String::from_utf8_lossy(&output.stdout);
    let git_dir = git_dir.trim();
    if git_dir.is_empty() {
        return None;
    }
    PathBuf::from(git_dir)
        .parent()
        .map(|root| root.join(".claude").join("worktrees"))
}

/// 當前是否處於 worktree 內，若是則回傳 worktree 根路徑。
pub fn current_worktree_root() -> Option<PathBuf> {
    let state_path = state_dir()
        .map(|dir| dir.join(STATE_FILE))
        .or_else(|| env::current_dir().ok().map(|cwd| cwd.join(WORKTREES_DIR).join(STATE_FILE)));
    let state_path = match state_path {
        Some(p) => p,
        None => return None,
    };
    let content = fs::read_to_string(&state_path).ok()?;
    let state: serde_json::Value = serde_json::from_str(&content).ok()?;
    let worktree = state.get("current_worktree")?.as_str()?;
    Some(PathBuf::from(worktree))
}

/// 讀取 worktree 根目錄下的 `.worktreeinclude` 安全名單。
/// 回傳相對於 worktree 根的允許路徑清單（已正規化，排除註解與空行）。
pub fn read_worktree_include(worktree_root: &Path) -> Vec<PathBuf> {
    let include_path = worktree_root.join(WORKTREE_INCLUDE);
    let content = match fs::read_to_string(&include_path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let p = PathBuf::from(line);
        let normalized = lexical_normalize(&p);
        if !normalized.as_os_str().is_empty() {
            out.push(normalized);
        }
    }
    out
}

/// 判斷給定路徑是否允許在當前 worktree 內存取。
///
/// 規則：
/// 1. 若當前不在 worktree 內（無 state），一律允許。
/// 2. 路徑位於 worktree 根內 → 允許。
/// 3. 路徑符合 `.worktreeinclude` 中任一條目 → 允許。
/// 4. `block_writes_outside_working_directories` 為 true 且為寫入工具 → 拒絕（路徑在 worktree 外）。
/// 5. 否則 → 拒絕。
///
/// `is_write` 表示該呼叫是否為寫入操作（write/edit/fs write/rm 等）。
pub fn is_path_allowed(
    path: &Path,
    settings: &Settings,
    is_write: bool,
) -> bool {
    let Some(worktree_root) = current_worktree_root() else {
        // 不在 worktree 內：不施加 worktree 隔離
        return true;
    };

    let abs_path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let abs_path = lexical_normalize(&abs_path);
    let worktree_root = lexical_normalize(&worktree_root);

    // 規則 2：在 worktree 內
    if path_within(&abs_path, &worktree_root) {
        return true;
    }

    // 規則 3：符合 .worktreeinclude 安全名單
    let includes = read_worktree_include(&worktree_root);
    for inc in &includes {
        let inc_path = worktree_root.join(inc);
        let inc_path = lexical_normalize(&inc_path);
        if path_within(&abs_path, &inc_path) {
            return true;
        }
    }

    // 規則 4：blockWritesOutsideWorkingDirectories 封鎖寫入工作樹外
    if is_write && settings.permissions.block_writes_outside_working_directories {
        return false;
    }

    // 規則 5：預設拒絕 worktree 外存取
    false
}

/// 從工具呼叫參數中提取主要路徑參數（用於存取檢查）。
///
/// Bash 的 `command` 字串中提取第一個絕對（`/` 開頭）或 tilde（`~` 開頭）
/// 路徑 token 作為檢查目標；無此類 token 則以整個命令字串當路徑檢查，
/// 使 `blockWritesOutsideWorkingDirectories` 對 Bash 寫入生效（FR-189-04/09）。
pub fn tool_main_path(tool_name: &str, args: &Value) -> Option<PathBuf> {
    match tool_name {
        "read" | "write" | "edit" | "fs" => {
            args.get("path").and_then(Value::as_str).map(PathBuf::from)
        }
        "bash" => {
            let Some(cmd) = args.get("command").and_then(Value::as_str) else {
                return None;
            };
            let path = cmd
                .split_whitespace()
                .find(|t| t.starts_with('/') || t.starts_with('~'))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(cmd));
            Some(path)
        }
        _ => return None,
    }
}

/// Bash 命令是否屬於寫入操作（以命令字串啟發式判斷）。
fn is_write_command(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    lower.contains('>')
        || lower.contains(" tee ")
        || lower.starts_with("rm ")
        || lower.contains(" rm ")
        || lower.starts_with("mv ")
        || lower.contains(" mv ")
        || lower.starts_with("cp ")
        || lower.contains(" cp ")
        || lower.starts_with("mkdir")
        || lower.contains(" mkdir ")
        || lower.starts_with("touch ")
        || lower.contains(" touch ")
        || lower.starts_with("git ")
        || lower.contains(" git ")
        || lower.starts_with("cargo ")
        || lower.contains(" cargo ")
        || lower == "rm"
        || lower == "mv"
        || lower == "cp"
}

/// 判斷工具呼叫是否為寫入操作。
pub fn is_write_tool(tool_name: &str, args: &Value) -> bool {
    match tool_name {
        "write" | "edit" => true,
        "bash" => args
            .get("command")
            .and_then(|v| v.as_str())
            .map(is_write_command)
            .unwrap_or(false),
        "fs" => args
            .get("operation")
            .and_then(|v| v.as_str())
            .map(|op| op == "write" || op == "edit" || op == "delete" || op == "remove")
            .unwrap_or(false),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_moda_config::settings::{PermissionsSettings, WorktreeSettings};
    use oh_my_moda_config::settings::Settings;

    fn test_settings() -> Settings {
        Settings {
            permissions: PermissionsSettings {
                block_writes_outside_working_directories: false,
                ..Default::default()
            },
            worktree: WorktreeSettings::default(),
            ..Default::default()
        }
    }

    #[test]
    fn test_lexical_normalize() {
        let p = Path::new("/a/b/../c");
        assert_eq!(lexical_normalize(p), Path::new("/a/c"));
    }

    #[test]
    fn test_path_within() {
        assert!(path_within(Path::new("/a/b/c"), Path::new("/a/b")));
        assert!(!path_within(Path::new("/a/b2/c"), Path::new("/a/b")));
    }

    #[test]
    fn test_is_write_tool() {
        assert!(is_write_tool("write", &serde_json::json!({})));
        assert!(is_write_tool("edit", &serde_json::json!({})));
        assert!(!is_write_tool("read", &serde_json::json!({})));
        assert!(is_write_tool(
            "fs",
            &serde_json::json!({"operation": "write"})
        ));
        assert!(!is_write_tool(
            "fs",
            &serde_json::json!({"operation": "read"})
        ));
    }

    #[test]
    fn test_tool_main_path() {
        let p = tool_main_path("read", &serde_json::json!({"path": "/foo/bar"}));
        assert_eq!(p.as_deref(), Some(Path::new("/foo/bar")));
        // Bash：提取第一個絕對/tilde 路徑；無則整個命令當路徑檢查
        let p = tool_main_path("bash", &serde_json::json!({"command": "cat /etc/passwd"}));
        assert_eq!(p.as_deref(), Some(Path::new("/etc/passwd")));
        let p = tool_main_path("bash", &serde_json::json!({"command": "ls"}));
        assert_eq!(p.as_deref(), Some(Path::new("ls")));
        let p = tool_main_path("bash", &serde_json::json!({"command": "~/notes.md"}));
        assert_eq!(p.as_deref(), Some(Path::new("~/notes.md")));
    }

    #[test]
    fn test_is_write_tool_bash() {
        assert!(is_write_tool("bash", &serde_json::json!({"command": "rm /tmp/x"})));
        assert!(is_write_tool("bash", &serde_json::json!({"command": "echo hi > out.txt"})));
        assert!(is_write_tool("bash", &serde_json::json!({"command": "cargo build"})));
        assert!(!is_write_tool("bash", &serde_json::json!({"command": "ls -la"})));
        assert!(!is_write_tool("bash", &serde_json::json!({"command": "cat /etc/passwd"})));
        assert!(!is_write_tool("read", &serde_json::json!({"path": "/foo"})));
    }
}
