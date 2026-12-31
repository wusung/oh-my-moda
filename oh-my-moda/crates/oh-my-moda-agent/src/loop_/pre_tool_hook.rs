//! 權限判定之前執行 PreToolUse hook，得出 hook 決策與生效參數（D-196；REQ-004 FR-004-07～10）。
//!
//! 一次工具呼叫只呼叫一次 [`AgenticLoop::prepare_call`]；之後的判定、詢問與執行都用 [`Prepared`]。
use super::prompt_answer::PromptAnswer;
use super::{updated_input, AgenticLoop, ToolPermission, post_tool_hook};
use crate::tool::{worktree_access, Loss};
use crate::tool::sandbox::unsandboxed;
use oh_my_moda_config::permission::HookVote;
use oh_my_moda_config::settings::{PermissionPrompts, Settings};
use oh_my_moda_hooks::{claude_tool_name, HookPaths, PreToolUseDecision};
use oh_my_moda_model::traits::ToolCall;
use serde_json::Value;
use std::io::IsTerminal;

/// 影響權限判定的 hook 決策，以及 hook 執行後檢查的損失。
#[derive(Debug, Clone, Default)]
pub(super) struct HookGate {
    pub vote: HookVote,
    ask: HookAsk,
    /// 以生效參數執行會造成的損失（D-249）；判定、詢問與執行都用這一份。
    pub loss: Option<Loss>,
}

/// hook 要求的詢問。
#[derive(Debug, Clone, Default)]
pub(super) struct HookAsk {
    /// 外部文字；顯示時由 `approval_prompt` 清理（REQ-307）。
    reason: String,
    /// `[settings]` 或 `[plugin:<名稱>]`。
    source: String,
}

impl HookAsk {
    /// 顯示的原因：來源與 hook 的理由。
    pub(super) fn text(&self) -> String {
        format!("{} {}", self.source, self.reason)
    }
}

/// hook 執行後的工具呼叫。
pub(super) struct Prepared {
    /// `args` 是生效參數；其餘與模型的呼叫相同。
    pub call: ToolCall,
    pub hook: HookGate,
    /// hook 擋下、參數不是有效 JSON，或 `updatedInput` 無效；內容是給模型的完整訊息。
    pub denied: Option<String>,
    /// 不阻擋的 hook 失敗（D-075）。
    notices: Vec<String>,
    /// `PreToolUse` 的 `{"continue": false}`：結束回合的理由與來源。
    /// `ask` 需使用者先回答，核准後才登記，否則拒絕時不結束（SA-346 批次 1c）。
    pub hook_end: Option<post_tool_hook::HookStop>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序（SA-346 批次 1c）。
    pub system_messages: Vec<String>,
}

impl Prepared {
    /// 互動模式顯示 hook 失敗；`-p` 不提示，一律不送給模型。
    fn show_notices(&self, render_tool_events: bool) {
        for notice in self.notices.iter().filter(|_| render_tool_events) {
            crate::tool_render::render_notice(notice);
        }
    }
}

/// 只有有人在終端機前的互動模式可以忽略 `defer`（D-406）。`headless`：`-p` 或遠端控制。
fn can_ignore_defer(headless: bool, tty: bool) -> bool {
    !headless && tty
}

impl HookGate {
    /// 沒有 PreToolUse 決策的閘門：參數改寫後重新判定時使用。
    pub(super) fn with_loss(loss: Option<Loss>) -> Self {
        Self { loss, ..Self::default() }
    }

    /// hook 的 `allow`、`ask` 不能略過 worktree 隔離（FR-004-07 第 4 步）。
    /// Write、Edit 一律在詢問之前拒絕（FR-189-23）；Bash 沒有 hook 決策時由執行前的檢查處理。
    pub(super) fn worktree_denial(&self, tool_name: &str, args: &Value, settings: &Settings) -> Option<String> {
        if self.vote == HookVote::None && tool_name == "bash" {
            return None;
        }
        worktree_access::deny_message(tool_name, args, settings)
    }

    /// 這個訊息是否為此 hook 的拒絕理由（`ask.reason`）。用於區分 `Hook` 與 `Gate` 來源。
    pub(super) fn is_hook_reason(&self, msg: &str) -> bool {
        !self.ask.reason.is_empty() && msg == self.ask.reason
    }

