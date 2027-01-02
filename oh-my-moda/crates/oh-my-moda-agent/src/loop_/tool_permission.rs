//! 工具呼叫的權限閘門（SA-153）。

use super::loop_guard::LoopGuard;
use super::plan_gate::PlanWrite;
use super::{
    accepted_program_gate, d009_manual_reason, file_gate, pre_tool_hook, prompt_answer, protected_paths, rule_decision,
    safety_gate, unsandboxed_gate, AgenticLoop,
};
use crate::denials::Source;
use crate::tool::file_access::FileTarget;
use crate::tool::Loss;
use crate::tool::sandbox::unsandboxed;
use crate::approval_prompt::dialog::Offers;
use oh_my_moda_config::permission::ToolClass;
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::Settings;
use std::path::PathBuf;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use oh_my_moda_model::traits::ToolCall;
use serde_json::Value;
use std::io::IsTerminal;

/// 一次呼叫的判定輸入（SA-355 c-2a）：閘門與「不再詢問」的效果檢查共用同一份。
pub(super) struct GateCtx<'a> {
    pub tool_name: &'a str,
    /// 閘門使用的參數（檔案工具已換成正規化路徑）。
    pub tool_args: Value,
    pub target: Option<&'a FileTarget>,
    pub hook: &'a pre_tool_hook::HookGate,
    /// 主要參數：檔案路徑、Bash 命令或 WebFetch 網址。
    pub arg: Option<String>,
    pub mapped: String,
    pub shown: String,
    pub cwd: PathBuf,
    pub home: Option<PathBuf>,
}

impl<'a> GateCtx<'a> {
    pub(super) fn new(tool_name: &'a str, tool_args: &Value, target: Option<&'a FileTarget>, hook: &'a pre_tool_hook::HookGate) -> Self {
        let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
        let arg = target.map(|t| t.raw().to_string()).or_else(|| file_gate::bash_command(tool_name, tool_args)).or_else(|| file_gate::webfetch_url(tool_name, tool_args));
        let gate_args = target.map_or_else(|| tool_args.clone(), |t| t.gate_args(tool_args));
        let shown = arg.as_deref().map_or_else(|| mapped.clone(), |a| format!("{mapped}({a})"));
        let cwd = crate::exec_cwd::current().unwrap_or_else(|_| PathBuf::from("."));
        let home = std::env::var_os("HOME").map(PathBuf::from);
        Self { tool_name, tool_args: gate_args, target, hook, arg, mapped, shown, cwd, home }
    }
}

