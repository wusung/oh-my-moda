mod branch;

use crate::tool::worktree_access::changes::Changes;
use crate::tool::worktree_access::location::quoted;
use crate::tool::worktree_access::repo::{head_branch, Repo, Worktrees};
use crate::tool::worktree_access::state::{self, Entry, WorktreeState};
use crate::tool::{Loss, Tool};
use crate::repo_git;
use anyhow::{anyhow, bail};
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{json, Value};
use std::any::Any;
use crate::exec_cwd;
use std::path::{Path, PathBuf};

const NOTHING_DONE: &str = "The working directory was not changed and nothing was removed.";

/// ExitWorktreeTool: 離開這個會話進入的 worktree，回到原目錄（FR-189-26）。
///
/// 只能離開這個會話進入的 worktree（[`state`]），使用前先驗證；驗證不過時不切換目錄，也不移除任何內容。
/// `remove` 只移除 ommd 為這個會話建立的 worktree。有變更時須有 `discard_changes: true`，並由一般的
/// 權限流程核准（[`Tool::loss`]）；移除前再檢查一次，與核准的內容不同就拒絕。
pub struct ExitWorktreeTool;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Keep,
    Remove,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    action: Action,
    #[serde(default)]
    discard_changes: bool,
}

impl Args {
    fn parse(args: &Value) -> anyhow::Result<Self> {
        let parsed = if args.is_object() { Self::deserialize(args).map_err(|e| e.to_string()) } else { Err("expected an object".into()) };
        parsed.map_err(|e| anyhow!("Invalid arguments for ExitWorktreeTool: {e}. {NOTHING_DONE}"))
    }
}

/// 目前的會話與通過驗證的 worktree。
struct Current {
    state: WorktreeState,
    main: PathBuf,
}

impl Current {
    /// 目前目錄必須存在；不存在時見 [`ExitWorktreeTool::leave_deleted`]。
    fn verified(state: WorktreeState, repo: Option<&Repo>) -> anyhow::Result<Self> {
        let verified = match repo {
            Some(repo) => state::verify(&state, repo),
            None => Err("the current directory is not in a git repository".into()),
        };
        match verified {
            Ok(worktrees) => Ok(Self { state, main: worktrees.main }),
            Err(reason) => bail!("Cannot exit worktree {}: {reason}. {NOTHING_DONE}", quoted(&state.worktree)),
        }
    }

    /// 回到原目錄；已不存在時改回主工作樹。回傳給使用者的說明。
    fn go_back(&self) -> anyhow::Result<String> {
        go_back(&self.state, &self.main)
    }

    fn keep(&self) -> anyhow::Result<Value> {
        let worktree = &self.state.worktree;
        let branch = head_branch(worktree).map_or_else(|| "not on a branch, or git could not tell".to_string(), |b| format!("on branch {b}"));
        let returned = self.go_back()?;
        let warning = left();
        Ok(result(&self.state, None, format!("{returned}; kept worktree: {} ({branch}){warning}", worktree.display())))
    }

    /// `approved` 是使用者核准捨棄的內容；`auto` 模式沒有 `discard` 也會詢問，核准後同樣可以移除。
    fn remove(&self, discard: bool, approved: Option<&Loss>) -> anyhow::Result<Value> {
        let worktree = &self.state.worktree;
        if self.state.entry == Entry::Existing {
            bail!(
                "Cannot remove worktree {}: this session did not create it. Use action \"keep\" to leave it. {NOTHING_DONE}",
                quoted(worktree)
            );
        }
        let changes = Changes::inspect(&self.state, &self.main);
        let loss = changes.loss();
        if let Some(loss) = loss.as_ref().filter(|_| !discard && approved.is_none()) {
            bail!(
                "{} Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, \
                 or use action \"keep\" to keep the worktree. {NOTHING_DONE}",
                loss.text
            );
        }
        if loss.as_ref() != approved {
            let now = loss.map_or_else(|| "The worktree has no changes now.".to_string(), |loss| loss.text);
            bail!("The worktree changed after this call was approved. {now} Call ExitWorktreeTool again to continue. {NOTHING_DONE}");
        }
        let (created, current) = (branch::created(&self.state), head_branch(worktree));
        if let Err(reason) = remove_worktree(&self.main, worktree, approved.is_some()) {
            return Err(self.removal_failed(&reason, current.or(created).as_deref()));
        }
        let warning = left();
        let branch = branch::delete(&self.main, &self.state.common_dir, created.as_deref(), current.as_deref(), changes.head());
        let deleted = branch.is_ok().then_some(created);
        let note = branch.unwrap_or_else(|kept| kept);
        let removed = format!("removed worktree: {}; {note}", worktree.display());
        let returned = self.go_back().map_err(|e| anyhow!("{e:#}; {removed}"))?;
        let mut result = result(&self.state, Some(worktree), format!("{returned}; {removed}{warning}"));
        result["deleted_branch"] = json!(deleted);
        Ok(result)
    }

