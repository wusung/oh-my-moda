//! 單一工具呼叫的執行流程：hook、權限、執行與結果。

use std::sync::Arc;

use super::loop_guard::LoopGuard;
use super::tool_permission::ToolPermission;
use super::{auto_gate, merge_args, post_tool_hook, pre_tool_hook, prompt_answer, tool_error, tool_progress, AgenticLoop};
use super::max_turns::HookInterrupt;
use super::permission_request::{Asked, may_approve};
use super::prompt_answer::PromptAnswer;
use super::updated_input;
use crate::tool::{Loss, Tool};
use crate::run_budget;
use crate::tool::file_access::FileTarget;
use crate::tool::structured_output::AttemptsExhausted;
use crate::denials::Source;
use oh_my_moda_config::permission::HookVote;
use oh_my_moda_config::settings::PermissionPrompts;
use oh_my_moda_model::traits::ToolCall;
use serde_json::{json, Value};

impl AgenticLoop {
    /// Process a single tool call, handling permissions, hooks, and execution.
    /// Updates guard and tool_results as side effects.
    /// `prepared` 是呼叫端已執行 hook 的結果；`None` 時在這裡執行。同一次呼叫不得執行兩次 hook（D-196）。
    /// Returns (result, is_error)：權限／hook 拒絕、找不到工具、執行失敗一律 is_error=true（D-035）；
    /// Bash 非 0 結束碼由 tool_error 判定（D-038）。呼叫端直接採用，不再以字串猜測。
    /// Returns Err if the tool call should abort the loop due to no-progress detection.
    pub(super) async fn process_tool_call(
        &mut self,
        tool_call: &ToolCall,
        prepared: Option<pre_tool_hook::Prepared>,
        arguments: Option<&Value>,
        guard: &mut LoopGuard,
        tool_results: &mut Vec<String>,
        render_tool_events: bool,
    ) -> Result<(String, bool), anyhow::Error> {
        // D-005: no-progress detection — abort before executing a
        // tool call identical (name + args) to the previous N-1 calls.
        if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
            return Err(guard.no_progress_abort(&tool_call.name, count));
        }
        let mut prepared = match prepared { Some(p) => p, None => self.prepare_call(tool_call).await };
        let call = &prepared.call;
        // SA-346 批次 1c：非 `ask` 的 continue: false 先登記結束回合（ask 遞延到核准後）。
        if prepared.hook.vote != HookVote::Ask { self.hold_hook_stop(prepared.hook_end.take(), &call.id); }
        // FR-200-01: one header line per tool call, before any
        // permission prompt or execution. 顯示生效參數。
        if render_tool_events { self.erase_parent_spinner(); crate::tool_render::render_tool_call(&call.name, &call.args); }
        self.show_hook_output(&prepared, render_tool_events);
        if let Some(msg) = &prepared.denied {
            return Ok(self.refuse(tool_call, Source::Hook, &format!("denied: {msg}"), msg.clone(), guard, tool_results, render_tool_events));
        }
        let show_denial = render_tool_events && self.settings.permissions.prompts != PermissionPrompts::Auto;
        // hook 可能改變檔案系統，所以在 hook 之後才解析。
        let target = self.file_target(&call.name, &call.args);
        let mut approved = prepared.hook.loss.clone();
        // SA-153：settings deny 優先序已併入 gate_target（deny > ask > allow）。
        let permission = self.registered_target_gate(&call.name, &call.args, target.as_ref(), &prepared.hook).await.with_loss(approved.as_ref());
        // REQ-047：有本機核准者時，閘門的放行與詢問都改由它決定；拒絕不變。
        let local = if matches!(permission, ToolPermission::Deny(_)) { None } else { self.ask_local_approver(call, arguments, &permission).await };
        let source = self.denial_source(&permission, &prepared.hook, local.is_some()); // `permission` 會被 match 移走
        let answer = match permission {
            ToolPermission::Deny(msg) => {
                return Ok(self.refuse(tool_call, source, &format!("denied: {msg}"), msg, guard, tool_results, show_denial));
            }
            _ if local.is_some() => local.unwrap_or_else(|| prompt_answer::PromptAnswer::Deny(String::new())),
            ToolPermission::Allow => prompt_answer::PromptAnswer::Allow(None),
            // 需要詢問的分支（NeedsPrompt/AutoAsk/HookAsk）：與 PermissionRequest hook 並行執行，
            // 先決定者生效（SA-346）。
            permission @ (ToolPermission::NeedsPrompt(..) | ToolPermission::AutoAsk(..) | ToolPermission::HookAsk(..)) => {
                let asked = self.ask_permission(call, arguments, permission, &mut approved, &prepared.hook).await?;
                match asked.answer {
                    PromptAnswer::Deny(msg) => {
                        // hook 來源的拒絕記為 Source::Hook（SA-346 第 6 點）。
                        let src = if asked.by_hook { Source::Hook } else { source };
                        let outcome = format!("denied: {msg}");
                        // 先照一般拒絕呼叫 refuse（記錄拒絕、顯示、寫入 tool_result）。
                        let _ = self.refuse(tool_call, src, &outcome, msg.clone(), guard, tool_results, show_denial);
                        if asked.interrupt {
                            // PermissionRequest hook 結束回合：不可再送請求（SA-346 第 6 點）。
                            return Err(HookInterrupt(format!("PermissionRequest hook ended the turn: {msg}")).into());
                        }
                        return Ok((msg, true));
                    }
                    PromptAnswer::Allow(updated_input) => {
                        // hook allow + updatedInput：套用決策，更新輸入並重新判定（SA-346 lead 裁決 6）。
                        let tool = self.tools.get(&call.name);
                        let cwd = crate::exec_cwd::current().unwrap_or_default();
                        let sent = self.file_target(&call.name, &call.args).map_or_else(|| call.args.clone(), |t| t.gate_args(&call.args));
                        let applied = match updated_input {
                            Some(updated) => {
                                let applied = updated_input::apply(tool.map(|t| t.as_ref()).ok_or_else(|| anyhow::anyhow!("tool not found: {}", call.name))?, &call.name, &sent, updated, &cwd)
                                    .map_err(|msg| anyhow::anyhow!("{msg}"))?;
                                Some(applied)
                            }
                            None => None,
                        };

                        // updatedInput 後重新判定：以新參數、沒有 PreToolUse 決策的 HookGate 重新跑閘門。
                        if let Some(applied_args) = &applied {
                            // 以新參數重新計算 loss，在 Allow 分支寫回 approved。
                            let new_loss = tool.as_ref().and_then(|t| t.loss(applied_args));

                            let empty_hook = pre_tool_hook::HookGate::default();
                            let target = self.file_target(&call.name, applied_args);
                            let re_permission = self.gate_target(&call.name, applied_args, target.as_ref(), &empty_hook).await;

                            match re_permission {
                                ToolPermission::Deny(msg) => {
                                    return Ok(self.refuse(tool_call, Source::Gate, &format!("denied: {msg}"), msg, guard, tool_results, show_denial));
                                }
                                ToolPermission::NeedsPrompt(reason, offers) => {
                                    // 命中 ask 規則：由使用者回答，不再執行 hook（-p 模式自動拒絕）。
                                    let answer = self.answer_prompt(call, arguments, &reason, offers).await?;
                                    match answer {
                                        PromptAnswer::Deny(msg) => {
                                            let _ = self.refuse(tool_call, source, &format!("denied: {msg}"), msg.clone(), guard, tool_results, show_denial);
                                            return Ok((msg, true));
                                        }
                                        PromptAnswer::Allow(applied2) => {
                                            self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                                            PromptAnswer::Allow(applied2)
                                        }
                                    }
                                }
                                ToolPermission::AutoAsk(asked) => {
                                    let answer = self.answer_always_ask(call, arguments, &asked.text).await?;
                                    approved = Some(asked.clone());
                                    match answer {
                                        PromptAnswer::Deny(msg) => {
                                            let _ = self.refuse(tool_call, source, &format!("denied: {msg}"), msg.clone(), guard, tool_results, show_denial);
                                            return Ok((msg, true));
                                        }
                                        PromptAnswer::Allow(applied2) => {
                                            self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                                            PromptAnswer::Allow(applied2)
                                        }
                                    }
                                }
                                ToolPermission::HookAsk(ask) => {
                                    let answer = self.answer_hook_ask(call, arguments, &ask).await?;
                                    match answer {
                                        PromptAnswer::Deny(msg) => {
                                            let _ = self.refuse(tool_call, source, &format!("denied: {msg}"), msg.clone(), guard, tool_results, show_denial);
                                            return Ok((msg, true));
                                        }
                                        PromptAnswer::Allow(applied2) => {
                                            self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                                            PromptAnswer::Allow(applied2)
                                        }
                                    }
                                }
                                ToolPermission::ClassifierFailed(msg) => {
                                    match self.classifier_failed_denied(call, arguments, &msg, guard, tool_results, render_tool_events).await? {
                                        Some(m) => return Ok((m, true)),
                                        None => prompt_answer::PromptAnswer::Allow(None),
                                    }
                                }
                                ToolPermission::Allow => {
                                    let class = self.classify_for(self.plan_mode.get(), &call.name, applied_args, &cwd, None, new_loss.as_ref());
                                    approved = new_loss;
                                    if !may_approve(&class, approved.as_ref()) {
                                        // may_approve 為假：由使用者回答，不再執行 hook（-p 模式自動拒絕）。
                                        let reason = format!("hook allow requires user confirmation for {}", call.name);
                                        let answer = self.answer_prompt(call, arguments, &reason, crate::approval_prompt::dialog::Offers::default()).await?;
                                        match answer {
                                            PromptAnswer::Deny(msg) => {
                                                let _ = self.refuse(tool_call, source, &format!("denied: {msg}"), msg.clone(), guard, tool_results, show_denial);
                                                return Ok((msg, true));
                                            }
                                            PromptAnswer::Allow(applied2) => {
                                                self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                                                PromptAnswer::Allow(applied2)
                                            }
                                        }
                                    } else {
                                        self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                                        PromptAnswer::Allow(applied)
                                    }
                                }
                                _ => {
                                    self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                                    PromptAnswer::Allow(applied)
                                }
                            }
                        } else {
                            self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                            PromptAnswer::Allow(applied)
                        }
                    }
                }
            }
            ToolPermission::ClassifierFailed(msg) => match self.classifier_failed_denied(call, arguments, &msg, guard, tool_results, render_tool_events).await? {
                Some(msg) => {
                    self.report_denial(source, tool_call, &msg); // 用模型原本的參數，不是 hook 改寫後的
                    return Ok((msg, true));
                }
                None => prompt_answer::PromptAnswer::Allow(None),
            },
        };
        // REQ-043：`updated` 是 prompt tool 的 updatedInput；不重跑 hook。
        let updated = match answer {
            prompt_answer::PromptAnswer::Allow(updated) => {
                // `ask` ＋ `{"continue": false}`：使用者核准後執行並結束回合（SA-346 批次 1c）。
                self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                updated
            }
            prompt_answer::PromptAnswer::Deny(msg) => {
                return Ok(self.refuse(tool_call, source, &msg.clone(), msg, guard, tool_results, show_denial));
            }
        };
        let merged_args = merge_args::merge_global_args(updated.as_ref().unwrap_or(&call.args), arguments);

