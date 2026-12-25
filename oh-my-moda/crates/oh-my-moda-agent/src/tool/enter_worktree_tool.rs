mod base_ref;

use crate::code_review::git::ReviewEnv;
use crate::active_registry;
use crate::exec_cwd;
use crate::repo_git;
use crate::tool::worktree_access::repo::{Repo, Worktrees};
use crate::tool::worktree_access::state::{self, Entry};
use crate::tool::worktree_access::{self, location};
use crate::tool::{Loss, Tool};
use async_trait::async_trait;
use oh_my_moda_config::settings::Settings;
use serde::Deserialize;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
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
            Ok(exec_cwd::current()?.join(path))
        }
    }

    /// `worktree`（解析後的路徑）在 `.claude/worktrees/` 之外時，進入前要由使用者核准（FR-189-04）。
    fn outside(worktree: &Path) -> Option<Loss> {
        let reason = location::check_inside_worktrees_dir(worktree).err()?;
        let text = format!(
            "Entering worktree outside .claude/worktrees/ not allowed without user approval: {} ({reason:#}). \
             It changes the working directory and where files can be written, and loads the project settings of that worktree.",
            location::quoted(worktree)
        );
        Some(Loss { text, detail: format!("{worktree:?}"), always_ask: true })
    }

    /// 解析 `path`；必須與目前的庫登記的一筆 linked worktree 完全相同（FR-189-20）。
    /// 一般目錄、子目錄、主工作樹、bare 庫與別的庫都不接受。
    fn registered_worktree(&self, path: &str) -> anyhow::Result<PathBuf> {
        let shown = location::quoted(Path::new(path));
        let real = fs::canonicalize(self.resolve_path(path)?).map_err(|e| anyhow::anyhow!("Cannot open {shown}: {e}"))?;
        let worktrees = Worktrees::list(&exec_cwd::current().map_err(|e| anyhow::anyhow!("Cannot enter {shown}: {e}"))?).map_err(|e| anyhow::anyhow!("Cannot enter {shown}: {e}"))?;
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
        exec_cwd::set(worktree);
        // 登記失敗只附警告，不改變進入結果（D-187）。
        let mut warnings: Vec<String> = state::enter(worktree, original_dir, entry).into_iter().collect();
        if let Err(e) = active_registry::update_cwd(worktree) {
            warnings.push(format!("ommd 登記的工作目錄未更新：{e}"));
        }
        Ok(warnings.iter().map(|w| format!("\nWarning: {w}")).collect())
    }

    /// 進入既有的 worktree。`approved` 是使用者核准的內容；核准之後位置可能改變，因此重新檢查。
    fn enter_existing(&self, path: &str, approved: Option<&Loss>) -> anyhow::Result<Value> {
        let original_dir = exec_cwd::current()?;
        // FR-189-16：之後的檢查、紀錄、顯示與進入都用解析符號連結後的同一個路徑
        let real_path = self.registered_worktree(path)?;
        let outside = Self::outside(&real_path);
        if let Some(loss) = outside.as_ref().filter(|_| approved.is_none()) {
            anyhow::bail!("{}", loss.text);
        }
        if outside.as_ref() != approved {
            anyhow::bail!(
                "The worktree at {} changed after this call was approved; nothing was entered. Call EnterWorktreeTool again to continue.",
                location::quoted(Path::new(path))
            );
        }
        let warning = Self::switch_to(&real_path, &original_dir, Entry::Existing)?;
        Ok(json!({
            "operation": "enter",
            "success": true,
            "path": real_path.to_string_lossy(),
            "branch": "existing",
            "message": format!("Switched to existing worktree: {}{warning}", real_path.display())
        }))
    }

    /// 建立並進入 `worktree-<name>`。
    async fn create(&self, name: &str) -> anyhow::Result<Value> {
        let original_dir = exec_cwd::current()?;
        let worktree_name = format!("worktree-{name}");
        let base_ref = base_ref::resolve(&ReviewEnv::new(&original_dir), &self.settings.worktree.base_ref)
            .map_err(|e| anyhow::anyhow!("Failed to create worktree '{name}': {e}"))?;

        // FR-189-16：建立任何內容之前確認實際位置在專案內；之後只用解析後的路徑
        let worktree_path = location::new_worktree(&original_dir, worktree_access::WORKTREES_DIR, &worktree_name)?;

        // 執行 git worktree add -b worktree-<name> <base>；缺少的上層目錄由 git 建立（FR-189-02）
        let output = Command::from(repo_git::command(&original_dir, &["worktree", "add"])?)
            .arg("-b")
            .arg(&worktree_name)
            .arg(&worktree_path)
            .arg(&base_ref)
            .output()
            .await?;
        if !output.status.success() {
            anyhow::bail!("Failed to create worktree '{name}': {}", String::from_utf8_lossy(&output.stderr));
        }

        let warning = Self::switch_to(&worktree_path, &original_dir, Entry::Created)?;
        Ok(json!({
            "operation": "enter",
            "success": true,
            "path": worktree_path.to_string_lossy(),
            "branch": worktree_name,
            "message": format!("Created worktree: {} on branch {worktree_name}{warning}", worktree_path.display())
        }))
    }
}

/// 型別不符或有多餘的參數時，整次呼叫無效，不猜測要做什麼。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    name: Option<String>,
    path: Option<String>,
}

impl Args {
    fn parse(args: &Value) -> anyhow::Result<Self> {
        let parsed = if args.is_object() { Self::deserialize(args).map_err(|e| e.to_string()) } else { Err("expected an object".into()) };
        parsed.map_err(|e| anyhow::anyhow!("Invalid arguments for EnterWorktreeTool: {e}. Nothing was created or entered."))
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

    /// 只有進入 `.claude/worktrees/` 之外的 worktree 需要核准，見 [`Tool::loss`]（FR-189-13）。
    fn requires_permission(&self) -> bool {
        false
    }

    /// 沒有登記的路徑回 `None`，由 `invoke` 拒絕，不詢問。
    fn loss(&self, args: &Value) -> Option<Loss> {
        let path = Args::parse(args).ok()?.path?;
        Self::outside(&self.registered_worktree(&path).ok()?)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        self.invoke_approved(args, None).await
    }

    async fn invoke_approved(&self, args: Value, approved: Option<&Loss>) -> anyhow::Result<Value> {
        // FR-189-01：兩者皆未提供則錯誤；同時提供則 path 優先
        match Args::parse(&args)? {
            Args { path: Some(path), .. } => self.enter_existing(&path, approved),
            Args { name: Some(name), .. } => self.create(&name).await,
            _ => anyhow::bail!("Either 'name' or 'path' must be provided for EnterWorktreeTool"),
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
