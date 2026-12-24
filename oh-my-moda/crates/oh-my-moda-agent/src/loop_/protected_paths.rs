//! D-135：工具呼叫的分類；唯讀的 Bash 命令另行判定（D-172）；提供本次 session 的受保護路徑例外與啟動旗標指定的路徑。

use super::{file_gate, AgenticLoop};
use crate::tool::exit_plan_mode::ExitPlanMode;
use crate::tool::memory::MemoryTool;
use crate::tool::Loss;
use oh_my_moda_config::permission::protected::{self, Session};
use oh_my_moda_config::permission::{classify_tool_in, readonly, ToolClass};
use oh_my_moda_config::settings::PermissionMode;
use serde_json::Value;
use std::path::Path;

impl AgenticLoop {
    /// 分類一次工具呼叫。
    /// D-095：requires_permission=false → ReadOnly（Manual 不逐次詢問）；未登記工具預設 true（fail-safe）。
    /// `loss` 是這次呼叫的 [`crate::tool::Tool::loss`]：免權限的工具有損失時仍需要權限（D-249）。
    pub(super) fn classify(&self, tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>, loss: Option<&Loss>) -> ToolClass {
        if let Some(loss) = loss.filter(|loss| loss.always_ask) {
            return ToolClass::AlwaysAsk(loss.text.clone());
        }
        if let Some(command) = file_gate::bash_command(tool_name, args) {
            match readonly::check(&command, &self.settings.permissions, cwd, false, file_gate::roots) {
                Ok(()) => return ToolClass::ReadOnlyCommand,
                Err(reason) => tracing::debug!("bash command is not read-only: {reason}"),
            }
        }
        let requires_permission = loss.is_some() || self.tools.get(tool_name).is_none_or(|t| t.requires_permission());
        classify_tool_in(tool_name, args, cwd, home, requires_permission, &self.protected_session(cwd, home))
    }

    fn protected_session(&self, cwd: &Path, home: Option<&Path>) -> Session {
        let plan_tool = self.tools.get("ExitPlanMode").and_then(|t| t.as_any().downcast_ref::<ExitPlanMode>());
        Session {
            plan: plan_tool.and_then(ExitPlanMode::plan_files).map(|(dir, id)| (cwd.join(dir), id)),
            scratchpad: self.scratchpad_dir.clone(),
            memory: MemoryTool::dir_from_env(cwd, home),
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
