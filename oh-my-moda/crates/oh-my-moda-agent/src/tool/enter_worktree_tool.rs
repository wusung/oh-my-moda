mod base_ref;

use crate::code_review::git::ReviewEnv;
use crate::repo_git;
use crate::tool::worktree_access::repo::{Repo, Worktrees};
use crate::tool::worktree_access::state::{self, Entry};
use crate::tool::worktree_access::{self, location};
use crate::tool::Tool;
use async_trait::async_trait;
use oh_my_moda_config::settings::Settings;
use serde_json::{json, Value};
use std::any::Any;
use std::env;
use std::fs;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::process::Command;

/// EnterWorktreeTool: 進入或建立 git worktree。
///
/// - 僅提供 `name`：在 `.claude/worktrees/worktree-<name>` 建立新 worktree，
///   分支名為 `worktree-<name>`，基礎分支依據 `worktree.baseRef` 設定。
/// - 提供 `path`：切換至既有的 git worktree 路徑（path 優先於 name）。
/// - 兩者皆未提供則回傳錯誤。
///
/// 進入後由 [`state`] 記錄，供 `ExitWorktreeTool` 回到原目錄；`name` 建立的離開時移除，`path` 進入的保留。
pub struct EnterWorktreeTool {
    settings: Arc<Settings>,
}

impl EnterWorktreeTool {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self { settings }
    }

    /// 解析路徑為絕對路徑（支援相對路徑）。
    fn resolve_path(&self, p: &str) -> anyhow::Result<PathBuf> {
        let path = Path::new(p);
        if path.is_absolute() {
            Ok(path.to_path_buf())
        } else {
            Ok(env::current_dir()?.join(path))
        }
    }

    /// 對位於 `.claude/worktrees/` 外部的有效 worktree 路徑，要求使用者顯式允許。
    /// 互動環境下讀取 y/N；非互動或使用者輸入 n 則拒絕。
    fn confirm_external_worktree(&self, path: &Path) -> anyhow::Result<bool> {
        if !std::io::stdin().is_terminal() {
            // 非互動環境：不自動允許外部 worktree
            return Ok(false);
        }
        let shown = crate::prompt_text::prompt_text("工作樹 '", &path.display().to_string());
        let question = format!("{shown}' 位於 .claude/worktrees/ 外部，是否允許進入？[y/N]: ");
        let mut input = String::new();
        match oh_my_moda_ui::stdin_gate::ask_line(|| crate::loop_helpers::show_question(&question), &mut input) {
            Ok(0) => Ok(false), // EOF
            Ok(_) => Ok(input.trim().to_ascii_lowercase() == "y"),
            Err(_) => Ok(false),
        }
    }

    /// 解析 `path`；必須與目前的庫登記的一筆 linked worktree 完全相同（FR-189-20）。
    /// 一般目錄、子目錄、主工作樹、bare 庫與別的庫都不接受。
    fn registered_worktree(&self, path: &str) -> anyhow::Result<PathBuf> {
        let shown = location::quoted(Path::new(path));
        let real = fs::canonicalize(self.resolve_path(path)?).map_err(|e| anyhow::anyhow!("Cannot open {shown}: {e}"))?;
        let worktrees = Worktrees::list(Path::new(".")).map_err(|e| anyhow::anyhow!("Cannot enter {shown}: {e}"))?;
        // 登記的目錄可能已換成別的內容，再由該目錄本身確認。
        let is_root = || Repo::at(&real).is_some_and(|repo| repo.linked_root.as_ref() == Some(&real));
        if !worktrees.linked.contains(&real) || !is_root() {
            return Err(anyhow::anyhow!(
                "Path {shown} is not a linked worktree of this repository. `path` must be a worktree listed by `git worktree list`, other than the main working tree."
            ));
        }
        Ok(real)
    }

    /// 切換到 `worktree`（FR-189-03）並記錄；後續工具在此目錄執行。回傳附在結果訊息後的警告。
    fn switch_to(worktree: &Path, original_dir: &Path, entry: Entry) -> anyhow::Result<String> {
        env::set_current_dir(worktree)?;
        Ok(state::enter(worktree, original_dir, entry).map(|w| format!("\nWarning: {w}")).unwrap_or_default())
    }
}

