//! 權限詢問與 `PermissionRequest` hook 的整合（SA-346 第 2 個 commit；REQ-309）。
//!
//! 把 PreToolUse 權限判定後的詢問分支（`NeedsPrompt`/`AutoAsk`/`HookAsk`）與
//! `PermissionRequest` hook 串接：
//! - 有人能回答時：hook 與使用者詢問並行執行，先決定者生效；
//! - 沒有人能回答時：先等 hook，無決策再詢問使用者，得到原本的拒絕。
//! `asks_hook` 與 `ask_permission` 共用同一組觸發條件，見本單的 lead 裁決第 1～2 點。

use super::{AgenticLoop};
use super::pre_tool_hook::HookGate;
use super::prompt_answer;
use super::prompt_answer::PromptAnswer;
use super::terminal_prompt;
use super::tool_permission::ToolPermission;
use crate::tool::bash::tasks::{current_starter, Starter};
use crate::tool::Loss;
use crate::exec_cwd;
use oh_my_moda_config::permission::{HookVote, ToolClass};
use oh_my_moda_config::permission::protected::Hit;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_hooks::{Hooks, PermissionAnswer, PermissionRequestInput, PermissionRequestOutcome, PostToolSession};
use oh_my_moda_model::traits::ToolCall;
use oh_my_moda_ui::stdin_gate::cancel;
use serde_json::Value;
use std::io::IsTerminal;
use std::time::Duration;

/// 詢問的結果；`by_hook` 為真時由 hook 決定。
pub(super) struct Asked {
    pub answer: PromptAnswer,
    pub by_hook: bool,
    pub interrupt: bool,
}

/// 純函式：hook 的 `allow` 是否足以核准，無需再詢問使用者（SA-346 lead 裁決 2）。
/// `AlwaysAsk` 與 `Guarded { hit: CriticalRemoval }` 永不能由 hook 核准；
/// `loss.always_ask` 亦同。其他（ask 規則、Guarded { ProtectedWrite }）可核准。
pub(super) fn may_approve(class: &ToolClass, loss: Option<&Loss>) -> bool {
    match class {
        ToolClass::AlwaysAsk(_) => return false,
        ToolClass::Guarded { hit: Hit::CriticalRemoval(_), .. } => return false,
        _ => {}
    }
    if let Some(loss) = loss {
        if loss.always_ask {
            return false;
        }
    }
    true
}

impl AgenticLoop {
    /// 這次詢問是否先交給 hook。閘門與回答共用同一個條件。
    /// 便宜的條件放前面；符合條件後才檢查較貴的 `has_permission_request`。
    pub(super) fn asks_hook(&self, tool: &str, settings: &Settings, mode: PermissionMode, prompts: PermissionPrompts, vote: HookVote) -> bool {
        // 有本機核准者時，由核准者決定，不交給 hook（裁決 1）。
        if self.local_approver.is_some() {
            return false;
        }
        // auto 模式與 dontAsk 模式不交給 hook（裁決 1）。
        if matches!(mode, PermissionMode::Auto | PermissionMode::DontAsk) {
            return false;
        }
        // `--permission-prompts none` / `deny_instead_of_prompting` / 設定檔解析失敗，不詢問（裁決 1）。
        if prompts == PermissionPrompts::Deny || settings.permissions.deny_instead_of_prompting || settings.permissions_fail_closed {
            return false;
        }
        // PreToolUse 的 `ask`：互動模式會觸發，`-p` 中不觸發（裁決 1）。
        if vote == HookVote::Ask {
            let interactive = std::io::stdin().is_terminal();
            if !prompt_answer::decide_interactive(settings, interactive) {
                return false;
            }
        }
        // 必須有符合的 PermissionRequest hook。
        self.hooks.has_permission_request(tool)
    }

