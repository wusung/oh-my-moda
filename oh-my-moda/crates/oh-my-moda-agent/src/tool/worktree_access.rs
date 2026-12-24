//! Worktree 存取控制（REQ-189 FR-189-04/08/09/10）。
//!
//! 在 worktree 內部執行的寫入類工具呼叫，不得寫入同一 repo 的其他 linked worktree
//! （D-028／D-034）；其他寫入與所有讀取回到一般權限流程（D-032）。「在 worktree 內」＝目前目錄位於
//! linked worktree，或這個會話進入了 worktree（[`state`]，D-235）；一般 repo 的主工作樹不算。
//!
//! `.worktreeinclude` 的用途只有建立 worktree 時複製檔案，不影響此處判斷（FR-189-08 (e)，D-171）。

pub mod changes;
pub mod location;
pub mod repo;
pub mod state;

use oh_my_moda_config::settings::Settings;
use repo::{Repo, Worktrees};
use serde_json::Value;
use std::env;
use std::path::{Path, PathBuf};

pub(crate) const WORKTREES_DIR: &str = ".claude/worktrees";

/// 寫入隔離的範圍。
struct Isolation {
    root: PathBuf,
    repo: Repo,
    /// 驗證狀態時已經查過的登記清單。
    worktrees: Option<Worktrees>,
}

impl Isolation {
    /// 目前目錄在 linked worktree 內時一律以它為準；不在其中時才看會話的狀態，
    /// 所以狀態只能增加限制（FR-189-18）。
    fn current() -> Option<Self> {
        let repo = Repo::at(&env::current_dir().ok()?)?;
        if let Some(root) = repo.linked_root.clone() {
            return Some(Self { root, repo, worktrees: None });
        }
        let state = state::current()?;
        match state::verify(&state, &repo) {
            Ok(worktrees) => Some(Self { root: state.worktree, repo, worktrees: Some(worktrees) }),
            Err(reason) => {
                tracing::debug!("ignored the worktree state of this session: {reason}");
                None
            }
        }
    }

    /// 寫入 `target`（已解析符號連結）被拒絕的原因。
    fn denial(self, target: &Path) -> Option<Denial> {
        if target.starts_with(&self.root) {
            return None;
        }
        match self.worktrees.map_or_else(|| self.repo.worktrees(), Ok) {
            Ok(worktrees) => worktrees.in_other_linked(target, &self.root).then_some(Denial::OtherWorktree),
            Err(reason) => Some(Denial::Unlisted(reason)),
        }
    }
}

/// 拒絕寫入的原因。
#[derive(Debug)]
enum Denial {
    OtherWorktree,
    /// 連結循環、沒有權限等，無法確定會寫到哪裡。
    Unresolvable,
    /// 查不到登記的 worktree，無法確定目標是否屬於其中之一。
    Unlisted(String),
}

/// 當前是否處於 worktree 內，若是則回傳 worktree 根路徑。
pub fn current_worktree_root() -> Option<PathBuf> {
    Isolation::current().map(|isolation| isolation.root)
}

/// 判斷給定路徑是否允許在當前 worktree 內存取。
///
/// 規則：
/// 0. 讀取（`is_write` 為 false）不受 worktree 隔離限制，回到一般權限流程（D-032，對標 Claude Code）。
/// 1. 若當前不在 worktree 內，一律允許。
/// 2. 路徑實際位於 worktree 根內 → 允許。連結以最終指向的位置判斷，該位置不存在也一樣（FR-189-19）。
/// 3. 路徑實際位於同一 repo 的其他 linked worktree → 拒絕（D-028）；無法確定時也拒絕（D-235）。
/// 4. 其他寫入（主 working tree、/tmp 等）→ 允許，回到一般權限流程（D-034）。
///
/// `is_write` 表示該呼叫是否為寫入操作（write/edit/fs write/rm 等）。
pub fn is_path_allowed(path: &Path, _settings: &Settings, is_write: bool) -> bool {
    !is_write || write_denial(path).is_none()
}

fn write_denial(path: &Path) -> Option<Denial> {
    let isolation = Isolation::current()?;
    match location::destination(path) {
        Ok(target) => isolation.denial(&target),
        Err(_) => Some(Denial::Unresolvable),
    }
}

/// 從工具呼叫參數中提取主要路徑參數（用於存取檢查）。
///
/// Bash 的 `command` 字串中提取第一個絕對（`/` 開頭）或 tilde（`~` 開頭）
/// 路徑 token 作為檢查目標；無此類 token 則以整個命令字串當路徑檢查，
/// 使 `blockWritesOutsideWorkingDirectories` 對 Bash 寫入生效（FR-189-04/09）。
pub fn tool_main_path(tool_name: &str, args: &Value) -> Option<PathBuf> {
    match tool_name {
        "read" | "write" | "edit" => {
            args.get("path").and_then(Value::as_str).map(PathBuf::from)
        }
        "bash" => {
            let Some(cmd) = args.get("command").and_then(Value::as_str) else {
                return None;
            };
            let path = cmd
                .split_whitespace()
                .map(PathBuf::from)
                .find(|t| names_a_path(t))
                .unwrap_or_else(|| PathBuf::from(cmd));
            Some(path)
        }
        _ => return None,
    }
}

/// Bash 命令中的絕對路徑，或以 `~` 開頭的路徑。
fn names_a_path(token: &Path) -> bool {
    token.is_absolute() || token.as_os_str().as_encoded_bytes().starts_with(b"~")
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
        _ => false,
    }
}

/// worktree 隔離檢查（FR-189-04/09，D-034）：該工具呼叫寫入同一 repo 其他 linked worktree 時回傳拒絕訊息。
pub fn deny_message(tool_name: &str, args: &Value, _settings: &Settings) -> Option<String> {
    if !is_write_tool(tool_name, args) {
        return None;
    }
    let path = tool_main_path(tool_name, args)?;
    let shown = path.display();
    let reason = match write_denial(&path)? {
        Denial::OtherWorktree => format!("blocks access to '{shown}' in another linked worktree of this repository"),
        // 沒有路徑的 Bash 命令以整個命令代替，解析不了不代表寫入位置有問題。
        Denial::Unresolvable if tool_name == "bash" && !names_a_path(&path) => return None,
        Denial::Unresolvable => format!("cannot resolve '{shown}' (symbolic link loop or no permission)"),
        Denial::Unlisted(reason) => {
            format!("could not list the worktrees of this repository, so writing to '{shown}' outside the current worktree is blocked ({reason})")
        }
    };
    Some(format!("permission denied: worktree isolation {reason}"))
}

#[cfg(test)]
mod tests;
