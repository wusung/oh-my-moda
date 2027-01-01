//! REQ-172：working-directory 圍欄與工具執行的銜接。
use super::AgenticLoop;
use crate::tool::sandbox::consent::Consent;
use crate::tool::{memory_dir, output_limit, read_fence, sandbox};
use oh_my_moda_config::block::{self, BlockContext};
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
            home: home.as_deref(),
            memory_dir: memory_dir.as_deref(),
            scratchpad: self.scratchpad_dir.as_deref(),
            tool_results: tool_results.as_deref(),
        })
    }

    /// 讀取的圍欄；沒有限制時為 `None`。
    pub(super) fn read_fence(&self) -> Option<block::Fence> {
        self.with_block_context("read", block::read_fence)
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

#[cfg(test)]
mod ask_tests;
#[cfg(test)]
mod tests;
