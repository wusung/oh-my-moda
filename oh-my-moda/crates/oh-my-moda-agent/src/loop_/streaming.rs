//! `run_streaming`：以 callback 輸出的 agentic loop。

use super::events::tool_result_message;
use super::generate::TurnFallback;
use super::loop_guard::LoopGuard;
use super::tool_permission::{should_show_permission_notification, ToolPermission};
use super::{debug_tools, empty_response, prompt_answer, AgenticLoop};
use oh_my_moda_hooks::StopDecision;
use oh_my_moda_model::traits::Generation;
use std::future::Future;
use std::pin::Pin;

impl AgenticLoop {
    /// Run the agentic loop with streaming output via callback.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    /// The `callback` function is called with each chunk of output as it's generated.
    /// The `arguments` parameter provides default arguments that are merged into every tool call.
    pub async fn run_streaming<F>(&mut self, prompt: String, arguments: Option<serde_json::Value>, mut callback: F) -> Result<String, anyhow::Error>
    where
        F: FnMut(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send,
    {
        // Initialize messages
        let mut messages = Vec::new();

        // Insert system prompt as the first message if present
        if let Some(system_prompt) = &self.system_prompt {
            messages.push(Generation {
        thinking: Vec::new(), usage: None,
                text: system_prompt.clone(),
                tool_calls: Vec::new(),
            });
        }
        self.autocompact_history();
        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        self.start_user_turn(&mut messages, prompt.clone());

        // REQ-196: turn limit (--max-turns > OMMD_MAX_ITERATIONS > mode default)
        // plus no-progress detection via LoopGuard.
        let mut guard = LoopGuard::new();
        let mut turn: u32 = 0;
        // Number of times a Stop hook has blocked the session end. Handoff caps this at 2.
        let mut stop_blocks: u32 = 0;
        // REQ-174：turn 範圍的 fallback 狀態；每次 run/run_streaming 重建（FR-174-08）。
        let mut turn_fallback = TurnFallback::default();
        loop {
            // REQ-196：達上限 → wrap-up（計入上限）後以 error_max_turns 結束。
            turn += 1;
            if guard.limit_reached(turn) {
                return Err(self.stop_at_turn_limit(&mut messages, &mut turn_fallback, &guard, turn).await);
            }
            // Format messages for the model API
            let formatted_prompt = self.next_request(&mut messages);
            let _hook_cwd = crate::exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();

            let tool_definitions = debug_tools::announce(self.refreshed_tool_definitions().await);

            // Generate a response from the model with tool definitions (REQ-174 fallback chain).
            let model_spinner =
                crate::tool_render::Spinner::start(self.tool_events_visible(), crate::tool_render::THINKING_LABEL);
            let gen_result = self
                .generate_with_fallback(&formatted_prompt, &tool_definitions, &mut turn_fallback)
                .await;
            if let Some(spinner) = model_spinner {
                spinner.stop().await;
            }
            // FR-168-28：連線中斷但已有區塊完成時，不重送、不切換 fallback，改為保留內容並繼續回合。
            let (raw_generation, is_preserved) = self.handle_preserved_or_error(gen_result)?;
            let generation = empty_response::reject_empty(raw_generation)?;

            // Send the model's text response to the callback
            if !generation.text.is_empty() {
                callback(generation.text.clone()).await;
            }

            // FR-168-28 / A1.5：互動模式文字-only 保留內容，顯示通知並正常結束回合。
            if is_preserved && generation.tool_calls.is_empty() && !generation.text.trim().is_empty() {
                return Ok(generation.text);
            }
            if self.tool_events_visible()
                && !generation.text.is_empty()
                && !generation.tool_calls.is_empty()
            {
                crate::tool_render::render_assistant_text(&generation.text);
            }

            // If the model returned tool calls, we execute them and add the results to the messages.
            if !generation.tool_calls.is_empty() {
                // Add the assistant's message with tool calls
                self.record_assistant_tool_calls(&mut messages, &generation);
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);
                    // D-005: no-progress detection — abort before executing a
                    // tool call identical (name + args) to the previous N-1 calls.
                    if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
                        let err = guard.no_progress_abort(&tool_call.name, count);
                        return Err(self.stop_after_tool_error(err, &tool_call_id, &mut messages, &mut turn_fallback, &guard, turn).await);
                    }
                    // hook 只在這裡執行一次；process_tool_call() 沿用同一份結果與生效參數（D-196）。
                    let prepared = self.prepare_call(&tool_call).await;
                    let permission = self.prepared_gate(&prepared).await;
                    let hook_asks = matches!(permission, ToolPermission::HookAsk(_));
                    match permission {
                        ToolPermission::Deny(msg) => {
                            prepared.show_notices(self.render_tool_events);
                            guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
                            messages.push(tool_result_message(&tool_call_id, msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &msg, true);
                            tool_results.push(msg.clone());
                            callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, msg)).await;
                            continue;
                        }
                        ToolPermission::NeedsPrompt(reason) => {
                            // Check if we should show permission notifications based on mode and prompts
                            if should_show_permission_notification(&self.plan_mode.get(), &self.settings.permissions.prompts) {
                                // 詢問交給 process_tool_call()（先顯示工具標頭再詢問，FR-200-01）；這裡再問一次會讓使用者被問兩次、
                                // 只回一次 y 就卡住（ac200_07；DEVELOP-REGRESS-37237a7）。
                            } else {
                                // Minimize permission notifications: automatically deny in auto/accept/dontAsk mode
                                let denied_msg = prompt_answer::auto_denied_message(self.settings.permissions.prompts, &tool_call.name, &prepared.call.args, &reason);
                                guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg, true);
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                continue; // Skip the rest of the loop for this tool call
                            }
                        }
                        // 詢問交給 process_tool_call()；每個模式都要問，包含 dontAsk。
                        ToolPermission::Allow | ToolPermission::HookAsk(_) | ToolPermission::AutoAsk(_) => {}
                        ToolPermission::ClassifierFailed(msg) => {
                            if let Some(denied_msg) = self.classifier_failed_denied(
                                &prepared.call, arguments.as_ref(), &msg, &mut guard, &mut tool_results, self.render_tool_events,
                            ).await? {
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg, true);
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                continue;
                            }
                        }
                    }

                    if self.skipped_in_plan_mode(&tool_call.name) && !hook_asks {
                        let plan_msg = format!("tool \"{}\" not executed: plan mode — present the plan via ExitPlanMode for approval", tool_call.name);
                        guard.record(&tool_call.name, &tool_call.args, "planned (not executed, plan mode)");
                        messages.push(tool_result_message(&tool_call_id, plan_msg.clone(), false));
                        self.record_tool_result(&tool_call_id, &plan_msg, false);
                        tool_results.push(plan_msg.clone());
                        callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, plan_msg)).await;
                        continue;
                    }

                    let (result_string, is_error) = match self.process_tool_call(
                        &tool_call,
                        Some(prepared),
                        arguments.as_ref(),
                        &mut guard,
                        &mut tool_results,
                        self.render_tool_events,
                    ).await {
                        Ok(result) => result,
                        Err(e) => return Err(self.stop_after_tool_error(e, &tool_call_id, &mut messages, &mut turn_fallback, &guard, turn).await),
                    };
                    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
                    messages.push(tool_result_message(&tool_call_id.clone(), result_string.clone(), is_error));
                    self.record_tool_result(&tool_call_id.clone(), &result_string, is_error);
                    callback(format!("{}{}\n{}", prefix, tool_call_id.clone(), result_string)).await;
                }
                self.push_mid_turn_messages(&mut messages);
            } else {
                // No tool calls, we assume the model has returned a final answer.
                let mut full_output = String::with_capacity(prompt.len() + generation.text.len() + 1);
                full_output.push_str(&prompt);
                full_output.push('\n');
                full_output.push_str(&generation.text);
                match self.hooks.run_stop(&self.session_id, &_hook_cwd, self.scratchpad_dir.as_deref()).await {
                    StopDecision::Block(reason) => {
                        if stop_blocks >= 2 {
                            eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            );
                            self.record_assistant(&generation);
                            return Ok(full_output);
                        }
                        stop_blocks += 1;
                        messages.push(Generation {
                            thinking: Vec::new(), usage: None,
                            text: reason,
                            tool_calls: Vec::new(),
                        });
                        continue;
                    }
                    StopDecision::Allow => {
                        self.record_assistant(&generation);
                        return Ok(full_output);
                    }
                }
            }
        }
    }
}