    /// 說明目前在哪個目錄、哪些東西還在。git 通常在刪除之前就拒絕，此時留在 worktree 並保留狀態。
    /// 刪到一半才失敗時 git 仍會取消登記，之後過不了驗證，因此直接回到原目錄。
    fn removal_failed(&self, reason: &str, branch: Option<&str>) -> anyhow::Error {
        let worktree = quoted(&self.state.worktree);
        let branch = branch.map_or_else(String::new, |b| format!(" Branch {b} was not deleted."));
        let registered = Worktrees::list(&self.main).map_or(true, |list| list.linked.contains(&self.state.worktree));
        if registered && self.state.worktree.is_dir() {
            return anyhow!(
                "Failed to remove worktree {worktree}: {reason}. The worktree still exists and the working directory was not changed.{branch}"
            );
        }
        let place = match self.go_back() {
            Ok(returned) => format!("{returned}{}", left()),
            Err(e) => format!("{e:#}"),
        };
        let left = if self.state.worktree.symlink_metadata().is_ok() {
            "Git no longer lists the worktree, and some of its files may already be deleted; delete the directory yourself."
        } else {
            "Its directory was deleted."
        };
        anyhow!("Failed to remove worktree {worktree} completely: {reason}. {left}{branch} {place}.")
    }
}

/// 清除狀態；有警告時回傳附在結果訊息後的文字。
fn left() -> String {
    state::clear().map(|warning| format!("\nWarning: {warning}")).unwrap_or_default()
}

