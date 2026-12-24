//! REQ-043：權限提示由誰回答（`--permission-prompts host|none`、`--permission-prompt-tool`）。
//!
//! - `none`（`Deny`）：一律拒絕，tool_result 為 [`NONE_DENIED_MESSAGE`]（對標 CC P3）。
//! - `host`（`User`）：
//!   - `--print`（`headless`）且有 `prompt_tool`：呼叫該 MCP 工具，依回傳 `behavior` 放行／拒絕；
//!   - `--print` 無 handler：直接拒絕，tool_result 含「needs approval」（對標 CC P1）；
//!   - 互動模式：終端 y/n 詢問（非 TTY 時 fail-fast 拒絕，FR-153-02）。
//! - 舊值 `auto`：自動核准。

use super::merge_args::merge_global_args;
use super::AgenticLoop;
use crate::approval_prompt::{self, FileChange, Request, Screen};
use oh_my_moda_config::permission_prompts::NONE_DENIED_MESSAGE;
use oh_my_moda_config::settings::{PermissionPrompts, Settings};
use oh_my_moda_hooks::hook::tool_input::{from_claude_input, to_claude_input};
use oh_my_moda_model::traits::ToolCall;
use serde_json::{json, Value};
use std::io::{IsTerminal, Write};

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
    ) -> Result<PromptAnswer, anyhow::Error> {
        // FR-200-05: prompts=auto must not print a per-call approval line.
        if self.settings.permissions.prompts == PermissionPrompts::Auto {
            return Ok(PromptAnswer::Allow(None));
        }
        self.answer_always_ask(call, arguments, reason).await
    }

    /// 同 [`Self::answer_prompt`]，但 `auto` 不能代替使用者核准（[`crate::tool::Loss::always_ask`]）。
    pub(super) async fn answer_always_ask(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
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
        if !std::io::stdin().is_terminal() {
            eprintln!(
                "--permission-prompts host but stdin is not an interactive terminal; refusing the tool call that requires permission (fail-fast): {description}"
            );
            return Ok(denied());
        }
        let allowed = self.ask_in_terminal("Permission required for: ", call, arguments, reason).await?;
        Ok(if allowed { PromptAnswer::Allow(None) } else { denied() })
    }

    /// REQ-180 FR-180-05(a)：分類器失敗時的強制詢問。不看 `permissions.prompts`（不會因 `auto` 自動
    /// 核准，也不會因 `deny` 自動拒絕）；stdin 不是終端時拒絕。
    pub(super) async fn ask_after_classifier_failure(
        &self,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
        description: &str,
    ) -> Result<bool, anyhow::Error> {
        if !std::io::stdin().is_terminal() {
            eprintln!("classifier failed and stdin is not an interactive terminal; denying the tool call: {description}");
            return Ok(false);
        }
        let label = "Classifier could not determine safety. Permission required for: ";
        self.ask_in_terminal(label, call, arguments, reason).await
    }

    /// 顯示實際會執行的內容並詢問（REQ-307）。
    pub(super) async fn ask_in_terminal(
        &self,
        label: &str,
        call: &ToolCall,
        arguments: Option<&Value>,
        reason: &str,
    ) -> Result<bool, anyhow::Error> {
        let merged = merge_global_args(&call.args, arguments);
        // 路徑換成工具會開啟的絕對路徑：write、edit 一律換，其他工具只在寫法不同（`~/`、`..`）時換。
        let args = match self.file_target(&call.name, &merged) {
            Some(target) if matches!(call.name.as_str(), "write" | "edit") => target.opened_args(&merged),
            Some(target) => target.gate_args(&merged),
            None => merged,
        };
        // 只讀檔一次；答案無效而重新詢問時，顯示的仍是同一份內容。
        let change = FileChange::read(&call.name, &args);
        let about = self.tools.get(&call.name).map(|t| t.description()).unwrap_or_default();
        let request = Request { tool: &call.name, args: &args, about: &about, reason, change: change.as_ref() };
        terminal_prompt(|| approval_prompt::question(label, &request, Screen::current())).await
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

/// 終端 y/n 詢問；EOF 或讀取錯誤視為拒絕。
async fn terminal_prompt(question: impl Fn() -> String) -> Result<bool, anyhow::Error> {
    loop {
        let question = question();
        let read_result = tokio::task::spawn_blocking(move || -> std::io::Result<(usize, String)> {
            let mut input = String::new();
            let n = oh_my_moda_ui::stdin_gate::ask_line(|| crate::loop_helpers::show_question(&question), &mut input)?;
            Ok((n, input))
        })
        .await?;
        let input = match read_result {
            // EOF on stdin (non-interactive environments) defaults to deny.
            Ok((0, _)) => {
                eprintln!("stdin closed; denying permission by default");
                return Ok(false);
            }
            Ok((_, input)) => {
                // When kernel ECHO is off (not the default since D-018), echo the answer line ourselves.
                if crate::loop_helpers::stdin_echo_suspended() {
                    print!("{input}");
                    let _ = std::io::stdout().flush();
                }
                input.trim().to_lowercase()
            }
            Err(_) => {
                crate::loop_helpers::wait_if_escaped().await;
                return Ok(false);
            }
        };
        match input.as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Please enter 'y' for yes or 'n' for no."),
        }
    }
}

#[cfg(test)]
mod tests;
