//! REQ-043：權限提示由誰回答（`--permission-prompts host|none`、`--permission-prompt-tool`）。
//!
//! - `none`（`Deny`）：一律拒絕，tool_result 為 [`NONE_DENIED_MESSAGE`]（對標 CC P3）。
//! - `host`（`User`）：
//!   - `--print`（`headless`）且有 `prompt_tool`：呼叫該 MCP 工具，依回傳 `behavior` 放行／拒絕；
//!   - `--print` 無 handler：直接拒絕，tool_result 含「needs approval」（對標 CC P1）；
//!   - 互動模式：在終端詢問，見 `terminal_prompt`（非 TTY 時 fail-fast 拒絕，FR-153-02）。
//! - 舊值 `auto`：自動核准。

use super::merge_args::merge_global_args;
use super::{terminal_prompt, AgenticLoop};
use crate::approval_prompt::dialog::{Answer, Offers};
use crate::approval_prompt::{FileChange, Request};
use crate::user_echo;
use oh_my_moda_config::permission_prompts::NONE_DENIED_MESSAGE;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_hooks::hook::tool_input::{from_claude_input, to_claude_input};
use oh_my_moda_model::traits::ToolCall;
use serde_json::{json, Value};
use std::io::IsTerminal;

/// 權限提示的回答。
pub(super) enum PromptAnswer {
    /// 放行；`Some` 為 prompt tool 回傳的 `updatedInput`（取代原工具參數）。
    Allow(Option<Value>),
    /// 拒絕；字串為完整 tool_result 文字。
    Deny(String),
}

/// `decide()` 的 interactive 參數：`--print` 時只有設定了 prompt tool 的 `host` 才算有人回答
/// （ask 規則交給 prompt tool）；互動模式沿用 stdin 是否為 TTY。
pub(super) fn decide_interactive(settings: &Settings, stdin_tty: bool) -> bool {
    let p = &settings.permissions;
    if p.headless {
        p.prompts == PermissionPrompts::User && p.prompt_tool.is_some()
    } else {
        stdin_tty
    }
}

/// run_streaming 在不顯示提示的模式下自動拒絕時的 tool_result 文字。
pub(super) fn auto_denied_message(prompts: PermissionPrompts, tool: &str, args: &Value, reason: &str) -> String {
    if prompts == PermissionPrompts::Deny {
        return NONE_DENIED_MESSAGE.to_string();
    }
    format!("Permission denied (deny) for tool {tool}: {}：{reason}", crate::classifier::tool_description(tool, args))
}

/// 拒絕訊息接上使用者的附加說明：`\nThe user said: <文字>`；沒有說明則原樣（SA-355 commit 2 補正）。
pub(super) fn with_said(message: String, said: Option<String>) -> String {
    match said {
        Some(s) if !s.trim().is_empty() => format!("{message}\nThe user said: {s}"),
        _ => message,
    }
}

/// FR-043-03：`host` 在 `--print` 下沒有 handler 時的 tool_result（對標 CC P1「needs approval」）。
fn host_unanswered_message(description: &str) -> String {
    format!(
        "{description} — this call needs approval, but no permission prompt handler is configured \
         (--permission-prompts host without --permission-prompt-tool), so it was not granted. \
         The action was NOT performed; do not claim it succeeded, and do not retry it."
    )
}

/// FR-043-04：解讀 prompt tool 的回傳（MCP content text 內的 JSON）。
pub(super) fn parse_prompt_tool_result(tool: &str, result: &Value) -> PromptAnswer {
    let text = result
        .get("content")
        .and_then(Value::as_array)
        .and_then(|blocks| blocks.iter().find_map(|b| b.get("text").and_then(Value::as_str)))
        .unwrap_or_default();
    let parsed: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    match parsed.get("behavior").and_then(Value::as_str) {
        Some("allow") => PromptAnswer::Allow(parsed.get("updatedInput").filter(|v| v.is_object()).cloned()),
        Some("deny") => PromptAnswer::Deny(
            parsed.get("message").and_then(Value::as_str).map_or_else(
                || format!("Permission denied by permission prompt tool {tool}"),
                str::to_string,
            ),
        ),
        _ => PromptAnswer::Deny(format!(
            "Permission denied: permission prompt tool {tool} returned an invalid response (expected {{\"behavior\":\"allow\"|\"deny\"}}): {text}"
        )),
    }
}

