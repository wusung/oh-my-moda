use crate::tool::worktree_access;
use crate::tool::Tool;
use async_trait::async_trait;
use oh_my_moda_config::settings::Settings;
use serde_json::{json, Value};
use std::any::Any;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command as SyncCommand;
use std::sync::Arc;
use tokio::process::Command;

/// EnterWorktreeTool: 進入或建立 git worktree。
///
/// - 僅提供 `name`：在 `.claude/worktrees/worktree-<name>` 建立新 worktree，
///   分支名為 `worktree-<name>`，基礎分支依據 `worktree.baseRef` 設定。
/// - 提供 `path`：切換至既有的 git worktree 路徑（path 優先於 name）。
/// - 兩者皆未提供則回傳錯誤。
///
/// 狀態（原始目錄、目前 worktree）持久化於 `.claude/worktrees/.enter_worktree_state.json`，
/// 供 `ExitWorktreeTool` 讀取以回到原目錄並移除 worktree。
pub struct EnterWorktreeTool {
    settings: Arc<Settings>,
}

impl EnterWorktreeTool {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self { settings }
    }

    const STATE_FILE: &'static str = ".enter_worktree_state.json";
    const WORKTREES_DIR: &'static str = ".claude/worktrees";

    /// 解析 worktree.baseRef 設定為 git 修訂本（FR-189-07）。
    /// - "fresh"（預設）：目前分支最新（git branch --show-current，失敗則退回 "main"）
    /// - "head"：目前 HEAD（git rev-parse HEAD，失敗則退回 "HEAD"）
    /// - 其他字串：原樣當作修訂本傳遞給 git
    fn resolve_base_ref(&self) -> anyhow::Result<String> {
        // 從 Settings 讀取 worktree.baseRef
        let base_ref = self.settings.worktree.base_ref.clone();
        match base_ref.as_str() {
            "fresh" => {
                // 以目前主分支最新為基礎
                let output = SyncCommand::new("git")
                    .arg("branch")
                    .arg("--show-current")
                    .output()?;
                if output.status.success() {
                    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if !branch.is_empty() {
                        return Ok(branch);
                    }
                }
                Ok("main".to_string())
            }
            "head" => {
                let output = SyncCommand::new("git")
                    .arg("rev-parse")
                    .arg("HEAD")
                    .output()?;
                if output.status.success() {
                    let head = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if !head.is_empty() {
                        return Ok(head);
                    }
                }
                Ok("HEAD".to_string())
            }
            other => Ok(other.to_string()),
        }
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

    /// 判斷路徑是否位於 `.claude/worktrees/` 目錄內。
    fn is_inside_worktrees_dir(&self, path: &Path) -> bool {
        let worktrees_dir = match env::current_dir() {
            Ok(cwd) => cwd.join(Self::WORKTREES_DIR),
            Err(_) => return false,
        };
        let normalized = |p: &Path| {
            let mut out = PathBuf::new();
            for comp in p.components() {
                match comp {
                    std::path::Component::CurDir => {}
                    std::path::Component::ParentDir => { out.pop(); }
                    std::path::Component::Normal(s) => out.push(s),
                    std::path::Component::RootDir => out.push(Path::new("/")),
                    std::path::Component::Prefix(p) => out.push(p.as_os_str()),
                }
            }
            out
        };
        let root = normalized(&worktrees_dir);
        let target = normalized(path);
        target.starts_with(&root)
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

    /// 驗證路徑是否為有效的 git worktree。
    fn is_valid_worktree(&self, path: &Path) -> bool {
        let status = SyncCommand::new("git")
            .arg("rev-parse")
            .arg("--is-inside-work-tree")
            .current_dir(path)
            .output();
        match status {
            Ok(out) => out.status.success(),
            Err(_) => false,
        }
    }

    /// 持久化 enter 狀態（原始目錄、目前 worktree、工作樹名稱）。
    ///
    /// 狀態檔寫入 `<git 庫根目錄>/.claude/worktrees/`（見 worktree_access::state_dir），
    /// 而非處理序 cwd，因此進入 worktree 切換 cwd 後，ExitWorktreeTool 仍能定位同一檔案。
    fn save_state(
        &self,
        original_dir: &Path,
        current_worktree: &Path,
        worktree_name: Option<&str>,
    ) -> anyhow::Result<()> {
        let worktrees_dir = worktree_access::state_dir().unwrap_or_else(|| {
            env::current_dir()
                .map(|cwd| cwd.join(Self::WORKTREES_DIR))
                .unwrap_or_default()
        });
        fs::create_dir_all(&worktrees_dir)?;
        let state_path = worktrees_dir.join(Self::STATE_FILE);
        let state = json!({
            "original_dir": original_dir.to_string_lossy(),
            "current_worktree": current_worktree.to_string_lossy(),
            "worktree_name": worktree_name
        });
        fs::write(&state_path, serde_json::to_string_pretty(&state)?)?;
        Ok(())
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
            // FR-189-03：切換既有 worktree，驗證是有效的 git worktree
            let abs_path = self.resolve_path(&p)?;
            if !self.is_valid_worktree(&abs_path) {
                return Err(anyhow::anyhow!(
                    "Path '{}' is not a valid git worktree",
                    p
                ));
            }
            // FR-189-04：path 指向 .claude/worktrees/ 外部時，需顯式允許
            if !self.is_inside_worktrees_dir(&abs_path) {
                if !self.confirm_external_worktree(&abs_path)? {
                    return Err(anyhow::anyhow!(
                        "Entering worktree outside .claude/worktrees/ not allowed: {}",
                        abs_path.display()
                    ));
                }
            }
            self.save_state(&original_dir, &abs_path, None)?;
            // FR-189-03：切換處理序工作目錄至目標 worktree，後續工具在此目錄執行
            std::env::set_current_dir(&abs_path)?;
            Ok(json!({
                "operation": "enter",
                "success": true,
                "path": abs_path.to_string_lossy(),
                "branch": "existing",
                "message": format!("Switched to existing worktree: {}", abs_path.display())
            }))
        } else {
            let n = name.unwrap();
            let worktree_name = format!("worktree-{}", n);
            let worktrees_dir = env::current_dir()?.join(Self::WORKTREES_DIR);
            let worktree_path = worktrees_dir.join(&worktree_name);

            // FR-189-02：若 .claude/worktrees/ 不存在則先建立
            fs::create_dir_all(&worktrees_dir)?;

            let base_ref = self.resolve_base_ref()?;

            // 執行 git worktree add -b worktree-<name> <base>
            let output = Command::new("git")
                .arg("worktree")
                .arg("add")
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

            self.save_state(&original_dir, &worktree_path, Some(&n))?;
            // FR-189-03：切換處理序工作目錄至新 worktree，後續工具在此目錄執行
            std::env::set_current_dir(&worktree_path)?;

            Ok(json!({
                "operation": "enter",
                "success": true,
                "path": worktree_path.to_string_lossy(),
                "branch": worktree_name,
                "message": format!(
                    "Created worktree: {} on branch {}",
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
