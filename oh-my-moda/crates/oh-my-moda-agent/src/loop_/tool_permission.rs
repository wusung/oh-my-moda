//! 工具呼叫的權限閘門（SA-153）。

use super::loop_guard::LoopGuard;
use super::{
    accepted_program_gate, d009_manual_reason, file_gate, pre_tool_hook, prompt_answer, protected_paths, rule_decision,
    safety_gate, AgenticLoop,
};
use crate::tool::file_access::FileTarget;
use crate::tool::Loss;
use oh_my_moda_config::permission::ToolClass;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use oh_my_moda_model::traits::ToolCall;
use serde_json::Value;
use std::io::IsTerminal;

/// Check if we should show permission notifications (NOT in auto/accept/dontAsk mode).
pub(super) fn should_show_permission_notification(mode: &PermissionMode, prompts: &PermissionPrompts) -> bool {
    matches!(mode, PermissionMode::Manual) ||
    matches!(mode, PermissionMode::AcceptEdits) ||
    matches!(mode, PermissionMode::Plan) ||
    matches!(mode, PermissionMode::BypassPermissions) ||
    (matches!(prompts, PermissionPrompts::User) && !matches!(mode, PermissionMode::DontAsk))
}
pub(super) fn is_readonly_tool(tool_name: &str) -> bool {
    match tool_name {
        "read" => true,
        "webfetch" => true,
        "glob" => true,
        "grep" | "Skill" => true,
        _ => oh_my_moda_config::permission::is_plan_mode_tool(tool_name), // FR-203-03：plan 控制工具不受 plan 短路
    }
}
/// 權限閘門結果（SA-153）。
#[derive(Debug)]
pub(super) enum ToolPermission {
    /// 放行（含 BypassPermissions / Auto / allow 規則命中等）。
    Allow,
    /// 拒絕；字串為完整錯誤訊息（供 tool_result 回饋模型）。
    Deny(String),
    /// 需要互動詢問；字串為原因（附工具描述）。
    NeedsPrompt(String),
    /// `auto` 模式下必須由本機使用者核准（[`crate::tool::Tool::auto_ask`]）：不送分類器，`-p` 拒絕；內容是使用者要核准的損失。
    AutoAsk(Loss),
    /// 分類器失敗（fail-closed）：互動時強制詢問、非互動時拒絕（FR-180-05）。
    ClassifierFailed(String),
    /// PreToolUse hook 要求詢問，且有人能回答（D-196）。
    HookAsk(pre_tool_hook::HookAsk),
}

