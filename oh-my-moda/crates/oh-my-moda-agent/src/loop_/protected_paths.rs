//! D-135：工具呼叫的分類；唯讀的 Bash 命令另行判定（D-172）；提供本次 session 的受保護路徑例外與啟動旗標指定的路徑。

use super::{file_gate, AgenticLoop};
use crate::tool::exit_plan_mode::ExitPlanMode;
use crate::tool::memory::MemoryTool;
use oh_my_moda_config::permission::protected::{self, Session};
use oh_my_moda_config::permission::{classify_tool_in, readonly, ToolClass};
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_config::settings_env::command_home;
use serde_json::Value;
use std::path::Path;

impl AgenticLoop {
    /// 分類一次工具呼叫。
    /// D-095：requires_permission=false → ReadOnly（Manual 不逐次詢問）；未登記工具預設 true（fail-safe）。
    pub(super) fn classify(&self, tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>) -> ToolClass {
        if let Some(command) = file_gate::bash_command(tool_name, args) {
            match readonly::check(&command, &self.settings.permissions, cwd, false, file_gate::roots) {
                Ok(()) => return ToolClass::ReadOnlyCommand,
                Err(reason) => tracing::debug!("bash command is not read-only: {reason}"),
            }
        }
        // D-249：免權限的工具，這次呼叫會造成損失時仍需要權限。
        let requires_permission = self.tools.get(tool_name).is_none_or(|t| t.requires_permission() || t.loss(args).is_some());
        let session = self.protected_session(cwd, home);
        let class_at = |home| classify_tool_in(tool_name, args, cwd, home, requires_permission, &session);
        let class = class_at(home);
        // 設定檔可以另外指定命令的 `HOME`（D-145）；檔案工具由 ommd 執行，不受影響。
        match command_home() {
            Some(other) if tool_name == "bash" && Some(other.as_path()) != home => stricter(class, class_at(Some(&other))),
            _ => class,
        }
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

/// 同一個命令以兩個 `HOME` 分類的結果不同時，取較嚴格的。
fn stricter(a: ToolClass, b: ToolClass) -> ToolClass {
    let guarded = |class: &ToolClass| matches!(class, ToolClass::Guarded { .. } | ToolClass::UnresolvablePath(_));
    match (a, b) {
        (a, _) if guarded(&a) => a,
        (_, b) if guarded(&b) => b,
        (a, b) if a == b => a,
        _ => ToolClass::Other,
    }
}

/// scratchpad 的免詢問（REQ-197-02）不得蓋過受保護路徑的判定。只影響 [`protected::decision`]
/// 處理的模式，其他模式維持原結果。
pub(super) fn overrides_scratchpad(mode: PermissionMode, class: &ToolClass) -> bool {
    protected::decision(mode, class).is_some()
}

#[cfg(all(test, unix))]
mod tests;
