//! 單一工具呼叫的執行流程：hook、權限、執行與結果。

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::sync::Arc;
use std::fs;

use super::loop_guard::LoopGuard;
use super::max_turns::HookInterrupt;
use super::tool_permission::ToolPermission;
use super::{auto_gate, merge_args, post_tool_hook, pre_tool_hook, prompt_answer, tool_error, tool_progress, AgenticLoop};
use crate::tool::{Loss, Tool};
use crate::run_budget;
use crate::tool::file_access::FileTarget;
use crate::tool::structured_output::AttemptsExhausted;
use crate::denials::Source;
use oh_my_moda_config::permission::HookVote;
use oh_my_moda_config::settings::PermissionPrompts;
use oh_my_moda_hooks::{SubagentStartInput, HookPaths};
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
        self.check_no_progress(guard, tool_call)?;
        let mut prepared = match prepared { Some(p) => p, None => self.prepare_call(tool_call).await };
        let call = &prepared.call;
        // SA-346 批次 1c：非 `ask` 的 continue: false 先登記結束回合（ask 遞延到核准後）。
        if prepared.hook.vote != HookVote::Ask { self.hold_hook_stop(prepared.hook_end.take(), &call.id); }
        // FR-200-01: one header line per tool call, before any
        // permission prompt or execution. 顯示生效參數。
        if render_tool_events { self.erase_parent_spinner(); crate::tool_render::render_tool_call(&call.name, &call.args); }
        self.show_hook_output(&prepared, render_tool_events);
        if let Some(msg) = &prepared.denied {
            return self.refuse_hook_denied(tool_call, msg, guard, tool_results, render_tool_events);
        }
        let show_denial = render_tool_events && self.settings.permissions.prompts != PermissionPrompts::Auto;
        let target = self.file_target(&call.name, &call.args);
        #[cfg(unix)]
        self.record_write_pin(target.as_ref());
        let mut approved = prepared.hook.loss.clone();
        // SA-153：settings deny 優先序已併入 gate_target（deny > ask > allow）。
        let permission = self.registered_target_gate(&call.name, &call.args, target.as_ref(), &prepared.hook).await.with_loss(approved.as_ref());
        // REQ-047：有本機核准者時，閘門的放行與詢問都改由它決定；拒絕不變。
        let local = if matches!(permission, ToolPermission::Deny(_)) { None } else { self.ask_local_approver(call, arguments, &permission).await };
        // `permission` 會被 match 移走，先取得來源。
        let (mut source, mut interrupt) = (self.denial_source(&permission, &prepared.hook, local.is_some()), false);
        let answer = match permission {
            ToolPermission::Deny(msg) => {
                return Ok(self.refuse(tool_call, source, &format!("denied: {msg}"), msg, guard, tool_results, show_denial));
            }
            _ if local.is_some() => local.unwrap_or_else(|| prompt_answer::PromptAnswer::Deny(String::new())),
            ToolPermission::Allow => prompt_answer::PromptAnswer::Allow(None),
            ToolPermission::ClassifierFailed(msg) => match self.classifier_failed_denied(call, arguments, &msg, guard, tool_results, render_tool_events).await? {
                Some(msg) => {
                    self.report_denial(source, tool_call, &msg); // 用模型原本的參數，不是 hook 改寫後的
                    return Ok((msg, true));
                }
                None => prompt_answer::PromptAnswer::Allow(None),
            },
            asking => {
                let asked = self.ask_permission(call, arguments, asking, &mut approved, &prepared.hook).await?;
                self.show_permission_hook(&asked, &call.name, render_tool_events);
                (source, interrupt) = (if asked.by_hook { Source::Hook } else { source }, asked.interrupt);
                asked.answer
            }
        };
        // REQ-043：`updated` 是 prompt tool 或 PermissionRequest hook 改寫的參數；不重跑 PreToolUse hook。
        let updated = match answer {
            prompt_answer::PromptAnswer::Allow(updated) => {
                // `ask` ＋ `{"continue": false}`：使用者核准後執行並結束回合（SA-346 批次 1c）。
                self.hold_hook_stop(prepared.hook_end.take(), &call.id);
                updated
            }
            prompt_answer::PromptAnswer::Deny(msg) => {
                let refused = self.refuse(tool_call, source, &msg.clone(), msg, guard, tool_results, show_denial);
                return if interrupt { Err(HookInterrupt(refused.0).into()) } else { Ok(refused) };
            }
        };
        let merged_args = merge_args::merge_global_args(updated.as_ref().unwrap_or(&call.args), arguments);

        // 核准後、執行前的檢查：檔案工具重驗 deny（D-148）、worktree 隔離（REQ-189）。
        let target = match self.check_before_run(&call.name, &call.args, &merged_args, target) {
            Ok(target) => target,
            Err(msg) => return Ok(self.refuse(tool_call, Source::Gate, &format!("denied: {msg}"), msg, guard, tool_results, render_tool_events)),
        };
        self.maybe_run_subagent_start(tool_call).await;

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

    /// D-005：no-progress 檢測，連續 N-1 次相同（name + args）呼叫則中止。
    fn check_no_progress(&mut self, guard: &mut LoopGuard, tool_call: &ToolCall) -> Result<(), anyhow::Error> {
        if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
            return Err(guard.no_progress_abort(&tool_call.name, count));
        }
        Ok(())
    }

    /// PreToolUse hook 已拒絕：統一回報並中止此呼叫。
    fn refuse_hook_denied(
        &mut self,
        tool_call: &ToolCall,
        msg: &str,
        guard: &mut LoopGuard,
        tool_results: &mut Vec<String>,
        render_tool_events: bool,
    ) -> Result<(String, bool), anyhow::Error> {
        let outcome = format!("denied: {msg}");
        Ok(self.refuse(tool_call, Source::Hook, &outcome, msg.to_string(), guard, tool_results, render_tool_events))
    }

    /// `Agent` 工具呼叫前觸發 SubagentStart（FR-309-22）；只能加上下文，不能阻擋。
    async fn maybe_run_subagent_start(&self, tool_call: &ToolCall) {
        if tool_call.name != "Agent" || !self.hooks.has_subagent_start() {
            return;
        }
        let agent_type = tool_call
            .args
            .get("subagent_type")
            .and_then(|v| v.as_str())
            .unwrap_or("default");
        let session = self.hook_session();
        let sin = session.input();
        let input = SubagentStartInput {
            session_id: sin.session_id,
            cwd: sin.cwd,
            paths: HookPaths {
                scratchpad_dir: sin.scratchpad_dir,
                transcript_path: sin.transcript_path,
                agent: sin.agent,
            },
            agent_id: &tool_call.id,
            agent_type,
        };
        let _outcome = self.hooks.run_subagent_start(input).await;
    }

    /// SA-440：hook 後、核准前記下寫入目標 pin `{literal, resolved, (dev, ino)}`；同 literal 路徑以第一次為準。
    /// `resolved` 是逐層追蹤符號連結後的實際位置，以免工作目錄內的合法連結與外部換檔混為一談。
    #[cfg(unix)]
    fn record_write_pin(&mut self, target: Option<&FileTarget>) {
        let Some(t) = target else { return };
        // 路徑本身是符號連結且連結目標是絕對路徑時不記 pin。寫入該位置等於穿透寫入連結目標；
        // 對「新檔位置已是連結」應拒絕（SA-440 新檔於 symlink 位置）。相對連結是工作目錄內的
        // 本地別名（d134 內部連結寫入），照常記 pin，讓 pinned_check 的 pin 比對放行合法內部連結。
        // 絕對目標連結若指向工作目錄外，會被 pinned_check 的 roots 圍檢擋下；指向內部且無 pin
        // 則以「新檔於 symlink 位置」拒絕。
        if t.path().symlink_metadata().is_ok_and(|m| m.file_type().is_symlink())
            && fs::read_link(t.path()).is_ok_and(|tgt| tgt.is_absolute())
        {
            return;
        }
        let Some(resolved) = oh_my_moda_config::file_update::pinned::resolve_links(t.path()) else { return };
        let Ok(md) = std::fs::metadata(&resolved) else { return };
        self.pinned.record(t.raw().to_string(), resolved, md.dev(), md.ino(), md.nlink());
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
        // 執行前讀取原內容，供成功後顯示差異（REQ-315 FR-315-09）。
        // 只對 write/edit 捕獲預覽（含 `-p` 非終端）以算增刪行數；其它工具不讀檔。
        let captured = matches!(tool_call.name.as_str(), "write" | "edit" | "NotebookEdit").then(|| {
            let args = target.map_or_else(|| merged_args.clone(), |t| t.opened_args(&merged_args));
            crate::tool_render::FilePreview::capture(&tool_call.name, &args)
        }).flatten();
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
        // 成功時累計增刪行數（寫會話紀錄檔；`-p` 與子代理皆計入）。
        if !is_error {
            if let Some((added, removed)) = captured.as_ref().and_then(|f| f.line_counts()) {
                run_budget::record_lines(added, removed);
            }
        }
        let finished = watched.and_then(|w| w.finish(&tool_call.name, &result, is_error));
        if let Some(spinner) = tool_spinner {
            spinner.stop().await;
        }
        self.touch_file(&tool_call.name, target, is_error);
        self.touch_command(command.as_deref(), &result);
        // Add tool result as a tool message
        let result_json = result.to_string();
        let mut result_string = self.tool_result_text(&tool_call.name, result);
        let file = if render_tool_events { captured } else { None };
        if render_tool_events {
            self.erase_parent_spinner();
            // `Agent` 工具結果：畫面仍用原 JSON；模型訊息與會話紀錄用加框架的純文字（result_string）。
            let display = if tool_call.name == "Agent" {
                result_json
            } else {
                result_string.clone()
            };
            crate::tool_render::render_tool_result(&display, is_error, file);
        }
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