/// 在主工作樹執行 `git worktree remove`，不依賴原目錄。
/// `--force` 只帶一次：以 `git worktree lock` 鎖住的仍會失敗。
fn remove_worktree(main: &Path, path: &Path, force: bool) -> Result<(), String> {
    let mut command = repo_git::command(main, &["worktree", "remove"]).map_err(|e| e.to_string())?;
    if force {
        command.arg("--force");
    }
    let output = command.arg(path).output().map_err(|e| format!("cannot run git: {e}"))?;
    if output.status.success() {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
}

fn go_back(state: &WorktreeState, main: &Path) -> anyhow::Result<String> {
    let original = &state.original_dir;
    if original.is_dir() {
        repair_process_dir(&state.worktree, original);
        exec_cwd::set(original);
        return Ok(format!("Returned to original directory: {}", original.display()));
    }
    repair_process_dir(&state.worktree, main);
    exec_cwd::set(main);
    Ok(format!(
        "The original directory {} no longer exists; returned to the main working tree instead: {}",
        quoted(original),
        main.display()
    ))
}

/// 行程目錄（`ommd --worktree` 啟動時切入）落在已刪除的 worktree 內時，改到 `target`，
/// 否則行程之後所有依行程目錄的讀取（`current_dir`、設定載入）都會失敗。worktree 仍存在時不動。
fn repair_process_dir(worktree: &Path, target: &Path) {
    if worktree.symlink_metadata().is_ok() {
        return;
    }
    let stranded = std::env::current_dir().map_or(true, |dir| dir.starts_with(worktree));
    if stranded {
        let _ = std::env::set_current_dir(target);
    }
}

fn result(state: &WorktreeState, removed: Option<&Path>, message: String) -> Value {
    json!({
        "operation": "exit",
        "success": true,
        "original_dir": state.original_dir.to_string_lossy(),
        "removed_worktree": removed.map(|path| path.to_string_lossy()),
        "message": message
    })
}

impl ExitWorktreeTool {
    pub fn new() -> Self {
        Self
    }

    /// worktree 目錄已被刪除，目前目錄也因此不存在：只回到原目錄，不執行移除。
    /// 否則會話之後的命令都會失敗。
    fn leave_deleted(state: &WorktreeState) -> anyhow::Result<Value> {
        if state.worktree.symlink_metadata().is_ok() {
            bail!("Cannot exit worktree: the current directory no longer exists. Nothing was removed.");
        }
        let main = Worktrees::list(&state.common_dir).map_or_else(|_| state.common_dir.clone(), |list| list.main);
        let returned = go_back(state, &main)?;
        let warning = left();
        let note = format!("the worktree {} had already been deleted, so nothing was removed", quoted(&state.worktree));
        Ok(result(state, None, format!("{returned}; {note}{warning}")))
    }

    /// 只有 `remove` 加 `discard_changes: true` 會捨棄變更；其他呼叫不是保留，就是在有變更時拒絕。
    fn discarded(args: &Value) -> Option<Loss> {
        if !Args::parse(args).ok()?.discard_changes {
            return None;
        }
        Self::pending_removal(args)
    }

    /// `remove` 會捨棄的變更，不論 `discard_changes`；`auto` 模式的詢問（FR-189-13 `auto` 欄）與 [`Self::discarded`] 共用。
    fn pending_removal(args: &Value) -> Option<Loss> {
        let args = Args::parse(args).ok()?;
        let state = state::current().filter(|state| state.entry == Entry::Created)?;
        if args.action != Action::Remove {
            return None;
        }
        let repo = Repo::at(&exec_cwd::current().ok()?);
        let current = Current::verified(state, repo.as_ref()).ok()?;
        Changes::inspect(&current.state, &current.main).loss()
    }

    fn exit(args: &Value, approved: Option<&Loss>) -> anyhow::Result<Value> {
        let args = Args::parse(args)?;
        // 目錄已被刪除時不算有效的工作目錄，走 leave_deleted。
        let cwd = exec_cwd::current().and_then(|dir| if dir.is_dir() { Ok(dir) } else { Err(std::io::Error::other("directory removed")) });
        let repo = cwd.as_ref().ok().and_then(|cwd| Repo::at(cwd));
        if let Some(repo) = &repo {
            state::log_old_file(repo);
        }
        let Some(state) = state::current() else {
            bail!("No active worktree session: ExitWorktreeTool can only leave a worktree that this session entered. {NOTHING_DONE}");
        };
        if cwd.is_err() {
            return Self::leave_deleted(&state);
        }
        let current = Current::verified(state, repo.as_ref())?;
        match args.action {
            Action::Keep => current.keep(),
            Action::Remove => current.remove(args.discard_changes, approved),
        }
    }
}

#[async_trait]
impl Tool for ExitWorktreeTool {
    fn name(&self) -> String {
        "ExitWorktreeTool".to_string()
    }

    fn description(&self) -> String {
        "Exit the git worktree this session entered and return to the original working directory. \
         Use this only when the user asks to leave the worktree. \
         `action: \"keep\"` keeps the worktree and its branch; `action: \"remove\"` deletes both. \
         A worktree entered with `path` can only be kept. \
         If the worktree has uncommitted files, commits that are not on the original branch, or running background tasks, \
         `remove` is refused unless `discard_changes` is true: confirm with the user before setting it, because the work is lost permanently."
            .to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["keep", "remove"],
                    "description": "`keep` leaves the worktree and its branch in place; `remove` deletes both"
                },
                "discard_changes": {
                    "type": "boolean",
                    "description": "Only used with `remove`. Must be true to remove a worktree that has changes. Confirm with the user first"
                }
            },
            "required": ["action"],
            "additionalProperties": false
        })
    }

    /// 只有會捨棄變更的呼叫需要核准，見 [`Tool::loss`]。
    fn requires_permission(&self) -> bool {
        false
    }

    fn loss(&self, args: &Value) -> Option<Loss> {
        Self::discarded(args)
    }

    /// FR-189-13 `auto` 欄：有變更的 `remove`（7f）一律詢問，不論有無 `discard_changes`。
    fn auto_ask(&self, args: &Value) -> Option<Loss> {
        Self::pending_removal(args)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        Self::exit(&args, None)
    }

    async fn invoke_approved(&self, args: Value, approved: Option<&Loss>) -> anyhow::Result<Value> {
        Self::exit(&args, approved)
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[cfg(test)]
mod tests;
