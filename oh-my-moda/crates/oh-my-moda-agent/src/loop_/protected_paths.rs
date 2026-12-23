//! D-135：工具呼叫的分類；提供本次 session 的受保護路徑例外與啟動旗標指定的路徑。

use super::AgenticLoop;
use crate::tool::exit_plan_mode::ExitPlanMode;
use crate::tool::memory::MemoryTool;
use oh_my_moda_config::bash_script::ShellKind;
use oh_my_moda_config::permission::protected::{self, Session};
use oh_my_moda_config::permission::{classify_tool_in, ToolClass};
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_config::shell;
use serde_json::Value;
use std::path::Path;

impl AgenticLoop {
    /// 分類一次工具呼叫。
    /// D-095：requires_permission=false → ReadOnly（Manual 不逐次詢問）；未登記工具預設 true（fail-safe）。
    pub(super) fn classify(&self, tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>) -> ToolClass {
        let requires_permission = self.tools.get(tool_name).map(|t| t.requires_permission()).unwrap_or(true);
        // 只有 Bash 需要知道 shell；其他工具不必因此去選
        let shell = if tool_name == "bash" { shell::current().kind() } else { Default::default() };
        classify_tool_in(tool_name, args, cwd, home, requires_permission, &self.protected_session(cwd, home, shell))
    }

    fn protected_session(&self, cwd: &Path, home: Option<&Path>, shell: ShellKind) -> Session {
        let plan_tool = self.tools.get("ExitPlanMode").and_then(|t| t.as_any().downcast_ref::<ExitPlanMode>());
        Session {
            plan: plan_tool.and_then(ExitPlanMode::plan_files).map(|(dir, id)| (cwd.join(dir), id)),
            scratchpad: self.scratchpad_dir.clone(),
            memory: MemoryTool::dir_from_env(cwd, home),
            shell,
            extra: protected::startup().to_vec(),
        }
    }
}

/// scratchpad 的免詢問（REQ-197-02）不得蓋過受保護路徑的判定。只影響 [`protected::decision`]
/// 處理的模式，其他模式維持原結果。
pub(super) fn overrides_scratchpad(mode: PermissionMode, class: &ToolClass) -> bool {
    protected::decision(mode, class).is_some()
}

#[cfg(all(test, unix))]
mod tests;