impl AgenticLoop {
    /// 回答一次權限提示（REQ-043）。`arguments` 是執行時會併入的全域參數。
    pub(super) async fn answer_prompt(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
        offers: Offers,
    ) -> Result<PromptAnswer, anyhow::Error> {
        // FR-200-05: prompts=auto must not print a per-call approval line.
        // D-314：plan 模式下 auto 不代替使用者核准（AC-203-01-f）。
        let plan = self.plan_mode.get() == PermissionMode::Plan;
        if self.settings.permissions.prompts == PermissionPrompts::Auto && !plan {
            return Ok(PromptAnswer::Allow(None));
        }
        self.answer_always_ask_with(call, arguments, reason, offers).await
    }

    /// 同 [`Self::answer_prompt`]，但 `auto` 不能代替使用者核准（[`crate::tool::Loss::always_ask`]）。
    pub(super) async fn answer_always_ask(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
    ) -> Result<PromptAnswer, anyhow::Error> {
        self.answer_always_ask_with(call, arguments, reason, Offers::default()).await
    }

    /// 同 [`Self::answer_always_ask`]，並可提供「不再詢問」類的第 2 項（SA-355 c-2a）。
    pub(super) async fn answer_always_ask_with(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
        offers: Offers,
    ) -> Result<PromptAnswer, anyhow::Error> {
        let tool_name = &call.name;
        // 拒絕訊息與 stderr 只用這段簡短摘要，不含參數值（FR-307-12）。
        let description = format!("{}: {reason}", crate::classifier::tool_description(tool_name, &call.args));
        let perms = &self.settings.permissions;
        if perms.prompts == PermissionPrompts::Deny {
            return Ok(PromptAnswer::Deny(NONE_DENIED_MESSAGE.to_string()));
        }
        if perms.headless {
            return Ok(match perms.prompt_tool.as_deref() {
                Some(pt) => self.ask_prompt_tool(pt, tool_name, &call.args, &call.id).await,
                None => PromptAnswer::Deny(host_unanswered_message(&description)),
            });
        }
        let denied = || PromptAnswer::Deny(format!("Permission denied (deny) for tool {tool_name}: {description}"));
        // FR-153-02：非互動（stdin 不是 TTY）時首次需要權限的呼叫即以明確錯誤拒絕——不阻塞、不 EOF 迴圈。
        // 背景工作階段（--bg）除外：需等待使用者透過 `attach` 核准（REQ-036 FR-036-12），不得自動拒絕。
        if !std::io::stdin().is_terminal() {
            if let Some(ipc) = &self.bg_ipc {
                if ipc.is_background() {
                    ipc.approval_request(tool_name, &description, &call.id);
                    match ipc.wait_for_answer(&call.id).await {
                        Ok(true) => return Ok(PromptAnswer::Allow(None)),
                        Ok(false) => {
                            let msg = format!("Permission denied (deny) for tool {tool_name}: {description}");
                            return Ok(PromptAnswer::Deny(msg));
                        }
                        Err(e) => {
                            let msg = format!("Permission denied (deny) for tool {tool_name}: IPC error: {e}");
                            return Ok(PromptAnswer::Deny(msg));
                        }
                    }
                }
            }
            oh_my_moda_config::terminal_output::print(|| eprintln!(
                "--permission-prompts host but stdin is not an interactive terminal; refusing the tool call that requires permission (fail-fast): {description}"
            ));
            return Ok(denied());
        }
        let (answer, text) = self.ask_in_terminal_with("Permission required for: ", call, arguments, reason, &offers).await?;
        Ok(self.apply_answer(answer, text, &denied))
    }

    /// REQ-180 FR-180-05(a)：分類器失敗時的強制詢問。不看 `permissions.prompts`（不會因 `auto` 自動
    /// 核准，也不會因 `deny` 自動拒絕）；stdin 不是終端時拒絕。
    /// 第二個值只有拒絕時（使用者輸入附加說明）才有內容。
    pub(super) async fn ask_after_classifier_failure(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
        description: &str,
    ) -> Result<(bool, Option<String>), anyhow::Error> {
        if self.local_approver.is_some() {
            return Ok((false, None)); // 只由核准者決定，不在終端機另外詢問（REQ-047）
        }
        if !std::io::stdin().is_terminal() {
            oh_my_moda_config::terminal_output::print(|| eprintln!("classifier failed and stdin is not an interactive terminal; denying the tool call: {description}"));
            return Ok((false, None));
        }
        let label = "Classifier could not determine safety. Permission required for: ";
        self.ask_in_terminal(label, call, arguments, reason).await
    }

