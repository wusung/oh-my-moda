//! D-135：工具呼叫的分類；唯讀的 Bash 命令另行判定（D-172）；提供本次 session 的受保護路徑例外與啟動旗標指定的路徑。

use super::{file_gate, AgenticLoop};
use crate::tool::exit_plan_mode::ExitPlanMode;
use crate::tool::memory_dir;
use crate::tool::Loss;
use oh_my_moda_config::bash_script::ShellKind;
use oh_my_moda_config::permission::protected::{self, Hit, Session};
use oh_my_moda_config::permission::{auto_scope, classify_tool_in, readonly, ToolClass};
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_config::settings_env::command_home;
use oh_my_moda_config::shell;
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
            match readonly::check(
                &command,
                &self.settings.permissions,
                cwd,
                false,
                self.plan_mode.get(),
                file_gate::roots,
            ) {
                Ok(()) => return ToolClass::ReadOnlyCommand,
                Err(reason) => tracing::debug!("bash command is not read-only: {reason}"),
            }
        }
        let requires_permission = loss.is_some() || self.tools.get(tool_name).is_none_or(|t| t.requires_permission());
        // 只有 Bash 需要知道 shell；其他工具不必因此去選
        let shell = if tool_name == "bash" { shell::current().kind() } else { Default::default() };
        let session = self.protected_session(cwd, home, shell);
        let class_at = |home| classify_tool_in(tool_name, args, cwd, home, requires_permission, &session);
        let class = class_at(home);
        // 設定檔可以另外指定命令的 `HOME`（D-145）；檔案工具由 ommd 執行，不受影響。
        match command_home() {
            Some(other) if tool_name == "bash" && Some(other.as_path()) != home => stricter(class, class_at(Some(&other))),
            _ => class,
        }
    }

    /// `mode` 之下的分類；auto 模式另外判斷符號連結與檔案指令的範圍（D-133）。
    pub(super) fn classify_for(&self, mode: PermissionMode, tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>, loss: Option<&Loss>) -> ToolClass {
        let class = self.classify(tool_name, args, cwd, home, loss);
        if mode != PermissionMode::Auto {
            return class;
        }
        let is_bash = tool_name == "bash";
        let shell = if is_bash { shell::current().kind() } else { Default::default() };
        let command_home = if is_bash { command_home() } else { None };
        auto_scope::refine(class, tool_name, args, cwd, command_home.as_deref().or(home), shell)
    }

    fn protected_session(&self, cwd: &Path, home: Option<&Path>, shell: ShellKind) -> Session {
        let plan_tool = self.tools.get("ExitPlanMode").and_then(|t| t.as_any().downcast_ref::<ExitPlanMode>());
        Session {
            plan: plan_tool.and_then(ExitPlanMode::plan_files).map(|(dir, id)| (cwd.join(dir), id)).filter(|(dir, _)| crate::plan_files::dir_allowed(dir)),
            scratchpad: self.scratchpad_dir.clone(),
            memory: memory_dir::resolve_memory_dir(cwd, home.unwrap_or(Path::new("")), None),
            shell,
            extra: protected::startup().to_vec(),
        }
    }
}

/// 同一個命令以兩個 `HOME` 分類的結果不同時，取較嚴格的；任一邊無法解析路徑時保留這個結果。
fn stricter(a: ToolClass, b: ToolClass) -> ToolClass {
    let rank = |class: &ToolClass| match class {
        ToolClass::AlwaysAsk(_) => 5,
        ToolClass::Guarded { hit: Hit::CriticalRemoval(_), .. } => 4,
        ToolClass::Guarded { hit: Hit::ProtectedWrite(_), .. } => 3,
        ToolClass::Guarded { hit: Hit::UnknownRemoval(_), .. } => 2, // allow 規則可以核准
        ToolClass::UnresolvablePath(_) => 1,
        _ => 0,
    };
    if a == b {
        return a;
    }
    let (high, low) = if rank(&b) > rank(&a) { (b, a) } else { (a, b) };
    match high {
        ToolClass::Guarded { hit, unresolvable } => {
            let low = matches!(low, ToolClass::UnresolvablePath(_) | ToolClass::Guarded { unresolvable: true, .. });
            ToolClass::Guarded { hit, unresolvable: unresolvable || low }
        }
        high if rank(&high) > 0 => high,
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
