//! plan 模式的工具判定（D-314，REQ-203 FR-203-01、FR-203-06）。
//!
//! 由權限閘門（`gate_sync`）呼叫：deny 規則 → plan 判定 → 詢問。allow 規則與使用者核准都不能略過。

use super::tool_permission::is_readonly_tool;
use super::AgenticLoop;
use crate::tool::file_access::FileTarget;
use crate::tool::ExitPlanMode;
use oh_my_moda_config::plans_dir::resolve_plans_dir;

impl AgenticLoop {
    /// plan 模式下不執行這個工具的原因；`None` 表示照一般權限規則處理。
    pub(super) fn plan_denial(&self, tool_name: &str, target: Option<&FileTarget>) -> Option<String> {
        // Bash 與 Agent 照一般權限規則：Bash 可能只是讀取，子代理沿用 plan 模式。
        if is_readonly_tool(tool_name) || matches!(tool_name, "bash" | "Agent") {
            return None;
        }
        let tool = self.tools.get(tool_name)?;
        if !tool.requires_permission() || tool.read_only_hint() {
            return None;
        }
        match target {
            Some(target) if self.is_own_plan_file(target) => None,
            Some(target) => Some(format!("Cannot write to {} while in plan mode.", target.path().display())),
            None => Some(format!("Cannot call {tool_name} while in plan mode.")),
        }
    }

    /// 本會話的計畫檔：計畫目錄下的 `<ID>-<數字>.md`，ID 取 `ExitPlanMode`（沒有該工具時為會話 ID）。符號連結不算；目錄以解析後的路徑比對。
    pub(super) fn is_own_plan_file(&self, target: &FileTarget) -> bool {
        let path = target.path();
        let plan_tool = self.tools.get("ExitPlanMode").and_then(|t| t.as_any().downcast_ref::<ExitPlanMode>());
        let id = plan_tool.and_then(ExitPlanMode::plan_files).map_or_else(|| self.session_id().to_string(), |(_, id)| id);
        let numbered = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(&id)?.strip_prefix('-')?.strip_suffix(".md"))
            .is_some_and(|seq| !seq.is_empty() && seq.bytes().all(|b| b.is_ascii_digit()));
        if !numbered || path.is_symlink() {
            return false;
        }
        let Ok(dir) = resolve_plans_dir(&self.settings.permissions.plans_directory) else { return false };
        let parent = path.parent().and_then(|p| p.canonicalize().ok());
        parent.is_some() && parent == dir.canonicalize().ok()
    }
}

#[cfg(test)]
mod tests;
