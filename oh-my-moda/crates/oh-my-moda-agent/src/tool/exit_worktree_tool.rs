use crate::repo_git;
use crate::tool::worktree_access::location::quoted;
use crate::tool::worktree_access::repo::{Repo, Worktrees};
use crate::tool::worktree_access::state::{self, Entry, WorktreeState};
use crate::tool::Tool;
use anyhow::{anyhow, bail};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::env;
use std::io::IsTerminal;
use std::path::Path;

/// ExitWorktreeTool: 回到調用 `EnterWorktreeTool` 之前的原始工作目錄。無輸入參數。
///
/// 只能離開這個會話進入的 worktree（[`state`]），使用前先驗證；驗證不過時不切換目錄，也不移除任何內容。
/// ommd 為這個會話建立的 worktree 以 `git worktree remove` 移除；以 `path` 進入的保留（FR-189-18）。
pub struct ExitWorktreeTool;

impl ExitWorktreeTool {
    pub fn new() -> Self {
        Self
    }

    /// 檢查 worktree 內是否有未提交的變更（git status --porcelain 非空）。
    fn has_uncommitted_changes(path: &Path) -> anyhow::Result<bool> {
        let Ok(mut command) = repo_git::command(path, &["status", "--porcelain"]) else {
            return Ok(true); // 未受信任的 repo 設定了要執行的程式，不執行 git status（D-114）
        };
        let output = command.output()?;
        if !output.status.success() {
            // 無法取得狀態，視為有變更以採保守態度
            return Ok(true);
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(!stdout.trim().is_empty())
    }

    /// 對有未提交變更的 worktree，要求使用者顯式確認是否仍要移除。
    /// 互動環境下讀取 y/N；非互動或使用者輸入 n 則拒絕。
    fn confirm_remove_dirty_worktree(path: &Path) -> anyhow::Result<bool> {
        if !std::io::stdin().is_terminal() {
            return Ok(false);
        }
        let shown = crate::prompt_text::prompt_text("工作樹 '", &path.display().to_string());
        let question = format!("{shown}' 內有未提交的變更，是否仍要移除？[y/N]: ");
        let mut input = String::new();
        match oh_my_moda_ui::stdin_gate::ask_line(|| crate::loop_helpers::show_question(&question), &mut input) {
            Ok(0) => Ok(false), // EOF
            Ok(_) => Ok(input.trim().to_ascii_lowercase() == "y"),
            Err(_) => Ok(false),
        }
    }

    /// 在主工作樹執行 `git worktree remove`，不依賴原目錄；失敗時目前目錄不變。
    fn remove_worktree(main: &Path, path: &Path) -> anyhow::Result<()> {
        let output = repo_git::command(main, &["worktree", "remove"])?.arg(path).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("Failed to remove worktree '{}': {}", path.display(), stderr);
        }
        Ok(())
    }

    /// 回到原目錄；已不存在時改回主工作樹。回傳給使用者的說明。
    fn go_back(state: &WorktreeState, main: &Path) -> anyhow::Result<String> {
        let original = &state.original_dir;
        if env::set_current_dir(original).is_ok() {
            return Ok(format!("Returned to original directory: {}", original.display()));
        }
        env::set_current_dir(main).map_err(|e| anyhow!("Cannot return to {} or {}: {e}", quoted(original), quoted(main)))?;
        Ok(format!(
            "The original directory {} no longer exists; returned to the main working tree instead: {}",
            quoted(original),
            main.display()
        ))
    }

    /// worktree 目錄已被刪除，目前目錄也因此不存在：只回到原目錄，不執行移除。
    /// 否則會話之後的命令都會失敗。
    fn leave_deleted(state: &WorktreeState) -> anyhow::Result<Value> {
        if state.worktree.symlink_metadata().is_ok() {
            bail!("Cannot exit worktree: the current directory no longer exists. Nothing was removed.");
        }
        let main = Worktrees::list(&state.common_dir).map_or_else(|_| state.common_dir.clone(), |list| list.main);
        let returned = Self::go_back(state, &main)?;
        state::clear();
        let note = format!("the worktree {} had already been deleted, so nothing was removed", quoted(&state.worktree));
        Ok(result(state, None, format!("{returned}; {note}")))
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

#[async_trait]
impl Tool for ExitWorktreeTool {
    fn name(&self) -> String {
        "ExitWorktreeTool".to_string()
    }

    fn description(&self) -> String {
        "Exit the git worktree this session entered and return to the original working directory. A worktree created for this session is removed; one entered with `path` is kept.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        })
    }

    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        let cwd = env::current_dir();
        let repo = cwd.as_ref().ok().and_then(|cwd| Repo::at(cwd));
        if let Some(repo) = &repo {
            state::log_old_file(repo);
        }
        let Some(state) = state::current() else {
            bail!(
                "No active worktree session: ExitWorktreeTool can only leave a worktree that this session entered. \
                 The working directory was not changed and nothing was removed."
            );
        };
        if cwd.is_err() {
            return Self::leave_deleted(&state);
        }
        let verified = match &repo {
            Some(repo) => state::verify(&state, repo),
            None => Err("the current directory is not in a git repository".into()),
        };
        let worktree = &state.worktree;
        let main = match verified {
            Ok(worktrees) => worktrees.main,
            Err(reason) => bail!(
                "Cannot exit worktree {}: {reason}. The working directory was not changed and nothing was removed.",
                quoted(worktree)
            ),
        };
        if state.entry == Entry::Existing {
            let returned = Self::go_back(&state, &main)?;
            state::clear();
            let note = format!("kept worktree: {} (this session did not create it)", worktree.display());
            return Ok(result(&state, None, format!("{returned}; {note}")));
        }

        // FR-189-05：移除前檢查未提交的變更，有變更則詢問使用者確認
        if Self::has_uncommitted_changes(worktree)? && !Self::confirm_remove_dirty_worktree(worktree)? {
            return Ok(json!({
                "operation": "exit",
                "success": false,
                "original_dir": state.original_dir.to_string_lossy(),
                "removed_worktree": worktree.to_string_lossy(),
                "message": format!(
                    "Worktree '{}' has uncommitted changes; removal cancelled by user",
                    worktree.display()
                )
            }));
        }
        Self::remove_worktree(&main, worktree)?;
        state::clear();
        let returned = Self::go_back(&state, &main)?;
        Ok(result(&state, Some(worktree), format!("{returned}; removed worktree: {}", worktree.display())))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_schema_no_properties() {
        let tool = ExitWorktreeTool::new();
        let schema = tool.input_schema();
        let props = schema.get("properties").unwrap();
        assert!(props.as_object().unwrap().is_empty());
        assert_eq!(schema.get("additionalProperties").unwrap(), &json!(false));
    }
}