impl AgenticLoop {
    /// 沒有 hook 決策時的 [`Self::gate_target`]。
    #[cfg(test)]
    pub(super) async fn permission_gate(&self, tool_name: &str, tool_args: &Value) -> ToolPermission {
        let mut hook = pre_tool_hook::HookGate::default();
        hook.loss = self.tools.get(tool_name).and_then(|t| t.loss(tool_args));
        self.gate_target(tool_name, tool_args, self.file_target(tool_name, tool_args).as_ref(), &hook).await
    }
    /// plan 模式不執行的工具：不是唯讀，而且需要權限。免權限工具會造成損失的呼叫由權限閘門詢問（D-095）。
    pub(super) fn skipped_in_plan_mode(&self, tool_name: &str) -> bool {
        self.plan_mode.get() == PermissionMode::Plan
            && !is_readonly_tool(tool_name)
            && self.tools.get(tool_name).is_some_and(|t| t.requires_permission())
    }
    /// 權限閘門（SA-153）：評估規則＋模式矩陣；deny 於所有模式生效；fail_closed 鉗制放行。
    /// `target` 是本次呼叫已正規化的檔案（D-148），放行後工具以同一個路徑執行；`hook` 是 PreToolUse hook 的決策。
    pub(super) async fn gate_target(&self, tool_name: &str, tool_args: &Value, target: Option<&FileTarget>, hook: &pre_tool_hook::HookGate) -> ToolPermission {
        if tool_name == crate::tool::skill::SKILL_TOOL_NAME { return self.skill_permission(tool_args, hook).await; }
        let settings = &self.settings;
        let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
        // WebFetch 的主參數是網址；WebFetch(domain:…) 規則以它的主機比對（SA-355 c-2a）。
        let arg = target.map(|t| t.raw().to_string()).or_else(|| file_gate::bash_command(tool_name, tool_args)).or_else(|| webfetch_url(tool_name, tool_args));
        let gate_args = target.map_or_else(|| tool_args.clone(), |t| t.gate_args(tool_args)); let tool_args = &gate_args;
        let shown = arg.as_deref().map_or_else(|| mapped.clone(), |a| format!("{mapped}({a})"));
        let cwd = crate::exec_cwd::current().unwrap_or_else(|_| std::path::PathBuf::from(".")); let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        // Bash 前置拒絕：denyRead 軟檢查、sandbox 可用性與網路、系統破壞指令（SA-305：見 safety_gate::bash_pre_deny_checks）。
        if let Some(deny) = safety_gate::bash_pre_deny_checks(tool_name, tool_args, settings, &cwd, home.as_deref()) {
            return deny;
        }
        let (mode, prompts) = oh_my_moda_config::permission_gate::apply_gate(self.plan_mode.get(), settings.permissions.prompts, &settings.disable_bypass_gate, &settings.disable_auto_gate); // REQ-173: gate before decide()
        let rule = accepted_program_gate::apply(
            tool_name,
            tool_args,
            &cwd,
            rule_decision::evaluate(tool_name, tool_args, settings, self.tools.get(tool_name), mode, arg.as_deref(), target),
        );
        let class = self.classify(tool_name, tool_args, &cwd, home.as_deref(), hook.loss.as_ref());
        // FR-189-13 `auto` 欄（REGRESS-37f7cf48f Q3）：7e、7f 一律詢問本機使用者，不經分類器；deny 規則仍先於此判定。
        let auto_ask = if matches!(mode, PermissionMode::Auto) { self.tools.get(tool_name).and_then(|t| t.auto_ask(tool_args)) } else { None };
        // `--permission-prompts auto` 不能代替使用者核准，auto 模式也不能因此略過分類器。
        let always_ask = matches!(class, ToolClass::AlwaysAsk(_));
        let prompts = if always_ask && prompts == PermissionPrompts::Auto { PermissionPrompts::User } else { prompts };
        let interactive = std::io::stdin().is_terminal();
        let answerable = prompt_answer::decide_interactive(settings, interactive);
        // REQ-172：working-directory 圍欄（deny 同層，先於 allow / mode 放行；bypassPermissions 亦不放行，與 deny 規則並列的硬性邊界）。
        if let Some(reason) = self.hard_denial(tool_name, tool_args, target, mode).or_else(|| hook.worktree_denial(tool_name, tool_args, settings)) {
            return ToolPermission::Deny(reason);
        }
        // REQ-197-02：scratchpad 內路徑免權限提示（deny 規則仍優先）；SA-314：本會話存檔的工具輸出可讀。
        let own_file = (crate::scratchpad::exempts_permission(self.scratchpad_dir.as_deref(), &rule, tool_name, tool_args, &cwd)
            && !protected_paths::overrides_scratchpad(mode, &class)) || crate::tool::output_limit::exempts_permission(&rule, tool_name, tool_args, &cwd);
        match oh_my_moda_config::permission::decide_with_hook(
            mode,
            prompts,
            answerable,
            class,
            &rule,
            hook.vote,
            settings.permissions_fail_closed,
            settings.fail_closed_source.as_deref(),
            &shown,
        ) {
            oh_my_moda_config::permission::Decision::Deny { reason } => rule_decision::noted(ToolPermission::Deny(rule_decision::explained_call(reason, settings, &rule, target, file_gate::bash_command(tool_name, tool_args))), &rule, tool_name, arg.as_deref(), settings, mode),
            // 先於 own_file：scratchpad 與存檔的工具輸出也要詢問（FR-004-08）。
            oh_my_moda_config::permission::Decision::HookAsk => hook.ask_permission(settings, prompts, answerable),
            _ if auto_ask.is_some() => auto_ask.map_or(ToolPermission::Deny(String::new()), ToolPermission::AutoAsk),
            _ if own_file => ToolPermission::Allow,
            oh_my_moda_config::permission::Decision::HookAllow | oh_my_moda_config::permission::Decision::ReadOnlyAllow => ToolPermission::Allow,
            oh_my_moda_config::permission::Decision::Allow => {
                // Auto mode：放行前經權限分類器（REQ-180）；明示 --permission-prompts auto 不走分類器（D-070）。
                // worktree 工具在 `auto_ask` 沒有要求時直接執行（FR-189-13 `auto` 欄、AC-189-33）。
                if matches!(mode, PermissionMode::Auto) && !crate::tool::worktree_access::is_switch_tool(tool_name) {
                    return self.classifier_permission(prompts, interactive, tool_name, tool_args).await;
                }
                ToolPermission::Allow
            }
            oh_my_moda_config::permission::Decision::Prompt { mut reason } => {
                reason += &oh_my_moda_config::path_rules::advice::ask_origin(&rule);
                rule_decision::noted(d009_manual_reason::on_prompt_permission(mode, prompts, settings.permissions.deny_instead_of_prompting, &mapped, &reason), &rule, tool_name, arg.as_deref(), settings, mode)
            }
        }
    }
    /// 拒絕一次呼叫：記入進度摘要、顯示、回傳 (tool_result, is_error)。
    pub(super) fn refuse(&self, call: &ToolCall, outcome: &str, msg: String, guard: &mut LoopGuard, tool_results: &mut Vec<String>, show: bool) -> (String, bool) {
        guard.record(&call.name, &call.args, outcome);
        if self.render_tool_events {
            crate::tool_render::render_refusal(&msg, show);
        }
        tool_results.push(msg.clone());
        (msg, true)
    }
}

#[cfg(all(test, unix))]
mod tests;

/// `webfetch` 的網址（主參數）；其他工具為 `None`。
fn webfetch_url(tool_name: &str, tool_args: &Value) -> Option<String> {
    tool_name.eq_ignore_ascii_case("webfetch").then(|| tool_args.get("url")?.as_str().map(str::to_string)).flatten()
}
