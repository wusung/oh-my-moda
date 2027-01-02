//! `Skill` 工具在 agentic loop 的處理（REQ-291）：權限判斷，以及工具結果之後的 user 文字。
//!
//! 技能內文不放在 `tool_result`，而是同一回合所有 `tool_result` 之後的 user 文字
//! （對標 Claude Code）。先暫存、在組下一個請求前一次送出：多個平行工具呼叫時，文字若夾在
//! 兩個 `tool_result` 之間，anthropic 端點會因 tool_use 沒有緊接的結果而拒絕請求。

use super::pre_tool_hook::HookGate;
use super::{auto_gate, d009_manual_reason, prompt_answer, AgenticLoop, ToolPermission};
use crate::history::HistoryEntry;
use crate::tool::{ask_user_question, structured_output};
use crate::tool::skill::{self, SkillLaunch, SkillTool, SKILL_TOOL_NAME};
use oh_my_moda_config::permission::{decide_with_hook, Decision, ToolClass};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::PermissionPrompts;
use oh_my_moda_config::skill_rules::{evaluate_input, SkillRuleTarget};
use oh_my_moda_model::traits::Generation;
use serde_json::Value;
use std::io::IsTerminal;

impl AgenticLoop {
    /// `Skill` 呼叫的權限；`tool_args` 是生效參數。無法解析的呼叫放行，由工具本身回報錯誤。
    pub(super) async fn skill_permission(&self, tool_args: &Value, hook: &HookGate) -> ToolPermission {
        let tool = self.tools.get(SKILL_TOOL_NAME).and_then(|t| t.as_any().downcast_ref::<SkillTool>());
        let Some(call) = tool.and_then(|t| t.resolve_call(tool_args).ok()) else {
            return ToolPermission::Allow;
        };
        let settings = &self.settings;
        let permissions = &settings.permissions;
        let name = &call.skill.name;
        let target =
            SkillRuleTarget { name, invoked: &call.invoked, other_names: &call.skill.other_names(), args: &call.args };
        let rule = match evaluate_input(permissions, &target, tool_args) {
            RuleDecision::Deny(_) => return ToolPermission::Deny(skill::BLOCKED_BY_RULES.to_string()),
            // 未宣告 allowed-tools 的技能只載入文字，視同已允許；仍經 decide() 套用 fail-closed。
            RuleDecision::Unmatched if call.skill.allowed_tools.is_empty() => RuleDecision::Allow(String::new()),
            rule => rule,
        };
        let (mode, prompts) = oh_my_moda_config::permission_gate::apply_gate(
            self.plan_mode.get(),
            permissions.prompts,
            &settings.disable_bypass_gate,
            &settings.disable_auto_gate,
        );
        let interactive = std::io::stdin().is_terminal();
        let answerable = prompt_answer::decide_interactive(settings, interactive);
        // PermissionRequest hook 可以代替使用者回答，`-p` 也要走到詢問（SA-346）。
        let asks_hook = self.asks_hook(SKILL_TOOL_NAME, hook.vote);
        let decision = decide_with_hook(
            mode,
            prompts,
            answerable || asks_hook,
            ToolClass::Other,
            &rule,
            hook.vote,
            settings.permissions_fail_closed,
            settings.fail_closed_source.as_deref(),
            &format!("{SKILL_TOOL_NAME}({name})"),
        );
        match decision {
            Decision::Deny { reason } => ToolPermission::Deny(reason),
            Decision::HookAsk => hook.ask_permission(settings, prompts, answerable),
            Decision::Classifier => {
                self.classifier_permission(prompts, interactive, SKILL_TOOL_NAME, tool_args).await
            }
            Decision::Allow | Decision::HookAllow | Decision::ReadOnlyAllow => ToolPermission::Allow,
            // `-p` 沒有人能回答時直接回報如何允許。
            Decision::Prompt { .. }
                if permissions.headless
                    && permissions.prompt_tool.is_none()
                    && prompts == PermissionPrompts::User
                    && !asks_hook =>
            {
                ToolPermission::Deny(skill::needs_approval(name))
            }
            Decision::Prompt { .. } => d009_manual_reason::on_prompt_permission(
                mode,
                prompts,
                permissions.deny_instead_of_prompting,
                SKILL_TOOL_NAME,
                &skill::needs_approval(name),
            ),
        }
    }

    /// 這次 `Skill` 呼叫是否命中 ask 規則。
    pub(super) fn skill_asks_by_rule(&self, tool_args: &Value) -> bool {
        let tool = self.tools.get(SKILL_TOOL_NAME).and_then(|t| t.as_any().downcast_ref::<SkillTool>());
        tool.and_then(|t| t.resolve_call(tool_args).ok()).is_some_and(|call| {
            let names = call.skill.other_names();
            let target = SkillRuleTarget { name: &call.skill.name, invoked: &call.invoked, other_names: &names, args: &call.args };
            matches!(evaluate_input(&self.settings.permissions, &target, tool_args), RuleDecision::Ask(_))
        })
    }