    #[cfg(test)]
    pub(super) fn asking(reason: &str) -> Self {
        Self { vote: HookVote::Ask, ask: HookAsk { reason: reason.into(), source: "[settings]".into() }, loss: None }
    }

    /// `ask` 的處理（FR-004-08）：沒有使用者或核准工具能回答時，以 hook 的理由拒絕。
    /// `answerable` 是 `prompt_answer::decide_interactive()` 的結果。
    pub(super) fn ask_permission(&self, settings: &Settings, prompts: PermissionPrompts, answerable: bool) -> ToolPermission {
        if prompts == PermissionPrompts::User && answerable && !settings.permissions.deny_instead_of_prompting {
            ToolPermission::HookAsk(self.ask.clone())
        } else {
            ToolPermission::Deny(self.ask.reason.clone())
        }
    }
}

impl ToolPermission {
    /// 詢問的原因附上這次呼叫會造成的損失。
    pub(super) fn with_loss(self, loss: Option<&Loss>) -> Self {
        let Some(loss) = loss else { return self };
        let add = |reason: String| format!("{reason}. {}", loss.text);
        match self {
            Self::NeedsPrompt(reason, offers) => Self::NeedsPrompt(add(reason), offers),
            Self::ClassifierFailed(reason) => Self::ClassifierFailed(add(reason)),
            Self::HookAsk(ask) => Self::HookAsk(HookAsk { reason: add(ask.reason), ..ask }),
            // AutoAsk 的說明已含損失內容（Tool::auto_ask），不再附加。
            decided @ (Self::Allow | Self::Deny(_) | Self::AutoAsk(_)) => decided,
        }
    }
}

impl AgenticLoop {
    /// 執行符合的 hook。不在工具清單的工具不執行 hook（FR-004-07 第 1 步），由執行端回報找不到工具。
    pub(super) async fn prepare_call(&self, call: &ToolCall) -> Prepared {
        let mut prepared = Prepared { call: call.clone(), hook: HookGate::default(), denied: None, notices: Vec::new(), hook_end: None, system_messages: Vec::new() };
        let Some(tool) = self.tools.get(&call.name) else { return prepared };
        // 參數不是有效 JSON：不執行 hook、不詢問、不執行工具（FR-323-20）。`StructuredOutput` 由工具自己計入不符次數。
        if call.name != crate::tool::structured_output::STRUCTURED_OUTPUT_TOOL_NAME {
            prepared.denied = crate::tool::invalid_args::error(&call.name, &call.args);
            if prepared.denied.is_some() {
                return prepared;
            }
        }
        let cwd = crate::exec_cwd::current().unwrap_or_default();
        let sent = self.file_target(&call.name, &call.args).map_or_else(|| call.args.clone(), |t| t.gate_args(&call.args));
        let transcript = self.history_recorder.as_ref().and_then(|r| r.transcript_path());
        let session = self.hook_session();
        let paths = HookPaths {
            scratchpad_dir: self.scratchpad_dir.as_deref(),
            transcript_path: transcript.as_deref(),
            agent: session.agent.as_ref().map(|(id, kind)| (id.as_str(), kind.as_str())),
        };
        let outcome = self
            .hooks
            .run_pre_tool_use(
                &call.name,
                &sent,
                &self.session_id,
                &cwd.to_string_lossy(),
                paths,
            )
            .await;
        for warning in &outcome.warnings {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{warning}"));
        }
        self.hold_hook_contexts(call, outcome.contexts);
        prepared.notices = outcome.failures;
        match outcome.decision {
            PreToolUseDecision::Deny(reason) if outcome.denied_by_failure => prepared.denied = Some(reason),
            PreToolUseDecision::Deny(reason) => {
                prepared.denied = Some(format!("Hook denied tool {}: {reason}", call.name));
            }
            PreToolUseDecision::Allow => prepared.hook.vote = HookVote::Allow,
            PreToolUseDecision::Ask(reason) => {
                prepared.hook.vote = HookVote::Ask;
                prepared.hook.ask = HookAsk { reason, source: outcome.source.to_string() };
            }
            PreToolUseDecision::Unset => {}
            // `defer` 尚未支援（D-406）。沒有人在場時（`-p`、遠端控制、stdin 不是終端機）一律拒絕，
            // 不讓 allow 規則或 bypass 執行要求暫停的工具。
            // 同一回合多個呼叫時 FR-169-03 與 CC 是忽略；SA-169 完整實作前先拒絕。訊息不含理由與參數。
            PreToolUseDecision::Defer if !can_ignore_defer(self.unattended(), std::io::stdin().is_terminal()) => {
                prepared.denied = Some(format!("Hook deferred tool {}: deferred tool calls are not supported yet", call.name));
            }
            // 互動模式忽略並告知使用者（FR-169-02），照一般權限流程。
            PreToolUseDecision::Defer => prepared.notices.push(format!(
                "\"defer\" is not supported in interactive mode: PreToolUse:{} hook {}; the tool follows the normal permission flow",
                claude_tool_name(&call.name),
                outcome.source
            )),
        }
        // SA-346 批次 1c：`{"continue": false}` 要求結束回合，理由預設「Execution stopped by PreToolUse hook」。
        // `ask` 需使用者先回答，登記遞延到核准後（見 tool_call.rs）；其餘決策在此先登記。
        if let Some(reason) = outcome.stop {
            let source = format!("PreToolUse:{}", claude_tool_name(&call.name));
            prepared.hook_end = Some(post_tool_hook::HookStop::new(source, reason));
        }
        if let Some(updated) = outcome.updated_input {
            match updated_input::apply("PreToolUse", tool.as_ref(), &call.name, &sent, updated, &cwd) {
                Ok(args) => prepared.call.args = args,
                Err(message) => prepared.denied = Some(message),
            }
        }
        // SA-354：先去掉沒有作用的 `dangerouslyDisableSandbox`；之後的權限、詢問、分類器與執行只看 `unsandboxed::requested`。
        unsandboxed::normalize(&prepared.call.name, &mut prepared.call.args, &self.settings.sandbox);
        // 模型把 `replace_all` 寫成字串時換成布林值，之後的檢查與 PostToolUse hook 才會一致。
        crate::tool::edit::normalize(&prepared.call.name, &mut prepared.call.args);
        prepared.system_messages = outcome.system_messages;
        prepared.hook.loss = tool.loss(&prepared.call.args);
        prepared
    }

