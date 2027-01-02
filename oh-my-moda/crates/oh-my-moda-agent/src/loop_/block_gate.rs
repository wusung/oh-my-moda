//! REQ-172：working-directory 圍欄與工具執行的銜接。

use super::tool_permission::{GateCtx, SyncOutcome, ToolPermission};
use super::{file_gate, unsandboxed_gate, AgenticLoop};
use crate::tool::sandbox::{consent::Consent, unsandboxed};
use crate::tool::{memory_dir, output_limit, read_fence, sandbox};
use oh_my_moda_config::bash_script::ShellKind;
use oh_my_moda_config::block::{self, BlockContext};
use oh_my_moda_config::permission::read_block;
use oh_my_moda_config::permission_gate::apply_gate;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use serde_json::Value;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 沙箱網路應使用的實際權限模式（SA-336 C）。
/// plan 模式且會話底層為 bypassPermissions 且 bypass 閘門未關閉時，直接連線（與 bypassPermissions 相同）；
/// 否則套用 disableBypassPermissionsMode／disableAutoMode 後的模式（與 tool_permission.rs 相同）。
pub(super) fn network_mode(plan_mode: PermissionMode, settings: &Settings) -> PermissionMode {
    if plan_mode == PermissionMode::Plan
        && settings.permissions.mode == PermissionMode::BypassPermissions
        && !settings.disable_bypass_gate.enabled
    {
        return PermissionMode::BypassPermissions;
    }
    let (gated, _prompts) = apply_gate(
        plan_mode,
        settings.permissions.prompts,
        &settings.disable_bypass_gate,
        &settings.disable_auto_gate,
    );
    gated
}

impl AgenticLoop {
    fn with_block_context<T>(&self, tool_name: &str, f: impl FnOnce(&BlockContext) -> T) -> T {
        let cwd = crate::exec_cwd::current().unwrap_or_else(|_| PathBuf::from("."));
        let home_opt = std::env::var_os("HOME").map(PathBuf::from);
        let home = home_opt.as_deref().unwrap_or(Path::new(""));
        let memory_dir = memory_dir::resolve_memory_dir(&cwd, home, None);
        let tool_results = output_limit::readable_root(tool_name, &cwd);
        f(&BlockContext {
            cwd: &cwd,
            home: Some(home),
            memory_dir: memory_dir.as_deref(),
            scratchpad: self.scratchpad_dir.as_deref(),
            tool_results: tool_results.as_deref(),
        })
    }

    /// 讀取的圍欄；沒有限制時為 `None`。
    pub(super) fn read_fence(&self) -> Option<block::Fence> {
        self.with_block_context("read", block::read_fence)
    }

    /// SA-437：讀取封鎖下不能直接執行的 Bash 命令改為詢問（沒有「不再詢問」），不能問時拒絕。
    /// allow 規則、模式、PreToolUse 的 `allow` 與分類器都不能放行；deny 與 hook 的詢問不變。
    pub(super) fn apply_read_block(
        &self,
        ctx: &GateCtx,
        settings: &Settings,
        mode: PermissionMode,
        prompts: PermissionPrompts,
        outcome: SyncOutcome,
    ) -> SyncOutcome {
        match self.shell_read_block(ctx) {
            Some(why) => require_ask(ctx, settings, mode, prompts, outcome, &why),
            None => outcome,
        }
    }

    /// 這次 Bash 呼叫依讀取封鎖需要詢問的原因；沙箱啟用時照樣檢查。
    fn shell_read_block(&self, ctx: &GateCtx) -> Option<read_block::Why> {
        if !block::shell_reads_blocked() {
            return None;
        }
        let command = file_gate::bash_command(ctx.tool_name, &ctx.tool_args)?;
        let fence = self.read_fence()?;
        let inside = |path: &Path| fence.allows(path);
        // `~` 可能以行程的 HOME 或命令自己的 HOME 展開，兩者都判斷。
        let homes = [ctx.home.clone(), oh_my_moda_config::settings_env::command_home()];
        homes.iter().find_map(|home| read_block::judge(ShellKind::default(), &command, &ctx.cwd, home.as_deref(), &inside))
    }

    /// 圍欄拒絕時回傳訊息；與權限模式、allow 規則無關。
    pub(super) fn block_denial(&self, tool_name: &str, args: &Value) -> Option<String> {
        self.with_block_context(tool_name, |ctx| block::block_decision(tool_name, args, ctx))
    }

