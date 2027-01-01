//! plan 模式的工具判定（D-314，REQ-203 FR-203-01、FR-203-06）。
//!
//! 由權限閘門（`gate_sync`）呼叫：deny 規則 → plan 判定 → 詢問。allow 規則與使用者核准都不能略過。
//! D-384：有本機使用者可問時，`write`／`edit` 不拒絕而改為詢問（allow 規則與 hook allow 也要問）。

use super::tool_permission::is_readonly_tool;
use super::AgenticLoop;
use crate::tool::file_access::FileTarget;
use crate::tool::ExitPlanMode;
use oh_my_moda_config::settings::PermissionPrompts;
use std::io::IsTerminal;

/// plan 模式的寫檔能否詢問本機使用者。`-p` 一律看 `headless`：設了 prompt tool 也不算（D-444 會改一般檔案）。
fn can_ask(headless: bool, stdin_tty: bool, remote: bool, prompts: PermissionPrompts) -> bool {
    !headless && stdin_tty && !remote && prompts != PermissionPrompts::Deny
}

/// plan 模式下一次呼叫的寫檔處理。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlanWrite {
    /// 不是互動或遠端的 `write`／`edit`：照一般 plan 規則。
    Other,
    /// 改為詢問本機使用者。
    Ask,
    /// `-p` 或遠端的 `write`／`edit`：一律拒絕，含受保護路徑。
    Refuse,
}

impl AgenticLoop {
    /// `prompts` 是套用設定閘門後的值。
    pub(super) fn plan_write(&self, tool_name: &str, prompts: PermissionPrompts) -> PlanWrite {
        if !matches!(tool_name, "write" | "edit") {
            return PlanWrite::Other;
        }
        let headless = self.settings.permissions.headless;
        let remote = self.local_approver.is_some();
        if headless || remote {
            PlanWrite::Refuse
        } else if can_ask(headless, std::io::stdin().is_terminal(), remote, prompts) {
            PlanWrite::Ask
        } else {
            PlanWrite::Other
        }
    }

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
            // 計畫檔例外只給主會話的 `write`／`edit`。
            Some(target) if matches!(tool_name, "write" | "edit") && !self.is_subagent && self.is_own_plan_file(target) => None,
            Some(target) => Some(format!("Cannot write to {} while in plan mode.", target.path().display())),
            None => Some(format!("Cannot call {tool_name} while in plan mode.")),
        }
    }

    /// 本會話的計畫檔：計畫目錄下的 `<ID>-<數字>.md`，ID 取 `ExitPlanMode`（沒有該工具時為會話 ID）。
    /// 連結與目錄的條件見 [`crate::plan_files::writable_in`]。
    pub(super) fn is_own_plan_file(&self, target: &FileTarget) -> bool {
        let path = target.path();
        let plan_tool = self.tools.get("ExitPlanMode").and_then(|t| t.as_any().downcast_ref::<ExitPlanMode>());
        let id = plan_tool.and_then(ExitPlanMode::plan_files).map_or_else(|| self.session_id().to_string(), |(_, id)| id);
        let numbered = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(&id)?.strip_prefix('-')?.strip_suffix(".md"))
            .is_some_and(|seq| !seq.is_empty() && seq.bytes().all(|b| b.is_ascii_digit()));
        numbered && crate::plan_files::writable_in(&self.settings.permissions.plans_directory, path)
    }
}

#[cfg(test)]
mod tests;