    fn unattended(&self) -> bool {
        self.settings.permissions.headless || self.settings.permissions.remote
    }

    /// 顯示 hook 的失敗提示與 `systemMessage`。每次工具呼叫只顯示一次：
    /// 在 `process_tool_call`，或在 streaming 提早拒絕的分支。
    pub(super) fn show_hook_output(&mut self, prepared: &Prepared, render: bool) {
        prepared.show_notices(render);
        let source = format!("PreToolUse:{}", claude_tool_name(&prepared.call.name));
        self.show_system_messages(&prepared.system_messages, &source, render);
    }

    /// 依 hook 的結果與生效參數判定權限。
    pub(super) async fn prepared_gate(&self, prepared: &Prepared) -> ToolPermission {
        if let Some(message) = &prepared.denied {
            return ToolPermission::Deny(message.clone());
        }
        let ToolCall { name, args, .. } = &prepared.call;
        self.registered_target_gate(name, args, self.file_target(name, args).as_ref(), &prepared.hook).await.with_loss(prepared.hook.loss.as_ref())
    }

    /// 回答 hook 的 `ask`：`--permission-prompt-tool` 或終端詢問，沒有「不再詢問」。
    pub(super) async fn answer_hook_ask(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        ask: &HookAsk,
    ) -> Result<PromptAnswer, anyhow::Error> {
        let perms = &self.settings.permissions;
        if perms.headless {
            return Ok(match perms.prompt_tool.as_deref() {
                Some(prompt_tool) => self.ask_prompt_tool(prompt_tool, &call.name, &call.args, &call.id).await,
                None => PromptAnswer::Deny(ask.reason.clone()),
            });
        }
        let label = format!("Hook PreToolUse:{} requires confirmation for this command: ", claude_tool_name(&call.name));
        let (approved, said) = self.ask_in_terminal(&label, call, arguments, &ask.text()).await?;
        if approved {
            return Ok(PromptAnswer::Allow(None));
        }
        let message = format!("Permission denied (deny) for tool {}: {}", call.name, ask.reason);
        Ok(PromptAnswer::Deny(super::prompt_answer::with_said(message, said)))
    }
}

#[cfg(test)]
mod tests;