    /// 在圍欄內執行 `call`（工具的執行）。參數可能已被權限提示工具或全域參數改寫，所以以最終參數再判斷一次。
    pub(super) async fn invoke_fenced(
        &self,
        tool_name: &str,
        args: &Value,
        call: impl Future<Output = anyhow::Result<Value>>,
    ) -> anyhow::Result<Value> {
        if let Some(reason) = self.block_denial(tool_name, args) {
            anyhow::bail!(reason);
        }
        let fence = self.with_block_context(tool_name, block::read_fence);
        let mode = self.current_network_mode();
        // REQ-073：所有 loop 的工具都由此執行，沙箱設定在這裡帶入。
        // SA-336 D：auto 模式的 Bash 連到未列入的主機時，由分類器判斷。
        let judged = mode == PermissionMode::Auto && tool_name == "bash" && self.settings.sandbox.enabled;
        let judge = judged.then(|| Arc::new(self.network_judge()));
        // 放在堆上：子代理的工具在這裡巢狀執行，狀態不內嵌才不會用盡堆疊。
        Box::pin(sandbox::scope(Arc::clone(&self.settings), mode, judge, self.network_consent(tool_name), read_fence::scope(fence, call))).await
    }

    /// 套用 disableBypassPermissionsMode／disableAutoMode 後的實際模式（與 tool_permission.rs 相同）。
    /// 獨立成同步函式：套用後的 `Settings` 很大，不可留在工具執行期間的 async 狀態裡。
    fn current_network_mode(&self) -> PermissionMode {
        let applied = self.session_rules.applied_to(&self.settings);
        network_mode(self.plan_mode.get(), applied.as_ref().unwrap_or(&self.settings))
    }

    /// 使用者對沙箱網路的同意，以及能否在回合結束後詢問（SA-336 批次 2b）。
    /// 子代理、`-p`、`--permission-prompts none` 不詢問；沒有互動介面的迴圈（遠端會話）沒有啟用詢問。
    fn network_consent(&self, tool_name: &str) -> Consent {
        if tool_name != "bash" || !self.settings.sandbox.enabled {
            return Consent::default();
        }
        let perms = &self.settings.permissions;
        let can_ask = !self.is_subagent && !perms.headless && perms.prompts != PermissionPrompts::Deny;
        let ticket = self.session_rules.asks.ticket().filter(|_| can_ask);
        Consent { granted: self.session_rules.network_domains(), ticket }
    }

    fn network_judge(&self) -> sandbox::judge::Context {
        sandbox::judge::Context {
            settings: Arc::clone(&self.settings),
            model: crate::classifier::resolve_model(&self.primary_model_name()),
            session_id: self.session_id.clone(),
            recent_user_messages: self.recent_user_context(),
        }
    }
}

/// 把判定改為「須詢問」。原本就要詢問時保留原因（例如關鍵刪除的警告），讀取封鎖的原因附在後面。
fn require_ask(
    ctx: &GateCtx,
    settings: &Settings,
    mode: PermissionMode,
    prompts: PermissionPrompts,
    outcome: SyncOutcome,
    why: &read_block::Why,
) -> SyncOutcome {
    // HookAsk / AutoAsk 保留原決策；Deny 規則已有自己的訊息，不附 KEY；NeedsPrompt（如 plan 模式）
    // 與 ClassifierFailed 需附上讀取封鎖的 KEY，否則 plan mode 先行的詢問會蓋掉 read block 的原因，
    // 且 auto 不得代答。
    let (earlier, deny_keeps) = match outcome {
        SyncOutcome::Ready(ToolPermission::HookAsk(_) | ToolPermission::AutoAsk(_)) => return outcome,
        SyncOutcome::Ready(ToolPermission::Deny(reason)) => (Some(reason), true),
        SyncOutcome::Ready(ToolPermission::NeedsPrompt(reason, _) | ToolPermission::ClassifierFailed(reason)) => (Some(reason), false),
        SyncOutcome::Ready(ToolPermission::Allow) | SyncOutcome::Classify(..) => (None, false),
    };
    // 原本的原因已含沙箱外執行的標示，不重複加
    let label = earlier.is_none() && unsandboxed::requested(ctx.tool_name, &ctx.tool_args);
    let reason = if deny_keeps {
        earlier.unwrap_or_else(|| why.to_string())
    } else {
        match earlier {
            Some(earlier) => format!("{earlier}; {why}"),
            None => why.to_string(),
        }
    };
    // plan 模式下頭端（headless / `-p`）不能互動詢問，read block 的詢問即直接拒絕，
    // 訊息保留讀取封鎖原因（KEY），不可交給 auto 分類器代答。
    let never_asks = mode == PermissionMode::DontAsk
        || prompts == PermissionPrompts::Deny
        || (settings.permissions.headless && mode == PermissionMode::Plan);
    let is_deny = never_asks || settings.permissions.deny_instead_of_prompting;
    let permission = if is_deny {
        ToolPermission::Deny(reason)
    } else {
        ToolPermission::NeedsPrompt(reason, Default::default())
    };
    SyncOutcome::Ready(if label { unsandboxed_gate::labelled(permission) } else { permission })
}

#[cfg(test)]
mod ask_tests;
#[cfg(test)]
mod tests;
