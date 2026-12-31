//! 權限詢問與 `PermissionRequest` hook（SA-346；REQ-309 FR-309-13、14、16）。
//!
//! 有人能回答時，hook 與詢問同時進行，先決定者生效；沒有人能回答時先等 hook，沒有決策才照原本的方式拒絕。
//! hook 的 `allow` 等同使用者對這一次呼叫答「是」，但 [`may_approve`] 為假時必須由使用者回答。
//! `--permission-prompts none` 與 `denyInsteadOfPrompting` 沒有人能回答，不開詢問畫面。

use super::pre_tool_hook::HookGate;
use super::prompt_answer::{decide_interactive, PromptAnswer};
use super::tool_permission::{GateCtx, ToolPermission};
use super::{accepted_program_gate, rule_decision, terminal_prompt, unsandboxed_gate, updated_input, AgenticLoop};
use crate::approval_prompt::dialog::Offers;
use crate::terminal_text::strip_terminal_controls;
use crate::tool::sandbox::unsandboxed;
use crate::tool::skill::SKILL_TOOL_NAME;
use crate::tool::Loss;
use crate::tool_render;
use futures::future::BoxFuture;
use oh_my_moda_config::permission::protected::Hit;
use oh_my_moda_config::permission::{HookVote, ToolClass};
use oh_my_moda_config::permission_gate::apply_gate;
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use oh_my_moda_hooks::{claude_tool_name, PermissionAnswer, PermissionRequestInput, PermissionRequestOutcome};
use oh_my_moda_model::traits::ToolCall;
use oh_my_moda_ui::stdin_gate::cancel::CancelToken;
use serde_json::Value;
use std::io::IsTerminal;
use std::time::Duration;

const EVENT: &str = "PermissionRequest";

/// hook 先決定時，等詢問畫面關閉的上限；別的詢問佔著終端時不等。
const CLOSE_LIMIT: Duration = Duration::from_millis(500);

/// 詢問的結果。
pub(super) struct Asked {
    pub answer: PromptAnswer,
    /// 由 hook 決定。
    pub by_hook: bool,
    /// hook 要求結束回合。
    pub interrupt: bool,
    /// hook 執行完的內容，用於顯示；使用者先回答時為 `None`。
    outcome: Option<PermissionRequestOutcome>,
}

impl Asked {
    fn by_user(answer: PromptAnswer, outcome: Option<PermissionRequestOutcome>) -> Self {
        Self { answer, by_hook: false, interrupt: false, outcome }
    }
}

/// hook 的 `allow` 是否足以核准；為假時仍須由使用者回答。
/// ask 規則與受保護路徑可以由 hook 核准，關鍵路徑刪除與一律詢問的損失不行。
pub(super) fn may_approve(class: &ToolClass, loss: Option<&Loss>) -> bool {
    !matches!(class, ToolClass::AlwaysAsk(_) | ToolClass::Guarded { hit: Hit::CriticalRemoval(_), .. })
        && !loss.is_some_and(|l| l.always_ask)
}

/// 交給權限判定的 `prompts`：有 hook 時，`--permission-prompts none` 命中 ask 規則仍要走到詢問，
/// 由 hook 決定；沒有核准時照 `none` 拒絕。
pub(super) fn prompts_for_hook(prompts: PermissionPrompts, asks_hook: bool) -> PermissionPrompts {
    if asks_hook && prompts == PermissionPrompts::Deny {
        PermissionPrompts::User
    } else {
        prompts
    }
}

impl AgenticLoop {
    /// 這次詢問是否先交給 hook。閘門與詢問共用同一個條件。
    pub(super) fn asks_hook(&self, tool: &str, vote: HookVote) -> bool {
        let settings = &self.settings;
        if self.local_approver.is_some() || settings.permissions_fail_closed {
            return false;
        }
        let prompts = settings.permissions.prompts;
        let (mode, _) = apply_gate(self.plan_mode.get(), prompts, &settings.disable_bypass_gate, &settings.disable_auto_gate);
        if mode == PermissionMode::DontAsk {
            return false;
        }
        // PreToolUse 的 `ask` 在沒有人能回答時直接拒絕，不執行這個 hook。
        (vote != HookVote::Ask || self.someone_answers()) && self.hooks.has_permission_request(tool)
    }

