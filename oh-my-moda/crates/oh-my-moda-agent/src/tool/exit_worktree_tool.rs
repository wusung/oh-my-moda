use crate::tool::worktree_access;
use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// ExitWorktreeTool: 回到調用 `EnterWorktreeTool` 之前的原始工作目錄，
/// 並移除對應的 worktree。無輸入參數。
///
/// 讀取 `.claude/worktrees/.enter_worktree_state.json` 取得原始目錄與
/// worktree 路徑，執行 `git worktree remove` 後刪除狀態文件。
pub struct ExitWorktreeTool;

impl ExitWorktreeTool {
    pub fn new() -> Self {
        Self
    }

    const STATE_FILE: &'static str = ".enter_worktree_state.json";
    const WORKTREES_DIR: &'static str = ".claude/worktrees";

    /// 讀取 enter 狀態文件。
    ///
    /// 狀態檔位於 `<git 庫根目錄>/.claude/worktrees/`（見 worktree_access::state_dir），
    /// 與 EnterWorktreeTool 儲存位置一致；進入 worktree 後 cwd 已改變，因此不能
    /// 以處理序 cwd 定位。
    fn load_state() -> Option<serde_json::Value> {
        let state_path = worktree_access::state_dir()
            .map(|dir| dir.join(Self::STATE_FILE))
            .or_else(|| {
                env::current_dir()
                    .ok()
                    .map(|cwd| cwd.join(Self::WORKTREES_DIR).join(Self::STATE_FILE))
            });
        let state_path = match state_path {
            Some(p) => p,
            None => return None,
        };
        let content = fs::read_to_string(&state_path).ok()?;
        serde_json::from_str(&content).ok()
    }

    /// 刪除狀態文件。
    fn remove_state() -> anyhow::Result<()> {
        let state_path = worktree_access::state_dir()
            .map(|dir| dir.join(Self::STATE_FILE))
            .or_else(|| {
                env::current_dir()
                    .ok()
                    .map(|cwd| cwd.join(Self::WORKTREES_DIR).join(Self::STATE_FILE))
            });
        let Some(state_path) = state_path else {
            return Ok(());
        };
        if state_path.exists() {
            fs::remove_file(&state_path)?;
        }
        Ok(())
    }

    /// 檢查 worktree 內是否有未提交的變更（git status --porcelain 非空）。
    fn has_uncommitted_changes(path: &Path) -> anyhow::Result<bool> {
        let output = Command::new("git")
            .arg("-C")
            .arg(path)
            .arg("status")
            .arg("--porcelain")
            .output()?;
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

    /// 執行 git worktree remove <path>。
    fn remove_worktree(path: &Path) -> anyhow::Result<()> {
        let output = Command::new("git")
            .arg("worktree")
            .arg("remove")
            .arg(path)
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to remove worktree '{}': {}", path.display(), stderr);
        }
        Ok(())
    }
}

#[async_trait]
impl Tool for ExitWorktreeTool {
    fn name(&self) -> String {
        "ExitWorktreeTool".to_string()
    }

    fn description(&self) -> String {
        "Exit the current git worktree: return to the original working directory and remove the worktree.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false
        })
    }

    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        let state = Self::load_state().ok_or_else(|| {
            anyhow::anyhow!("No active worktree session. Call EnterWorktreeTool first.")
        })?;

        let original_dir = state
            .get("original_dir")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Invalid worktree state: missing original_dir"))?;
        let current_worktree = state
            .get("current_worktree")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Invalid worktree state: missing current_worktree"))?;

        // FR-189-05：移除前檢查未提交的變更，有變更則詢問使用者確認
        let worktree_path = PathBuf::from(current_worktree);
        if Self::has_uncommitted_changes(&worktree_path)? {
            if !Self::confirm_remove_dirty_worktree(&worktree_path)? {
                return Ok(json!({
                    "operation": "exit",
                    "success": false,
                    "original_dir": original_dir,
                    "removed_worktree": current_worktree,
                    "message": format!(
                        "Worktree '{}' has uncommitted changes; removal cancelled by user",
                        worktree_path.display()
                    )
                }));
            }
        }
        // FR-189-02：先回到原始目錄，否則無法移除處理序當前所在的 worktree
        let original_path = PathBuf::from(original_dir);
        if std::env::set_current_dir(&original_path).is_err() {
            // 原始目錄已不存在，嘗試退回 worktree 根的上一層以避免 remove 失敗
            if let Some(parent) = worktree_path.parent() {
                let _ = std::env::set_current_dir(parent);
            }
        }
        Self::remove_worktree(&worktree_path)?;

        // 刪除狀態文件
        Self::remove_state()?;

        Ok(json!({
            "operation": "exit",
            "success": true,
            "original_dir": original_dir,
            "removed_worktree": current_worktree,
            "message": format!(
                "Returned to original directory: {}; removed worktree: {}",
                original_dir,
                worktree_path.display()
            )
        }))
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