    /// 詢問使用者；有 hook 時同時執行，先決定者生效。
    pub(super) async fn ask_permission(
        &mut self,
        call: &ToolCall,
        arguments: Option<&Value>,
        permission: ToolPermission,
        approved: &mut Option<Loss>,
        hook: &HookGate,
    ) -> Result<Asked, anyhow::Error> {
        let tool_name = &call.name;
        let settings = &self.settings;
        let mode = self.plan_mode.get();
        let prompts = settings.permissions.prompts;
        let vote = hook.vote;
        let interactive = std::io::stdin().is_terminal();
        let answerable = prompt_answer::decide_interactive(settings, interactive);

        // 構造 hook 的 session 與 input（與 post_tool_hook::run_post_tool_hooks 相同）。
        let cwd = exec_cwd::current().unwrap_or_default();
        let sent = self.file_target(tool_name, &call.args).map_or_else(|| call.args.clone(), |t| t.gate_args(&call.args));
        let call_input = PermissionRequestInput { tool: tool_name, input: &sent };
        let transcript = self.history_recorder.as_ref().and_then(|r| r.transcript_path());
        let pmode = serde_json::to_value(mode).ok();
        let agent_id = match current_starter() {
            Starter::Subagent(id) if self.is_subagent => Some(id.to_string()),
            _ => None,
        };
        let session = PostToolSession {
            session_id: &self.session_id,
            cwd: &cwd.to_string_lossy(),
            scratchpad_dir: self.scratchpad_dir.as_deref(),
            transcript_path: transcript.as_deref(),
            permission_mode: pmode.as_ref().and_then(Value::as_str).unwrap_or("default"),
            agent: agent_id.as_deref().map(|id| (id, self.agent_type.as_deref().unwrap_or("default"))),
        };

        let run_hook = self.asks_hook(tool_name, settings, mode, prompts, vote);
        if !run_hook {
            // 沒有 hook：走原來的詢問分支。
            let answer = self.ask_user(call, arguments, &permission, approved, hook).await?;
            return Ok(Asked { answer, by_hook: false, interrupt: false });
        }

        // 有 hook：並行執行 hook 與（若有人能回答）使用者詢問。
        let hook_fut = self.hooks.run_permission_request(session, call_input);
        tokio::pin!(hook_fut);

        if answerable {
            let token = cancel::CancelToken::default();
            let ask = terminal_prompt::CANCEL.scope(Some(token.clone()), self.ask_user(call, arguments, &permission, approved, hook));
            tokio::pin!(ask);
            tokio::select! {
                biased;
                answer = &mut ask => {
                    // 使用者先答；hook 的 future 被丟棄（process_tree 終止子行程）。
                    drop(hook_fut);
                    return Ok(Asked { answer: answer?, by_hook: false, interrupt: false });
                }
                outcome = &mut hook_fut => {
                    let outcome = outcome;
                    let failures = outcome.failures.clone();
                    let warnings = outcome.warnings.clone();
                    let system_messages = outcome.system_messages.clone();
                    match outcome.answer {
                        Some(PermissionAnswer::Allow { updated_input }) => {
                            token.cancel();
                            let _ = tokio::time::timeout(Duration::from_millis(500), &mut ask).await;
                            self.show_hook_outcome("Allowed by PermissionRequest hook", &failures, &warnings, &system_messages);
                            return Ok(Asked { answer: PromptAnswer::Allow(updated_input), by_hook: true, interrupt: false });
                        }
                        Some(PermissionAnswer::Deny { message, interrupt }) => {
                            token.cancel();
                            let _ = tokio::time::timeout(Duration::from_millis(500), &mut ask).await;
                            self.show_hook_outcome("Denied by PermissionRequest hook", &failures, &warnings, &system_messages);
                            return Ok(Asked { answer: PromptAnswer::Deny(message), by_hook: true, interrupt });
                        }
                        None => {
                            // hook 無決策，等使用者回答。
                            drop(hook_fut);
                            return Ok(Asked { answer: ask.await?, by_hook: false, interrupt: false });
                        }
                    }
                }
            }
        } else {
            // 沒有人能回答：先等 hook，無決策再呼叫 ask_user 得到原本的拒絕訊息。
            let outcome = hook_fut.await;
            let failures = outcome.failures.clone();
            let warnings = outcome.warnings.clone();
            let system_messages = outcome.system_messages.clone();
            match outcome.answer {
                Some(PermissionAnswer::Allow { updated_input }) => {
                    self.show_hook_outcome("Allowed by PermissionRequest hook", &failures, &warnings, &system_messages);
                    return Ok(Asked { answer: PromptAnswer::Allow(updated_input), by_hook: true, interrupt: false });
                }
                Some(PermissionAnswer::Deny { message, interrupt }) => {
                    self.show_hook_outcome("Denied by PermissionRequest hook", &failures, &warnings, &system_messages);
                    return Ok(Asked { answer: PromptAnswer::Deny(message), by_hook: true, interrupt });
                }
                None => {
                    let answer = self.ask_user(call, arguments, &permission, approved, hook).await?;
                    return Ok(Asked { answer, by_hook: false, interrupt: false });
                }
            }
        }
    }

    /// 搬自 `tool_call.rs` 的四個詢問分支（`NeedsPrompt`/`AutoAsk`/`NeedsPrompt`/`HookAsk`）。
    pub(super) async fn ask_user(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        permission: &ToolPermission,
        approved: &mut Option<Loss>,
        hook: &HookGate,
    ) -> Result<PromptAnswer, anyhow::Error> {
        match permission {
            ToolPermission::NeedsPrompt(reason, _) if approved.as_ref().is_some_and(|l| l.always_ask) => {
                self.answer_always_ask(call, arguments, reason).await
            }
            ToolPermission::AutoAsk(asked) => {
                let answer = self.answer_always_ask(call, arguments, &asked.text).await?;
                *approved = Some(asked.clone());
                Ok(answer)
            }
            ToolPermission::NeedsPrompt(reason, offers) => {
                self.answer_prompt(call, arguments, reason, offers.clone()).await
            }
            ToolPermission::HookAsk(ask) => {
                self.answer_hook_ask(call, arguments, ask).await
            }
            other => Ok(PromptAnswer::Deny(format!("unexpected permission {other:?}"))),
        }
    }

    /// SA-346：hook 做出 Allow/Deny 決策後的顯示（render_tool_events 時）。使用者先回答時不印。
    /// 採 `&self` 與已 clone 的欄位，避免與 hook_fut 對 self 的借用衝突，也避免 outcome 部分移動。
    fn show_hook_outcome(&self, note: &str, failures: &[String], warnings: &[String], system_messages: &[String]) {
        if !self.render_tool_events {
            return;
        }
        crate::tool_render::render_hook_note(note);
        for failure in failures {
            crate::tool_render::render_notice(failure);
        }
        for warning in warnings {
            eprintln!("{}", crate::terminal_text::strip_terminal_controls(warning));
        }
        for message in system_messages {
            let content = format!("PermissionRequest hook says: {}", crate::terminal_text::strip_terminal_controls(message));
            crate::tool_render::render_hook_note(&content);
        }
    }
}

#[cfg(test)]
mod tests;