    /// 使用者或 `--permission-prompt-tool` 能不能回答詢問。
    fn someone_answers(&self) -> bool {
        let permissions = &self.settings.permissions;
        !permissions.deny_instead_of_prompting
            && permissions.prompts != PermissionPrompts::Deny
            && decide_interactive(&self.settings, std::io::stdin().is_terminal())
    }

    /// `denyInsteadOfPrompting` 下 hook 沒有核准時的拒絕；其他情況回傳 `None`。
    fn denied_instead_of_prompting(&self, tool: &str, permission: &ToolPermission) -> Option<PromptAnswer> {
        if !self.settings.permissions.deny_instead_of_prompting {
            return None;
        }
        match permission {
            // 理由就是沒有 hook 時的拒絕訊息（`d009_manual_reason`）。
            ToolPermission::NeedsPrompt(reason, _) => Some(PromptAnswer::Deny(reason.clone())),
            ToolPermission::AutoAsk(Loss { text, .. }) | ToolPermission::ClassifierFailed(text) => Some(PromptAnswer::Deny(
                format!("permission denied by settings: {tool}（denyInsteadOfPrompting：{text}）"),
            )),
            _ => None,
        }
    }

    /// 詢問這次呼叫；有符合的 hook 時由 hook 或使用者先決定者生效。
    ///
    /// 整段放在堆上，並在這個函式內建立：子代理在父代理的堆疊上執行，這段狀態若內嵌在
    /// `process_tool_call`，每多一層子代理就多占一份，debug 版一層就會超過 2 MiB。
    pub(super) fn ask_permission<'a>(
        &'a self,
        call: &'a ToolCall,
        arguments: Option<&'a Value>,
        permission: ToolPermission,
        approved: &'a mut Option<Loss>,
        gate: &'a HookGate,
    ) -> BoxFuture<'a, Result<Asked, anyhow::Error>> {
        Box::pin(self.ask_with_hook(call, arguments, permission, approved, gate))
    }

    async fn ask_with_hook(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        permission: ToolPermission,
        approved: &mut Option<Loss>,
        gate: &HookGate,
    ) -> Result<Asked, anyhow::Error> {
        if !self.asks_hook(&call.name, gate.vote) {
            return Ok(Asked::by_user(self.ask_user(call, arguments, &permission, approved).await?, None));
        }
        let mut outcome = match self.race(call, arguments, &permission, approved).await? {
            Ok(outcome) => outcome,
            Err(asked) => return Ok(asked),
        };
        // `auto` 模式一律詢問的內容在 `permission` 裡；hook 核准後要交給工具比對。
        if let (ToolPermission::AutoAsk(asked), Some(PermissionAnswer::Allow { .. })) = (&permission, &outcome.answer) {
            *approved = Some(asked.clone());
        }
        match outcome.answer.take() {
            Some(PermissionAnswer::Allow { updated_input: Some(updated) }) => {
                let (answer, by_hook) = self.approve_rewritten(call, arguments, updated, approved).await?;
                Ok(Asked { answer, by_hook, interrupt: false, outcome: Some(outcome) })
            }
            Some(PermissionAnswer::Deny { message, interrupt }) => {
                Ok(Asked { answer: PromptAnswer::Deny(message), by_hook: true, interrupt, outcome: Some(outcome) })
            }
            _ => Ok(Asked { answer: PromptAnswer::Allow(None), by_hook: true, interrupt: false, outcome: Some(outcome) }),
        }
    }

    /// 同時執行 hook 與詢問。`Ok` 是 hook 先給的有效決策；`Err` 是使用者的回答，或沒有人回答時原本的拒絕。
    async fn race(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        permission: &ToolPermission,
        approved: &mut Option<Loss>,
    ) -> Result<Result<PermissionRequestOutcome, Asked>, anyhow::Error> {
        let loss = match permission {
            ToolPermission::AutoAsk(asked) => Some(asked.clone()),
            _ => approved.clone(),
        };
        let hook = self.run_permission_hook(call, loss.as_ref());
        if !self.someone_answers() {
            let outcome = hook.await;
            if outcome.answer.is_some() {
                return Ok(Ok(outcome));
            }
            let answer = match self.denied_instead_of_prompting(&call.name, permission) {
                Some(denied) => denied,
                None => self.ask_user(call, arguments, permission, approved).await?,
            };
            return Ok(Err(Asked::by_user(answer, Some(outcome))));
        }
        let token = CancelToken::default();
        let ask = terminal_prompt::CANCEL.scope(token.clone(), self.ask_user(call, arguments, permission, approved));
        tokio::pin!(hook, ask);
        let outcome = tokio::select! {
            biased;
            answer = &mut ask => return Ok(Err(Asked::by_user(answer?, None))),
            outcome = &mut hook => outcome,
        };
        if outcome.answer.is_none() {
            return Ok(Err(Asked::by_user(ask.await?, Some(outcome))));
        }
        token.cancel();
        let _ = tokio::time::timeout(CLOSE_LIMIT, &mut ask).await;
        Ok(Ok(outcome))
    }

    /// 執行 hook。不能由 hook 核准的呼叫，它的 `allow` 不算決策。
    async fn run_permission_hook(&self, call: &ToolCall, loss: Option<&Loss>) -> PermissionRequestOutcome {
        let input = self.gate_args(call);
        let session = self.hook_session();
        let request = PermissionRequestInput { tool: &call.name, input: &input };
        let mut outcome = self.hooks.run_permission_request(session.input(), request).await;
        if matches!(outcome.answer, Some(PermissionAnswer::Allow { .. })) && !self.hook_may_approve(call, loss) {
            outcome.answer = None;
            outcome.warnings.push(format!("warning: {EVENT} hook allowed this call, but only the user can approve it"));
        }
        outcome
    }

    /// 送給 hook 與閘門的參數：檔案工具換成正規化的路徑。
    fn gate_args(&self, call: &ToolCall) -> Value {
        self.file_target(&call.name, &call.args).map_or_else(|| call.args.clone(), |t| t.gate_args(&call.args))
    }

    fn hook_may_approve(&self, call: &ToolCall, loss: Option<&Loss>) -> bool {
        let gate = HookGate::default();
        let target = self.file_target(&call.name, &call.args);
        let ctx = GateCtx::new(&call.name, &call.args, target.as_ref(), &gate);
        may_approve(&self.classify_for(self.plan_mode.get(), &call.name, &ctx.tool_args, &ctx.cwd, ctx.home.as_deref(), loss), loss)
    }

    /// hook 以 `updatedInput` 核准：改寫後的參數重新判定。命中 ask 規則，或不能由 hook 核准時由使用者回答，
    /// 不再執行 hook。第二個值表示結果是否由 hook 決定。
    async fn approve_rewritten(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        updated: Value,
        approved: &mut Option<Loss>,
    ) -> Result<(PromptAnswer, bool), anyhow::Error> {
        let Some(tool) = self.tools.get(&call.name) else { return Ok((PromptAnswer::Allow(None), true)) };
        let cwd = crate::exec_cwd::current().unwrap_or_default();
        let mut rewritten = call.clone();
        rewritten.args = match updated_input::apply(EVENT, tool.as_ref(), &call.name, &self.gate_args(call), updated, &cwd) {
            Ok(args) => args,
            Err(message) => return Ok((PromptAnswer::Deny(message), true)),
        };
        unsandboxed::normalize(&rewritten.name, &mut rewritten.args, &self.settings.sandbox);
        crate::tool::edit::normalize(&rewritten.name, &mut rewritten.args);
        let loss = tool.loss(&rewritten.args);
        *approved = loss.clone();
        let gate = HookGate::with_loss(loss.clone());
        let target = self.file_target(&rewritten.name, &rewritten.args);
        let permission = self.registered_target_gate(&rewritten.name, &rewritten.args, target.as_ref(), &gate).await;
        let args = rewritten.args.clone();
        let permission = permission.with_loss(loss.as_ref());
        if let ToolPermission::AutoAsk(asked) = &permission {
            *approved = Some(asked.clone());
        }
        let denied = self.denied_instead_of_prompting(&rewritten.name, &permission);
        // 分類器沒有給出結果時，hook 不能代替它核准。
        let unclassified = matches!(permission, ToolPermission::ClassifierFailed(_));
        let reason = match permission {
            ToolPermission::Allow => return Ok((PromptAnswer::Allow(Some(args)), true)),
            ToolPermission::Deny(message) => return Ok((PromptAnswer::Deny(message), true)),
            ToolPermission::NeedsPrompt(reason, _) => reason,
            ToolPermission::AutoAsk(asked) => asked.text,
            ToolPermission::ClassifierFailed(reason) => reason,
            ToolPermission::HookAsk(ask) => ask.text(),
        };
        if !unclassified && self.hook_may_approve(&rewritten, approved.as_ref()) && !self.asks_by_rule(&rewritten) {
            return Ok((PromptAnswer::Allow(Some(args)), true));
        }
        if let Some(denied) = denied {
            return Ok((denied, false));
        }
        let answer = self.answer_always_ask_with(&rewritten, arguments, &reason, Offers::default()).await?;
        let answer = match answer {
            PromptAnswer::Allow(None) => PromptAnswer::Allow(Some(args)),
            answer => answer,
        };
        Ok((answer, false))
    }

    /// 這次呼叫是否命中 ask 規則；判斷順序與閘門相同。
    fn asks_by_rule(&self, call: &ToolCall) -> bool {
        if call.name == SKILL_TOOL_NAME {
            return self.skill_asks_by_rule(&call.args);
        }
        let applied = self.session_rules.applied_to(&self.settings);
        let settings = applied.as_ref().unwrap_or(&self.settings);
        let gate = HookGate::default();
        let target = self.file_target(&call.name, &call.args);
        let ctx = GateCtx::new(&call.name, &call.args, target.as_ref(), &gate);
        let requested = unsandboxed::requested(&call.name, &call.args);
        let mode = if requested { PermissionMode::Manual } else { self.plan_mode.get() };
        let tool = self.tools.get(&call.name);
        let rule = rule_decision::evaluate(&call.name, &ctx.tool_args, settings, tool, mode, ctx.arg.as_deref(), target.as_ref());
        let rule = accepted_program_gate::apply(&call.name, &ctx.tool_args, &ctx.cwd, rule);
        let rule = if requested { unsandboxed_gate::restrict(rule, settings) } else { rule };
        matches!(rule, RuleDecision::Ask(_))
    }

    /// 由使用者、`--permission-prompt-tool` 或固定的拒絕回答，不經過 hook。
    async fn ask_user(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        permission: &ToolPermission,
        approved: &mut Option<Loss>,
    ) -> Result<PromptAnswer, anyhow::Error> {
        match permission {
            ToolPermission::NeedsPrompt(reason, _) if approved.as_ref().is_some_and(|l| l.always_ask) => {
                self.answer_always_ask(call, arguments, reason).await
            }
            ToolPermission::NeedsPrompt(reason, offers) => self.answer_prompt(call, arguments, reason, offers.clone()).await,
            ToolPermission::AutoAsk(asked) => {
                let answer = self.answer_always_ask(call, arguments, &asked.text).await?;
                *approved = Some(asked.clone());
                Ok(answer)
            }
            ToolPermission::HookAsk(ask) => self.answer_hook_ask(call, arguments, ask).await,
            ToolPermission::Allow => Ok(PromptAnswer::Allow(None)),
            ToolPermission::Deny(message) | ToolPermission::ClassifierFailed(message) => Ok(PromptAnswer::Deny(message.clone())),
        }
    }

    /// 詢問畫面關閉後，顯示由 hook 決定的結果、失敗與訊息。使用者先回答時沒有內容。
    pub(super) fn show_permission_hook(&mut self, asked: &Asked, tool: &str, render: bool) {
        let Some(outcome) = &asked.outcome else { return };
        for warning in &outcome.warnings {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{}", strip_terminal_controls(warning)));
        }
        if render {
            self.erase_parent_spinner();
            outcome.failures.iter().for_each(|notice| tool_render::render_notice(notice));
            if asked.by_hook {
                let decided = if matches!(asked.answer, PromptAnswer::Allow(_)) { "Allowed" } else { "Denied" };
                tool_render::render_hook_note(&format!("{decided} by {EVENT} hook"));
            }
        }
        self.show_system_messages(&outcome.system_messages, &format!("{EVENT}:{}", claude_tool_name(tool)), render);
    }
}

#[cfg(test)]
mod tests;
