//! 工具分派前執行 PreToolUse hook（BOOT-3），並呈現 hook 失敗提示（D-075）。
use super::AgenticLoop;
use oh_my_moda_hooks::PreToolUseDecision;
use serde_json::Value;

impl AgenticLoop {
    /// 執行符合的 PreToolUse hook；被擋下時回傳給模型的完整拒絕訊息。
    ///
    /// hook 失敗預設不阻擋（對標 Claude Code，REQ-145 FR-145-02）：互動模式顯示
    /// `PreToolUse:<工具> hook failed` 與細節，`-p` 不提示；一律不送給模型。
    /// 設 `"onFailure": "block"` 的 hook 失敗時阻擋，訊息不加前綴（FR-145-05）。
    pub(super) async fn pre_tool_hook_denial(
        &self,
        tool_name: &str,
        args: &Value,
        render_tool_events: bool,
    ) -> Option<String> {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let outcome = self
            .hooks
            .run_pre_tool_use(tool_name, args, &self.session_id, &cwd, self.scratchpad_dir.as_deref())
            .await;
        if render_tool_events {
            for notice in &outcome.failures {
                crate::tool_render::render_tool_result(notice, true);
            }
        }
        match outcome.decision {
            PreToolUseDecision::Allow => None,
            PreToolUseDecision::Deny(reason) if outcome.denied_by_failure => Some(reason),
            PreToolUseDecision::Deny(reason) => Some(format!("Hook denied tool {tool_name}: {reason}")),
        }
    }
}
