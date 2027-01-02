//! D-148：檔案工具的路徑只在判定端正規化一次，放行後以同一個路徑執行。

use super::{rule_decision, AgenticLoop};
use crate::tool::file_access::FileTarget;
use crate::tool::skill::SKILL_TOOL_NAME;
use crate::tool::{worktree_access, HiddenPaths, Loss, Tool};
use oh_my_moda_config::path_rules::{self, AccessKind, Roots};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::rm_guard;
use oh_my_moda_config::settings::PermissionMode;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

pub(super) fn cwd_and_home() -> (PathBuf, Option<PathBuf>) {
    (crate::exec_cwd::current().unwrap_or_else(|_| PathBuf::from(".")), std::env::var_os("HOME").map(PathBuf::from))
}

/// 路徑規則的起點。
pub(super) fn roots() -> Roots {
    let (cwd, home) = cwd_and_home();
    Roots::current(&cwd, home.as_deref())
}

/// Bash 規則比對的主要參數。
pub(super) fn bash_command(tool_name: &str, args: &Value) -> Option<String> {
    (tool_name == "bash").then(|| args.get("command").and_then(Value::as_str).map(str::to_string)).flatten()
}

/// `webfetch` 的網址（主參數）；其他工具為 `None`。SA-355 c-2a：`WebFetch(domain:…)` 規則以它的主機比對。
pub(super) fn webfetch_url(tool_name: &str, args: &Value) -> Option<String> {
    tool_name.eq_ignore_ascii_case("webfetch").then(|| args.get("url")?.as_str().map(str::to_string)).flatten()
}

/// 無法解析的路徑（SA-321），以及寫入 `rm` 的攔截程式（REQ-328 FR-328-14）。
fn fixed_denial(target: &FileTarget) -> Option<String> {
    path_rules::unresolvable(target.access().path).or_else(|| rm_denial(target))
}

/// 寫入 `rm` 的攔截程式（REQ-328 FR-328-14）。
fn rm_denial(target: &FileTarget) -> Option<String> {
    let access = target.access();
    rm_guard::write_denial(access.path).filter(|_| access.kind == AccessKind::Write)
}

impl AgenticLoop {
    /// 本次呼叫存取的檔案；不是檔案工具時為 `None`。
    pub(super) fn file_target(&self, tool_name: &str, args: &Value) -> Option<FileTarget> {
        let (cwd, home) = cwd_and_home();
        FileTarget::resolve(self.tools.get(tool_name)?.as_ref(), args, &cwd, home.as_deref())
    }

    /// 不受規則影響的拒絕：工作目錄圍欄（REQ-172）、寫入 `rm` 的攔截程式（REQ-328 FR-328-14，任何模式都拒絕），
    /// 以及無法解析的檔案路徑（SA-321）。
    /// 無法解析的路徑在會詢問的模式（Manual、Plan、Accept、AcceptEdits）回到一般詢問流程（REQ-153 FR-153-32、
    /// REQ-304 FR-304-02）；不詢問的模式（Auto、BypassPermissions、DontAsk）無法確認範圍，維持拒絕。
    pub(super) fn hard_denial(&self, tool_name: &str, args: &Value, target: Option<&FileTarget>, mode: PermissionMode) -> Option<String> {
        let asks = matches!(mode, PermissionMode::Manual | PermissionMode::Plan | PermissionMode::Accept | PermissionMode::AcceptEdits);
        self.block_denial(tool_name, args)
            .or_else(|| if asks { None } else { path_rules::unresolvable(target?.access().path) })
            .or_else(|| rm_denial(target?))
            .or_else(|| self.mcp_event_subscription_denial(tool_name, args, mode))
    }

    /// 以目前的檔案系統重驗：一律拒絕的路徑，或命中 deny 規則時回傳拒絕訊息。
    fn denied_now(&self, tool_name: &str, args: &Value, target: &FileTarget) -> Option<String> {
        if let Some(reason) = fixed_denial(target) {
            return Some(reason);
        }
        let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
        // deny 不受權限模式影響，`mode` 只影響 Bash
        let rule = rule_decision::evaluate(tool_name, args, &self.settings, None, PermissionMode::Manual, None, Some(target));
        let RuleDecision::Deny(text) = &rule else { return None };
        let reason = format!("permission denied by settings: {mapped}({}) 命中 deny 規則 \"{text}\"", target.raw());
        Some(rule_decision::explained(reason, &rule, Some(target)))
    }

    /// 核准之後、執行之前的檢查。`target` 是判定過的檔案；參數在核准時被改過（prompt tool 的
    /// `updatedInput`、全域參數）時重新解析。檔案工具一律重驗 deny：等待核准期間檔案可能被換成連結。
    /// 核准工具改寫的 Bash 命令不重驗，照 CC（D-222）。
    /// PreToolUse hook 在判定之前已執行，這裡不重跑（D-196）。
    /// 回傳要執行的檔案，或給模型的拒絕訊息。
    pub(super) fn check_before_run(
        &self,
        tool_name: &str,
        judged_args: &Value,
        args: &Value,
        target: Option<FileTarget>,
    ) -> Result<Option<FileTarget>, String> {
        let target = if args == judged_args { target } else { self.file_target(tool_name, args) };
        let args = target.as_ref().map_or_else(|| args.clone(), |t| t.gate_args(args));
        if let Some(msg) = target.as_ref().and_then(|t| self.denied_now(tool_name, &args, t)) {
            return Err(msg);
        }
        // SA-440：寫入前重解析比對；目標被換成連結或 inode 改變（含 hard link 換檔）、父目錄
        // 被換成連結，則拒絕；路徑本身是連結且連結目標在工作目錄外者亦拒絕
        //（一般工具錯誤；不在核准點另加檢查）。
        if matches!(tool_name, "write" | "edit" | "NotebookEdit") {
            if let Some(t) = &target {
                if let Err(refusal) = oh_my_moda_config::file_update::pinned::pinned_check(
                    &self.pinned,
                    t.raw(),
                    t.path(),
                    &roots(),
                ) {
                    return Err(format!("refusing to write {}: {refusal}", t.raw()));
                }
            }
        }
        // worktree 寫入隔離（REQ-189 FR-189-22、23）：判定時檢查過，等待核准期間路徑可能被換成連結。
        match worktree_access::deny_message(tool_name, &args, &self.settings) {
            Some(msg) => Err(msg),
            None => Ok(target),
        }
    }

    /// 執行工具；檔案工具以判定過的路徑開檔，搜尋與列出略過 deny `Read(路徑)` 的檔案與工作目錄圍欄外的檔案。
    /// `approved` 是核准時的損失（D-249）。
    pub(super) async fn run_tool(
        &self,
        call_id: &str,
        tool: &Arc<dyn Tool>,
        name: &str,
        args: Value,
        target: Option<&FileTarget>,
        approved: Option<&Loss>,
    ) -> anyhow::Result<Value> {
        self.mark_tool_started(call_id);
        if name == SKILL_TOOL_NAME {
            return self.invoke_fenced(name, &args, self.load_skill(tool, &args)).await;
        }
        let Some(target) = target else {
            let result = self.invoke_fenced(name, &args, tool.invoke_approved(args.clone(), approved)).await;
            crate::loop_helpers::wait_if_escaped().await; // 工具自己的詢問（worktree、plan mode）按了 Esc
            return result;
        };
        let hidden = Arc::new(HiddenPaths::new(&self.settings.permissions, &roots()));
        self.invoke_fenced(name, &target.gate_args(&args), target.invoke(tool.as_ref(), &args, &hidden)).await
    }
}

#[cfg(test)]
mod tests;