/// [`AgenticLoop::gate_sync`] 的結果：已決定，或需要權限分類器（附提示模式與是否互動）。
pub(super) enum SyncOutcome {
    Ready(ToolPermission),
    Classify(PermissionPrompts, bool),
}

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
    /// 需要互動詢問；字串為原因（附工具描述），第 2 項由閘門依效果檢查算出（SA-355 c-2a）。
    NeedsPrompt(String, Offers),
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
    /// 權限閘門（SA-153）：評估規則＋模式矩陣；deny 於所有模式生效；fail_closed 鉗制放行。
    /// `target` 是本次呼叫已正規化的檔案（D-148），放行後工具以同一個路徑執行；`hook` 是 PreToolUse hook 的決策。
    pub(super) async fn gate_target(&self, tool_name: &str, tool_args: &Value, target: Option<&FileTarget>, hook: &pre_tool_hook::HookGate) -> ToolPermission {
        if tool_name == crate::tool::skill::SKILL_TOOL_NAME { return self.skill_permission(tool_args, hook).await; }
        // 本次會話的「不再詢問」規則併入 allow（SA-355 c-2a）；每次判定都讀取目前的內容。
        let applied = self.session_rules.applied_to(&self.settings);
        let settings: &Settings = applied.as_ref().unwrap_or(&self.settings);
        let ctx = GateCtx::new(tool_name, tool_args, target, hook);
        // Bash 前置拒絕：denyRead 軟檢查、sandbox 可用性與網路、系統破壞指令（SA-305：見 safety_gate::bash_pre_deny_checks）。
        if let Some(deny) = safety_gate::bash_pre_deny_checks(tool_name, &ctx.tool_args, settings, &ctx.cwd, ctx.home.as_deref()) {
            return deny;
        }
        let (mode, prompts) = oh_my_moda_config::permission_gate::apply_gate(self.plan_mode.get(), settings.permissions.prompts, &settings.disable_bypass_gate, &settings.disable_auto_gate); // REQ-173: gate before decide()
        match self.gate_sync(&ctx, settings, mode, prompts) {
            // FR-073-20：沙箱外執行不提供「不再詢問」。
            SyncOutcome::Ready(permission @ ToolPermission::NeedsPrompt(..)) if unsandboxed::requested(tool_name, tool_args) => permission,
            SyncOutcome::Ready(ToolPermission::NeedsPrompt(reason, _)) => {
                let offers = self.offers_for(&ctx, settings, mode, prompts);
                ToolPermission::NeedsPrompt(reason, offers)
            }
            SyncOutcome::Ready(permission) => permission,
            SyncOutcome::Classify(prompts, interactive) => self.classifier_permission(prompts, interactive, tool_name, &ctx.tool_args).await,
        }
    }

    /// 不含分類器與使用者詢問的同步判定（SA-355 c-2a：gate_target 與「不再詢問」的效果檢查共用）。
    /// 回傳 [`SyncOutcome::Classify`] 表示還需要權限分類器（auto 模式）。
    pub(super) fn gate_sync(&self, ctx: &GateCtx, settings: &Settings, mode: PermissionMode, prompts: PermissionPrompts) -> SyncOutcome {
        let outcome = self.gate_rules(ctx, settings, mode, prompts);
        self.apply_read_block(ctx, settings, mode, prompts, outcome)
    }

    /// 規則、模式與 hook 的判定；讀取封鎖由 [`Self::gate_sync`] 另外套用（SA-437）。
    fn gate_rules(&self, ctx: &GateCtx, settings: &Settings, mode: PermissionMode, prompts: PermissionPrompts) -> SyncOutcome {
        let (tool_name, tool_args, target, hook) = (ctx.tool_name, &ctx.tool_args, ctx.target, ctx.hook);
        let requested = unsandboxed::requested(tool_name, tool_args);
        // FR-289-05 b：auto 模式先移除過寬的 allow 規則再判定，不能等命中後才檢查。
        let narrowed = if mode == PermissionMode::Auto { oh_my_moda_config::permission::auto_rules::without_broad_rules(settings) } else { None };
        let settings = narrowed.as_ref().unwrap_or(settings);
        // SA-354（FR-073-20）：要求沙箱外執行時，過寬的 allow 規則不算數；規則以 Manual 判定，acceptEdits 不得放行檔案指令。
        // 最後的決定仍用實際的 `mode`。
        let outside = if requested { unsandboxed_gate::without_broad_rules(settings) } else { None };
        let settings = outside.as_ref().unwrap_or(settings);
        let rule_mode = if requested { PermissionMode::Manual } else { mode };
        let arg = ctx.arg.as_deref();
        let rule = accepted_program_gate::apply(
            tool_name,
            tool_args,
            &ctx.cwd,
            rule_decision::evaluate(tool_name, tool_args, settings, self.tools.get(tool_name), rule_mode, arg, target),
        );
        let rule = if requested { unsandboxed_gate::restrict(rule, settings) } else { rule };
        let class = self.classify_for(mode, tool_name, tool_args, &ctx.cwd, ctx.home.as_deref(), hook.loss.as_ref());
        let class = if requested { unsandboxed_gate::class(class) } else { class };
        // FR-189-13 `auto` 欄（REGRESS-37f7cf48f Q3）：7e、7f 一律詢問本機使用者，不經分類器；deny 規則仍先於此判定。
        let auto_ask = if matches!(mode, PermissionMode::Auto) { self.tools.get(tool_name).and_then(|t| t.auto_ask(tool_args)) } else { None };
        // `--permission-prompts auto` 不能代替使用者核准，auto 模式也不能因此略過分類器。
        let always_ask = matches!(class, ToolClass::AlwaysAsk(_));
        let prompts = if always_ask && prompts == PermissionPrompts::Auto { PermissionPrompts::User } else { prompts };
        let interactive = std::io::stdin().is_terminal();
        let answerable = prompt_answer::decide_interactive(settings, interactive);
        // `decide_with_hook` 的 interactive 傳 `answerable || asks_hook`：有 PermissionRequest hook 時，
        // 即使 `-p` 也讓 ask 規則走進詢問分支，由 `ask_permission` 與 hook 並行（SA-346）。
        // `hook.ask_permission` 仍用原本的 `answerable`（裁決 5）。
        let hook_interactive = answerable || self.asks_hook(tool_name, hook.vote);
        // REQ-172：working-directory 圍欄（deny 同層，先於 allow / mode 放行；bypassPermissions 亦不放行，與 deny 規則並列的硬性邊界）。
        if let Some(reason) = self.hard_denial(tool_name, tool_args, target, mode).or_else(|| hook.worktree_denial(tool_name, tool_args, settings)) {
            return SyncOutcome::Ready(ToolPermission::Deny(reason));
        }
        // D-314：plan 模式不執行寫入類工具；先於 allow 規則與詢問，命中 deny 規則時照 deny 處理。
        // 受保護路徑與關鍵路徑（D-135 / D-136）不由 plan_denial 攔截，而是交給
        // protected::decision 處理：Plan 與 BypassPermissions 皆詢問（互動可核准），-p 則拒絕。
        let plan = matches!(mode, PermissionMode::Plan) && !matches!(rule, RuleDecision::Deny(_));
        let plan_guarded = matches!(class, ToolClass::Guarded { .. });
        // REQ-197-02：scratchpad 內路徑免權限提示，plan 模式也可寫入（deny 規則仍優先）；它被換成指向受保護路徑的連結時，plan 模式不豁免。
        let in_scratchpad = crate::scratchpad::exempts_permission(self.scratchpad_dir.as_deref(), &rule, tool_name, tool_args, &ctx.cwd);
        let plan_exempt = in_scratchpad && !protected_paths::overrides_scratchpad(PermissionMode::Manual, &class);
        // D-384：`-p` 與遠端的寫檔連受保護路徑也拒絕；有本機使用者時改為詢問。
        let plan_write = if plan { self.plan_write(tool_name, target, prompts) } else { PlanWrite::Other };
        let denies = plan && !plan_exempt && match plan_write {
            PlanWrite::Ask => false,
            PlanWrite::Refuse => true,
            PlanWrite::Other => !plan_guarded,
        };
        if let Some(reason) = denies.then(|| self.plan_denial(tool_name, target)).flatten() {
            return SyncOutcome::Ready(ToolPermission::Deny(reason));
        }
        // SA-314：本會話存檔的工具輸出可讀。
        let own_file = (in_scratchpad && !protected_paths::overrides_scratchpad(mode, &class))
            || crate::tool::output_limit::exempts_permission(&rule, tool_name, tool_args, &ctx.cwd);
        let own_file = own_file || (plan && !self.is_subagent && !is_readonly_tool(tool_name) && target.is_some_and(|t| self.is_own_plan_file(t)));
        let permission = match oh_my_moda_config::permission::decide_with_hook(
            mode,
            prompts,
            hook_interactive,
            class,
            &rule,
            hook.vote,
            settings.permissions_fail_closed,
            settings.fail_closed_source.as_deref(),
            &ctx.shown,
        ) {
            oh_my_moda_config::permission::Decision::Deny { reason } => rule_decision::noted(ToolPermission::Deny(rule_decision::explained_call(reason, settings, &rule, target, file_gate::bash_command(tool_name, tool_args))), &rule, tool_name, arg, settings, rule_mode),
            // 先於 own_file：scratchpad 與存檔的工具輸出也要詢問（FR-004-08）。
            oh_my_moda_config::permission::Decision::HookAsk => hook.ask_permission(settings, prompts, answerable),
            _ if auto_ask.is_some() => auto_ask.map_or(ToolPermission::Deny(String::new()), ToolPermission::AutoAsk),
            _ if own_file => ToolPermission::Allow,
            // D-384：plan 模式的寫檔，allow 規則與 hook allow 不能代替使用者。
            oh_my_moda_config::permission::Decision::HookAllow | oh_my_moda_config::permission::Decision::Allow if plan_write == PlanWrite::Ask => d009_manual_reason::on_prompt_permission(mode, prompts, settings.permissions.deny_instead_of_prompting, &ctx.mapped, "Plan mode: write operations require approval before execution"),
            oh_my_moda_config::permission::Decision::HookAllow | oh_my_moda_config::permission::Decision::ReadOnlyAllow | oh_my_moda_config::permission::Decision::Allow => ToolPermission::Allow,
            // worktree 工具在 `auto_ask` 沒有要求時直接執行（FR-189-13 `auto` 欄、AC-189-33）。
            oh_my_moda_config::permission::Decision::Classifier if crate::tool::worktree_access::is_switch_tool(tool_name) => ToolPermission::Allow,
            // auto 模式：放行前經權限分類器（REQ-180）；明示 --permission-prompts auto 不走分類器（D-070）。
            oh_my_moda_config::permission::Decision::Classifier => return SyncOutcome::Classify(prompts, interactive),
            oh_my_moda_config::permission::Decision::Prompt { mut reason } => {
                reason += &oh_my_moda_config::path_rules::advice::ask_origin(&rule);
                rule_decision::noted(d009_manual_reason::on_prompt_permission(mode, prompts, settings.permissions.deny_instead_of_prompting, &ctx.mapped, &reason), &rule, tool_name, arg, settings, rule_mode)
            }
        };
        SyncOutcome::Ready(if requested { unsandboxed_gate::labelled(permission) } else { permission })
    }
    /// 拒絕一次呼叫：記入進度摘要、顯示、回傳 (tool_result, is_error)。
    /// `source` 是拒絕來源，會記入 `session_rules.denials` 並送事件。
    pub(super) fn refuse(&mut self, call: &ToolCall, source: Source, outcome: &str, msg: String, guard: &mut LoopGuard, tool_results: &mut Vec<String>, show: bool) -> (String, bool) {
        self.report_denial(source, call, &msg);
        guard.record(&call.name, &call.args, outcome);
        if self.render_tool_events {
            crate::tool_render::render_refusal(&msg, show);
        }
        tool_results.push(msg.clone());
        (msg, true)
    }
}

#[cfg(all(test, unix))]
pub(super) mod tests;

