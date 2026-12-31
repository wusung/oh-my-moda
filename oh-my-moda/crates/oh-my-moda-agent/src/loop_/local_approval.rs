//! 把閘門沒有拒絕的呼叫交給 [`LocalApprover`]（REQ-047 FR-047-06～08、FR-047-11）。

use super::prompt_answer::PromptAnswer;
use super::tool_permission::ToolPermission;
use super::AgenticLoop;
use crate::approval_prompt::dialog::{Dialog, Offers};
use crate::approval_prompt::{FileChange, Request, Screen};
use crate::local_approval::{LocalApprover, Verdict};
use oh_my_moda_config::permission_prompts::NONE_DENIED_MESSAGE;
use oh_my_moda_config::settings::PermissionPrompts;
use oh_my_moda_model::traits::ToolCall;
use serde_json::Value;

/// 內容以外的列數：請求的標題、遠端的訊息與回答方式，由核准者印出。
const ROWS_AROUND: usize = 6;

impl AgenticLoop {
    /// 設定了核准者時的回答；沒有核准者時為 `None`，照一般流程處理。
    /// `permission` 是閘門的結果；`Deny` 由呼叫端先處理，不會來到這裡。
    pub(super) async fn ask_local_approver(&self, call: &ToolCall, arguments: Option<&Value>, permission: &ToolPermission) -> Option<PromptAnswer> {
        let approver = self.local_approver.as_deref()?;
        // 不在清單的工具沒有東西可執行，由呼叫端回報找不到工具。
        if !self.tools.contains_key(&call.name) {
            return None;
        }
        Some(self.ask_with(approver, call, arguments, permission).await)
    }

    async fn ask_with(&self, approver: &dyn LocalApprover, call: &ToolCall, arguments: Option<&Value>, permission: &ToolPermission) -> PromptAnswer {
        if self.settings.permissions.prompts == PermissionPrompts::Deny {
            return PromptAnswer::Deny(NONE_DENIED_MESSAGE.to_string());
        }
        let args = self.shown_args(call, arguments);
        let change = FileChange::read(&call.name, &args);
        let reason = permission.reason();
        let request = Request { tool: &call.name, args: &args, about: "", reason: &reason, change: change.as_ref() };
        let screen = Screen::current();
        let screen = Screen { height: screen.height.saturating_sub(ROWS_AROUND), ..screen };
        let shown = Dialog::new(&request, &Offers::default()).content("", &request, screen);
        let tool = oh_my_moda_hooks::claude_tool_name(&call.name);
        match approver.ask(&tool, &shown).await {
            Verdict::Approved => PromptAnswer::Allow(None),
            Verdict::Refused(why) => PromptAnswer::Deny(format!(
                "Permission denied for tool {tool}: {why} The action was NOT performed; do not claim it succeeded, and do not retry it."
            )),
        }
    }
}

impl ToolPermission {
    /// 顯示給核准者的原因。
    fn reason(&self) -> String {
        match self {
            Self::NeedsPrompt(reason, _) | Self::ClassifierFailed(reason) | Self::Deny(reason) => reason.clone(),
            Self::AutoAsk(loss) => loss.text.clone(),
            Self::HookAsk(ask) => ask.text(),
            Self::Allow => "Every tool call from a remote session needs approval".to_string(),
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