    /// 顯示實際會執行的內容並詢問（REQ-307）；只有核准與拒絕。
    /// 第二個值只有拒絕時（使用者輸入附加說明）才有內容。
    pub(super) async fn ask_in_terminal(
        &self,
        label: &str,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
    ) -> Result<(bool, Option<String>), anyhow::Error> {
        let (answer, text) = self.ask_in_terminal_with(label, call, arguments, reason, &Offers::default()).await?;
        Ok((answer == Answer::Yes, text))
    }

    /// 核准畫面顯示的參數，也就是實際會執行的內容。
    pub(super) fn shown_args(&self, call: &ToolCall, arguments: Option<&Value>) -> Value {
        let merged = merge_global_args(&call.args, arguments);
        // 路徑換成工具會開啟的絕對路徑：write、edit 一律換，其他工具只在寫法不同（`~/`、`..`）時換。
        match self.file_target(&call.name, &merged) {
            Some(target) if matches!(call.name.as_str(), "write" | "edit" | "NotebookEdit") => target.opened_args(&merged),
            Some(target) => target.gate_args(&merged),
            None => merged,
        }
    }

    /// 同 [`Self::ask_in_terminal`]，回傳選定的意義與附加說明（SA-355 commit 2）。
    pub(super) async fn ask_in_terminal_with(
        &self,
        label: &str,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
        offers: &Offers,
    ) -> Result<(Answer, Option<String>), anyhow::Error> {
        let args = self.shown_args(call, arguments);
        // 只讀檔一次；答案無效而重新詢問時，顯示的仍是同一份內容。
        let change = FileChange::read(&call.name, &args);
        let about = self.tools.get(&call.name).map(|t| t.description()).unwrap_or_default();
        let request = Request { tool: &call.name, args: &args, about: &about, reason, change: change.as_ref() };
        // 第 2 項的規則必須與畫面上的參數一致（c-2a 審查第 5 點）。
        let shown_target = self.file_target(&call.name, &args);
        let offers = super::offers::consistent_with(offers.clone(), &call.name, &args, shown_target.as_ref());
        let (answer, text) = terminal_prompt::ask(label, &request, &offers).await?;
        // SA-355 commit 2 補正：只有 Yes / No 的附加說明顯示在對話區；規則項的 text 是規則文字，不顯示為使用者訊息（SA-355 sa355_edit_rule.rs 驗證）。
        if matches!(&answer, Answer::Yes | Answer::No) {
            if let Some(t) = &text {
                user_echo(t);
            }
        }
        // SA-355 commit 2：核准時的附加說明暫存於 AgenticLoop，於該批工具結果後送為使用者訊息。
        if matches!(&answer, Answer::Yes) {
            if let Some(t) = &text {
                self.pending_amend.lock().unwrap().push(t.clone());
            }
        }
        Ok((answer, text))
    }

    /// 呼叫 `--permission-prompt-tool`（經本 session 的 MCP 連線，沿用 `--mcp-config` allow-list）。
    pub(super) async fn ask_prompt_tool(&self, prompt_tool: &str, tool_name: &str, tool_args: &Value, tool_use_id: &str) -> PromptAnswer {
        let fail = |why: String| PromptAnswer::Deny(format!("Permission denied: permission prompt tool {prompt_tool} failed: {why}"));
        let Some(mcp) = &self.mcp else {
            return fail("MCP is not available in this session".to_string());
        };
        // D-183：與 PreToolUse hook 共用同一份欄位轉換。
        let cwd = crate::exec_cwd::current().unwrap_or_default();
        let args = json!({
            "tool_name": oh_my_moda_hooks::claude_tool_name(tool_name),
            "input": to_claude_input(tool_name, tool_args, &cwd),
            "tool_use_id": tool_use_id,
        });
        match mcp.call_by_full_name(prompt_tool, args).await {
            Ok(result) => match parse_prompt_tool_result(prompt_tool, &result) {
                PromptAnswer::Allow(Some(updated)) => from_claude_input(tool_name, tool_args, updated, &cwd)
                    .map_or_else(fail, |args| PromptAnswer::Allow(Some(args))),
                answer => answer,
            },
            Err(e) => fail(format!("{e:#}")),
        }
    }
}

#[cfg(test)]
mod tests;