        // 核准後、執行前的檢查：檔案工具重驗 deny（D-148）、worktree 隔離（REQ-189）。
        let target = match self.check_before_run(&call.name, &call.args, &merged_args, target) {
            Ok(target) => target,
            Err(msg) => return Ok(self.refuse(tool_call, Source::Gate, &format!("denied: {msg}"), msg, guard, tool_results, render_tool_events)),
        };
        if let Some(tool) = self.tools.get(&tool_call.name) {
            let tool = tool.clone();
            run_budget::check()?;
            let done = self.exec_single_tool(
                &tool,
                tool_call,
                merged_args,
                target.as_ref(),
                approved.as_ref(),
                guard,
                tool_results,
                render_tool_events,
            ).await?;
            run_budget::check()?; // 子代理可能已達上限（SA-034）
            return Ok(done);
        }

        // Add error as a tool message
        let error_msg = tool_error::missing_tool_message(&tool_call.name);
        guard.record(&tool_call.name, &tool_call.args, "tool not found");
        if render_tool_events {
            crate::tool_render::render_refusal(&error_msg, true);
        }
        tool_results.push(error_msg.clone());
        Ok((error_msg, true))
    }

    /// SA-346 批次 1c：`{"continue": false}` 登記結束回合；`ask` 由呼叫端在核准後再呼叫。
    pub(super) fn hold_hook_stop(&mut self, stop: Option<post_tool_hook::HookStop>, call_id: &str) {
        if let Some(stop) = stop {
            self.hold_hook_text(&format!("{} hook stopped continuation (tool call {call_id}): {}", stop.source, stop.reason));
            self.hook_stop.get_or_insert(stop);
        }
    }

    /// D-111：單一工具呼叫的執行與結果上報；主對話送 `tool_progress` 心跳，
    /// subagent 內部工具由轉送端濾除（見 agent.rs 與 tool/agent.rs 的 forwarder）。
    async fn exec_single_tool(
        &mut self,
        tool: &Arc<dyn Tool>,
        tool_call: &ToolCall,
        merged_args: Value,
        target: Option<&FileTarget>,
        approved: Option<&Loss>,
        guard: &mut LoopGuard,
        tool_results: &mut Vec<String>,
        render_tool_events: bool,
    ) -> Result<(String, bool), anyhow::Error> {
        self.tag_agent_tool_call(tool, &tool_call.name, &tool_call.id);
        // 執行前讀取原內容，供成功後顯示差異（REQ-315 FR-315-09）
        let file = crate::tool_render::FilePreview::read(render_tool_events, &tool_call.name, &merged_args, target);
        // D-285：子代理不畫動畫列，避免與主 session 的 Agent 動畫列互相覆寫。
        let tool_spinner = crate::tool_render::Spinner::start(
            render_tool_events && !self.suppress_spinner,
            &crate::tool_render::display_name(&tool_call.name),
        );
        // D-111：主對話工具執行期間送 `tool_progress` 心跳；subagent 內部工具由轉送端濾除。
        let watched = self.watch_tool(tool.as_ref(), &tool_call.name, &merged_args, target);
        let mut sink = self.event_sink.take();
        let command = super::file_gate::bash_command(&tool_call.name, &merged_args);
        let work = self.run_tool(tool, &tool_call.name, merged_args, target, approved);
        let output = tool_progress::Heartbeat::new(tool_call, &self.session_id).during(&mut sink, work).await;
        self.event_sink = sink;
        let (result, mut is_error) = match output {
            Ok(res) => { let failed = tool_error::invoke_result_failed(&res); (res, failed) }
            Err(e) if e.is::<AttemptsExhausted>() => return Err(e), // 只發生在 `-p`，沒有動畫列要停（SA-310）
            Err(e) => (json!({"error": format!("{:#}", e)}), true),
        };
        let finished = watched.and_then(|w| w.finish(&tool_call.name, &result, is_error));
        if let Some(spinner) = tool_spinner {
            spinner.stop().await;
        }
        self.touch_file(&tool_call.name, target, is_error);
        self.touch_command(command.as_deref(), &result);
        // Add tool result as a tool message
        let mut result_string = self.tool_result_text(&tool_call.name, result);
        if render_tool_events { self.erase_parent_spinner(); crate::tool_render::render_tool_result(&result_string, is_error, file); }
        // 畫面顯示原本的結果；模型訊息、會話紀錄、事件與進度摘要用 hook 改寫後的（SA-346）。
        if let Some(finished) = finished {
            if let Some(rewritten) = self.run_post_tool_hooks(tool_call, finished, render_tool_events).await {
                result_string = rewritten.text;
                is_error |= rewritten.aborted;
            }
        }
        guard.record(&tool_call.name, &tool_call.args, &if is_error { format!("error: {result_string}") } else { result_string.clone() });
        tool_results.push(format!("Tool {} executed", tool_call.name));
        Ok((result_string, is_error))
    }

    /// D-285：子代理的工具列印在主 session 的 Agent 動畫列之後時，先清掉那一列，避免結果接在動畫列後面。
    /// 主 session 自己的工具動畫在列印前已停止，這裡不作用。
    pub(super) fn erase_parent_spinner(&self) {
        if self.suppress_spinner {
            oh_my_moda_ui::progress_line::erase();
        }
    }

    /// REQ-180 FR-180-05(c)：分類器失敗不可自動核准，不得放寬為放行。
    /// 互動時強制詢問使用者；使用者拒絕、非 TTY 或 stdin 關閉時回傳拒絕訊息（Some），供呼叫端
    /// 作為 tool_result 回傳給模型；使用者核准時回傳 None，呼叫端繼續執行該工具。
    pub(super) async fn classifier_failed_denied(
        &self,
        tool_call: &ToolCall,
        arguments: Option<&Value>,
        msg: &str,
        guard: &mut LoopGuard,
        tool_results: &mut Vec<String>,
        render_tool_events: bool,
    ) -> Result<Option<String>, anyhow::Error> {
        let ToolCall { name: tool_name, args: tool_args, .. } = tool_call;
        let description = format!("{}: {msg}", crate::classifier::tool_description(tool_name, tool_args));
        let (approved, said) = self.ask_after_classifier_failure(tool_call, arguments, msg, &description).await?;
        if approved {
            return Ok(None);
        }
        let denied_msg = format!("Permission denied (deny) for tool {tool_name}: {}", auto_gate::classifier_unavailable_msg(&description));
        let denied_msg = super::prompt_answer::with_said(denied_msg, said);
        guard.record(tool_name, tool_args, &denied_msg);
        if render_tool_events {
            crate::tool_render::render_refusal(&denied_msg, true);
        }
        tool_results.push(denied_msg.clone());
        Ok(Some(denied_msg))
    }
}