#[async_trait]
impl Tool for EnterWorktreeTool {
    fn name(&self) -> String {
        "EnterWorktreeTool".to_string()
    }

    fn description(&self) -> String {
        "Enter or create a git worktree. Provide `name` to create a new worktree under `.claude/worktrees/`, or `path` to switch to an existing worktree.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "description": "Worktree name (branch will be `worktree-<name>`)"
                },
                "path": {
                    "type": "string",
                    "description": "Path to an existing worktree to switch to"
                }
            },
            "additionalProperties": false
        })
    }

    /// `path` 是要切換過去的 worktree，不讀寫其中的檔案（D-148）。
    fn file_use(&self, _args: &Value) -> crate::tool::FileUse {
        crate::tool::FileUse::None
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let name = args.get("name").and_then(|v| v.as_str()).map(|s| s.to_string());
        let path = args.get("path").and_then(|v| v.as_str()).map(|s| s.to_string());

        // FR-189-01：兩者皆未提供則錯誤；同時提供則 path 優先
        if name.is_none() && path.is_none() {
            return Err(anyhow::anyhow!(
                "Either 'name' or 'path' must be provided for EnterWorktreeTool"
            ));
        }

        let original_dir = env::current_dir()?;

        if let Some(p) = path {
            // FR-189-16：之後的檢查、紀錄、顯示與進入都用解析符號連結後的同一個路徑
            let real_path = self.registered_worktree(&p)?;
            // FR-189-04：path 指向 .claude/worktrees/ 外部時，需顯式允許
            if let Err(reason) = location::check_inside_worktrees_dir(&real_path) {
                if !self.confirm_external_worktree(&real_path)? {
                    return Err(anyhow::anyhow!(
                        "Entering worktree outside .claude/worktrees/ not allowed: {} ({reason:#})",
                        location::quoted(&real_path)
                    ));
                }
            }
            let warning = Self::switch_to(&real_path, &original_dir, Entry::Existing)?;
            Ok(json!({
                "operation": "enter",
                "success": true,
                "path": real_path.to_string_lossy(),
                "branch": "existing",
                "message": format!("Switched to existing worktree: {}{warning}", real_path.display())
            }))
        } else {
            let n = name.unwrap();
            let worktree_name = format!("worktree-{}", n);
            let base_ref = base_ref::resolve(&ReviewEnv::new(&original_dir), &self.settings.worktree.base_ref)
                .map_err(|e| anyhow::anyhow!("Failed to create worktree '{}': {}", n, e))?;

            // FR-189-16：建立任何內容之前確認實際位置在專案內；之後只用解析後的路徑
            let worktree_path =
                location::new_worktree(&original_dir, worktree_access::WORKTREES_DIR, &worktree_name)?;

            // 執行 git worktree add -b worktree-<name> <base>；缺少的上層目錄由 git 建立（FR-189-02）
            let output = Command::from(repo_git::command(Path::new("."), &["worktree", "add"])?)
                .arg("-b")
                .arg(&worktree_name)
                .arg(&worktree_path)
                .arg(&base_ref)
                .output()
                .await?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(anyhow::anyhow!(
                    "Failed to create worktree '{}': {}",
                    n, stderr
                ));
            }

            let warning = Self::switch_to(&worktree_path, &original_dir, Entry::Created)?;
            Ok(json!({
                "operation": "enter",
                "success": true,
                "path": worktree_path.to_string_lossy(),
                "branch": worktree_name,
                "message": format!(
                    "Created worktree: {} on branch {}{warning}",
                    worktree_path.display(),
                    worktree_name
                )
            }))
        }
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_schema_has_name_and_path() {
        let settings = Arc::new(Settings::default());
        let tool = EnterWorktreeTool::new(settings);
        let schema = tool.input_schema();
        let props = schema.get("properties").unwrap();
        assert!(props.get("name").is_some());
        assert!(props.get("path").is_some());
        assert_eq!(schema.get("additionalProperties").unwrap(), &json!(false));
    }
}
