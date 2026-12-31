//! Worktree 存取控制（REQ-189 FR-189-04/08/09/10/22/23）。
//!
//! 在 worktree 內部執行的寫入類工具呼叫，不得寫入同一 repo 的其他 linked worktree
//! （D-028／D-034）；其他寫入與所有讀取回到一般權限流程（D-032）。「在 worktree 內」＝目前目錄位於
//! linked worktree，或這個會話進入了 worktree（[`state`]，D-235）；一般 repo 的主工作樹不算。
//!
//! 會話進入了 worktree 而且目前目錄就在其中時，Write、Edit 也不得寫入主工作樹與 git 目錄（D-250）。
//! 自行在 worktree 內啟動的會話沒有狀態，仍可寫入主工作樹（D-034）。
//!
//! `.worktreeinclude` 的用途只有建立 worktree 時複製檔案，不影響此處判斷（FR-189-08 (e)，D-171）。

pub mod changes;
pub mod location;
pub mod repo;
pub mod state;
mod bash_targets;

use bash_targets::Target;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::tool_names::path_key;
use location::quoted;
use repo::{Main, Repo, Worktrees};
use serde_json::Value;
use state::WorktreeState;
use crate::exec_cwd;
use std::path::{Path, PathBuf};

pub(crate) const WORKTREES_DIR: &str = ".claude/worktrees";

/// 切換 worktree 的工具：是否需要核准依動作決定（FR-189-13），由 `Tool::loss`、`Tool::auto_ask` 回報。
pub(crate) fn is_switch_tool(tool_name: &str) -> bool {
    matches!(tool_name, "EnterWorktreeTool" | "ExitWorktreeTool")
}

/// 寫入隔離的範圍。
struct Isolation {
    root: PathBuf,
    repo: Repo,
    /// 驗證狀態時已經查過的登記清單。
    worktrees: Option<Worktrees>,
    /// 目前目錄就在會話進入的 worktree 內；使用前必須通過 `state::verify`。
    entered: Option<WorktreeState>,
}

impl Isolation {
    /// 目前目錄在 linked worktree 內時一律以它為準；不在其中時才看會話的狀態，
    /// 所以狀態只能增加限制（FR-189-18）。
    fn current() -> Option<Self> {
        let repo = Repo::at(&exec_cwd::current().ok()?)?;
        if let Some(root) = repo.linked_root.clone() {
            let entered = state::current().filter(|state| state.worktree == root);
            return Some(Self { root, repo, worktrees: None, entered });
        }
        let state = state::current()?;
        match state::verify(&state, &repo) {
            Ok(worktrees) => Some(Self { root: state.worktree, repo, worktrees: Some(worktrees), entered: None }),
            Err(reason) => {
                tracing::debug!("ignored the worktree state of this session: {reason}");
                None
            }
        }
    }

    /// 寫入 `target`（已解析符號連結）被拒絕的原因。
    fn denial(mut self, target: &Path) -> Option<Denial> {
        if target.starts_with(&self.root) {
            return None;
        }
        let listed = match (&self.entered, self.worktrees.take()) {
            (Some(state), _) => state::verify(state, &self.repo),
            (None, Some(worktrees)) => Ok(worktrees),
            (None, None) => self.repo.worktrees(),
        };
        let worktrees = match listed {
            Ok(worktrees) => worktrees,
            Err(reason) => return Some(Denial::Unlisted(reason)),
        };
        if let Some(other) = worktrees.other_linked(target, &self.root) {
            let instead = self.counterpart(target, other);
            return Some(Denial::Protected { place: "another linked worktree", root: self.root, instead });
        }
        let main = self.repo.main_containing(target, &worktrees, &self.entered.as_ref()?.original_dir)?;
        let (place, instead) = match &main {
            Main::GitDir => ("the git directory", None),
            Main::Tree(tree) => ("the main working tree", self.counterpart(target, tree)),
        };
        Some(Denial::Protected { place, root: self.root, instead })
    }

    /// 工作樹 `tree` 內的 `target` 在目前 worktree 中的同一個檔案。
    fn counterpart(&self, target: &Path, tree: &Path) -> Option<PathBuf> {
        target.strip_prefix(tree).ok().filter(|rest| !rest.as_os_str().is_empty()).map(|rest| self.root.join(rest))
    }
}