    /// Auto 模式放行前的分類器判定（REQ-180）；明示 `--permission-prompts auto` 不走分類器（D-070）。
    pub(super) async fn classifier_permission(
        &self,
        prompts: PermissionPrompts,
        interactive: bool,
        tool_name: &str,
        tool_args: &Value,
    ) -> ToolPermission {
        // FR-180-02：未指定時用本 loop 實際使用的主模型（含 --model），不可只看 settings。
        let model = crate::classifier::resolve_model(&self.primary_model_name());
        // D-119：最近最多 5 則使用者訊息（資料非指令）與生效的 autoMode 規則。
        let recent_context = self.recent_user_context();
        let classify = crate::classifier::classifier_gate(
            &self.settings,
            &model,
            tool_name,
            tool_args,
            &self.session_id,
            interactive,
            &recent_context,
            &self.settings.auto_mode,
        );
        auto_gate::gate(prompts, interactive, classify).await
    }

    /// 工具結果的文字。`Skill` 為純文字並暫存後續內容；`StructuredOutput` 與 `AskUserQuestion` 為純文字；其他工具為 JSON。
    /// `Agent` 工具結果用掃描後純文字並加 `[Subagent hand-back]` 框架（REQ-404 FR-404-03），供模型訊息與會話紀錄；
    /// 畫面顯示由呼叫端（`tool_call.rs`）另行用原 JSON 呈現。
    pub(super) fn tool_result_text(&mut self, tool_name: &str, result: Value) -> String {
        if tool_name == structured_output::STRUCTURED_OUTPUT_TOOL_NAME {
            return structured_output::result_text(&result);
        }
        if let (ask_user_question::NAME, Value::String(text)) = (tool_name, &result) {
            return text.clone();
        }
        if tool_name == "Agent" {
            if let Some(output) = result.get("output").and_then(Value::as_str) {
                let agent_id = result
                    .get("subagent_id")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let scanned = crate::subagent::output_scan::scan(output);
                let mut out = crate::subagent::output_scan::frame(&scanned.text, agent_id);
                if let Some(note) = result.get("harness_note").and_then(Value::as_str) {
                    out.push('\n');
                    out.push_str(note);
                }
                let status = result.get("status").and_then(Value::as_str).unwrap_or("completed");
                out.push('\n');
                out.push_str(&format!("status: {status}"));
                return out;
            }
            return result.to_string();
        }
        if tool_name != SKILL_TOOL_NAME {
            return result.to_string();
        }
        if let Some(launch) = skill::launch_from_result(&result) {
            let text = skill::launch_text(&launch.name);
            if let Some(recorder) = &self.history_recorder {
                recorder.skill_loaded(launch.clone()); // 送出前被中斷時由收尾寫入（D-217）
            }
            self.skill_launches.push(launch);
            return text;
        }
        result.get("error").and_then(Value::as_str).map_or_else(|| result.to_string(), str::to_string)
    }

    /// 組下一個請求；先送出暫存的技能內容。
    pub(super) fn next_request(&mut self, messages: &mut Vec<Generation>) -> String {
        self.auto_turn.main_request_sent(); // REQ-310 裁決 8：主請求計數
        self.refresh_system_message(messages); // MCP instructions of servers connected since the last request
        self.push_skill_contents(messages);
        self.format_messages_for_openai(messages)
    }

    /// 送出暫存的技能內容並寫入會話紀錄；hook 在這一批之後結束回合時也要呼叫，否則內容會遺失。
    pub(super) fn push_skill_contents(&mut self, messages: &mut Vec<Generation>) {
        for launch in std::mem::take(&mut self.skill_launches) {
            let text = follow_up(&launch, messages);
            self.record_history(HistoryEntry::Injected { text: text.clone() });
            messages.push(Generation { thinking: Vec::new(), usage: None, text, tool_calls: Vec::new() });
        }
        if let Some(recorder) = &self.history_recorder {
            recorder.skills_sent();
        }
    }
}

/// 全文仍在本次請求的對話中時只提醒；經壓縮、截斷而消失時重送全文（FR-291-12）。
fn follow_up(launch: &SkillLaunch, messages: &[Generation]) -> String {
    if messages.iter().any(|m| m.tool_calls.is_empty() && m.text == launch.content) {
        skill::already_loaded(&launch.name, &launch.args)
    } else {
        launch.content.clone()
    }
}

#[cfg(test)]
mod tests;