/// 拒絕寫入的原因。
#[derive(Debug)]
enum Denial {
    /// 其他 worktree、主工作樹或 git 目錄（`place`）。`root` 是目前的 worktree，`instead` 是其中的同一個檔案。
    Protected { place: &'static str, root: PathBuf, instead: Option<PathBuf> },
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
/// 4. 這個會話進入了目前的 worktree，路徑實際位於主工作樹或 git 目錄 → 拒絕（FR-189-23，D-250）。
/// 5. 其他寫入（/tmp 等；自行在 worktree 內啟動的會話含主 working tree）→ 允許，回到一般權限流程（D-034）。
///
/// `is_write` 表示該呼叫是否為寫入操作（write/edit/fs write/rm 等）。
pub fn is_path_allowed(path: &Path, _settings: &Settings, is_write: bool) -> bool {
    !is_write || write_denial(path, true).is_none()
}

/// `file_tool` 為 false（Bash）時可以寫入主工作樹（FR-189-24）。
fn write_denial(path: &Path, file_tool: bool) -> Option<Denial> {
    let mut isolation = Isolation::current()?;
    isolation.entered = isolation.entered.filter(|_| file_tool);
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
        "read" | "write" | "edit" | "NotebookEdit" => {
            let key = path_key(tool_name);
            args.get(key).and_then(Value::as_str).map(PathBuf::from)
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
        "write" | "edit" | "NotebookEdit" => true,
        "bash" => args
            .get("command")
            .and_then(|v| v.as_str())
            .map(|cmd| is_write_command(cmd) || !bash_targets::write_targets(cmd).is_empty())
            .unwrap_or(false),
        _ => false,
    }
}

/// worktree 隔離檢查（FR-189-22/23，D-034、D-250）：該工具呼叫寫入不允許的位置時回傳拒絕訊息。
pub fn deny_message(tool_name: &str, args: &Value, _settings: &Settings) -> Option<String> {
    // 唯讀 git（status、log…）也要進檢查：git 指向主工作樹／另一個 linked worktree 要拒絕（FR-189-25）。
    if tool_name == "bash" {
        return bash_deny_message(args);
    }
    if !is_write_tool(tool_name, args) {
        return None;
    }
    let path = tool_main_path(tool_name, args)?;
    let shown = path.display().to_string();
    let denial = write_denial(&path, true)?;
    Some(format!("permission denied: worktree isolation {}", reason(denial, &shown, true)))
}

/// Bash：命令中每個寫入目標都必須通過判定；無法靜態確定的目標在 worktree 內 fail-closed（D-289）。
/// git 指向的庫在進入的會話連主工作樹都拒絕（FR-189-25）；手動進入的會話可用主工作樹（D-034）。
fn bash_deny_message(args: &Value) -> Option<String> {
    let cmd = args.get("command")?.as_str()?;
    let isolation = Isolation::current()?;
    let entered = isolation.entered.is_some();
    write_targets_reason(bash_targets::write_targets(cmd), entered)
        .map(|text| format!("permission denied: worktree isolation {text}"))
}

fn write_targets_reason(targets: Vec<Target>, entered: bool) -> Option<String> {
    targets.into_iter().find_map(|target| match target {
        Target::Path { path, git } => {
            let denial = write_denial(Path::new(&path), git && entered)?;
            Some(if git { git_reason(denial, &path) } else { reason(denial, &path, false) })
        }
        Target::Dynamic(text) => Some(format!(
            "cannot determine the write target of '{text}' (variable, command substitution, glob or relative path after cd)"
        )),
    })
}

/// git 指向其他工作樹時的說明（FR-189-25）：寫出目前的 worktree，並要求在其中執行。
fn git_reason(denial: Denial, shown: &str) -> String {
    match denial {
        Denial::Protected { place, root, .. } => {
            let blocked = format!("blocks access to '{shown}' in {place} of this repository");
            format!("{blocked}. This session is working in the worktree {}. Run git commands there instead.", quoted(&root))
        }
        denial => reason(denial, shown, false),
    }
}

/// 拒絕原因的說明文字。`file_tool` 為 false（Bash）時不提供 Edit 的替代路徑。
fn reason(denial: Denial, shown: &str, file_tool: bool) -> String {
    match denial {
        Denial::Protected { place, root, instead } => {
            let mut text = format!("blocks access to '{shown}' in {place} of this repository");
            if file_tool {
                text += &format!(". This session is working in the worktree {}.", quoted(&root));
                text += &instead.map(|file| format!(" Edit {} instead.", quoted(&file))).unwrap_or_default();
            }
            text
        }
        Denial::Unresolvable => format!("cannot resolve '{shown}' (symbolic link loop or no permission)"),
        Denial::Unlisted(reason) => {
            format!("could not list the worktrees of this repository, so writing to '{shown}' outside the current worktree is blocked ({reason})")
        }
    }
}

#[cfg(test)]
mod tests;
