//! `PostToolBatch` 批次工具結果 hook（FR-309-24；REQ-309 第二批）。
//!
//! 一批工具呼叫全部有結果後、下一個模型請求前觸發一次；被拒絕的呼叫也列入，
//! `tool_response` 是模型收到的 `tool_result` 內容（字串或區塊陣列）。`decision:"block"`、
//! `continue:false`、結束碼 2 皆擋下下一個模型請求；`additionalContext` 只寫入下一個請求一次。
use super::failure::display_name;
use super::{format_hook_failure, HookOutcome, HookPaths, Hooks, stop};
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};
use std::path::Path;

const EVENT: &str = "PostToolBatch";

/// 一筆已完成的工具呼叫。
#[derive(Debug, Clone)]
pub struct FinishedToolCall {
    pub tool_name: String,
    pub tool_input: Value,
    pub tool_use_id: String,
    /// 模型收到的 `tool_result` 內容（字串或區塊陣列）。
    pub tool_response: Value,
}

/// hook 收到的內容。
#[derive(Debug, Clone, Default)]
pub struct PostToolBatchInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub scratchpad_dir: Option<&'a Path>,
    pub transcript_path: Option<&'a Path>,
    pub permission_mode: &'a str,
    pub agent: Option<(&'a str, &'a str)>,
    pub tool_calls: Vec<FinishedToolCall>,
}

/// 合併後的結果，依設定順序排列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostToolBatchOutcome {
    /// `continue: false`/`block`/exit 2 時的理由：不發下一個模型請求。
    pub stop: Option<String>,
    /// `block`、exit 2 的理由（訊息顯示為警告並留在對話）。
    pub blocks: Vec<String>,
    /// `additionalContext`；只寫入下一個模型請求一次。
    pub contexts: Vec<String>,
    /// 不送給模型的失敗。
    pub failures: Vec<String>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序。
    pub system_messages: Vec<String>,
    /// 要印到 stderr 的警告。
    pub warnings: Vec<String>,
}

impl Hooks {
    /// 是否有符合的 `PostToolBatch` hook；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_post_tool_batch(&self) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, "").is_empty()
    }

    /// 執行全部 `PostToolBatch` hook 並合併結果。
    pub async fn run_post_tool_batch(&self, session: PostToolBatchInput<'_>) -> PostToolBatchOutcome {
        let matched = self.matching_hooks(EVENT, "");
        if matched.is_empty() {
            return PostToolBatchOutcome::default();
        }
        let context = payload(&session);
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, self.heartbeat_enabled));
        let mut merged = PostToolBatchOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            let hook = &matched.hook;
            let verdict = judge(outcome);
            oh_my_moda_config::debug::log_with("hooks", || {
                format!("{EVENT} hook {:?}: stop={:?}, failure: {:?}", display_name(hook), verdict.end, verdict.failure)
            });
            if verdict.end && merged.stop.is_none() {
                merged.stop = Some(verdict.stop_reason.unwrap_or_else(|| format!("Execution stopped by {EVENT} hook")));
            }
            merged.blocks.extend(verdict.reasons.into_iter().map(|reason| format!("from command: \"{}\": {reason}", display_name(hook))));
            merged.contexts.extend(verdict.contexts);
            merged.failures.extend(verdict.failure.map(|detail| format!("{EVENT} hook failed\n{detail}")));
            merged.system_messages.extend(verdict.system_messages);
            merged.warnings.extend(verdict.warning);
        }
        merged
    }
}

fn payload(session: &PostToolBatchInput<'_>) -> Value {
    let mut out = json!({
        "hook_event_name": EVENT,
        "session_id": session.session_id,
        "cwd": session.cwd,
        "permission_mode": session.permission_mode,
        "tool_calls": session.tool_calls.iter().map(|call| json!({
            "tool_name": call.tool_name,
            "tool_input": call.tool_input,
            "tool_use_id": call.tool_use_id,
            "tool_response": call.tool_response,
        })).collect::<Vec<_>>(),
    });
    for (key, path) in [("scratchpad_dir", session.scratchpad_dir), ("transcript_path", session.transcript_path)] {
        if let Some(path) = path { out[key] = json!(path.to_string_lossy()); }
    }
    if let Some((id, kind)) = session.agent {
        out["agent_id"] = json!(id);
        out["agent_type"] = json!(kind);
    }
    out
}

#[derive(Debug, Default)]
struct Verdict {
    end: bool,
    stop_reason: Option<String>,
    reasons: Vec<String>,
    contexts: Vec<String>,
    system_messages: Vec<String>,
    failure: Option<String>,
    warning: Option<String>,
}

fn judge(outcome: HookOutcome) -> Verdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: code @ Some(_), stdout, stderr } => (stdout, None, Some(format_hook_failure(code, &stderr))),
        HookOutcome::Exited { code: None, stderr, .. } => return failed(None, stderr),
        HookOutcome::Failed { code, stderr } => return failed(code, stderr),
        HookOutcome::TimedOut(limit) => return failed(None, format!("hook timed out after {:.0}s", limit.as_secs())),
    };
    let common = match stop::parse(EVENT, &stdout) {
        Ok(common) => common,
        Err(_) => return Verdict { failure: Some(format!("invalid output")), ..Default::default() },
    };
    let mut verdict = Verdict {
        end: common.end,
        stop_reason: common.stop_reason.filter(|_| common.end),
        reasons: common.reasons,
        contexts: common.contexts,
        system_messages: common.system_messages,
        failure,
        warning: None,
    };
    if let Some(stderr) = exit2 {
        let reason = super::non_empty(stderr);
        if reason.is_some() || verdict.reasons.is_empty() {
            verdict.reasons.insert(0, reason.unwrap_or_else(|| format!("blocked by {EVENT} hook (exit 2)")));
        }
    }
    verdict.warning = if stop::is_mixed_block(&stdout) {
        Some(format!("warning: {EVENT} hook: the output is not a single JSON object; its \"block\" decision is ignored"))
    } else {
        None
    };
    verdict
}

fn failed(code: Option<i32>, stderr: String) -> Verdict {
    let summary = format_hook_failure(code, &stderr);
    let detail = super::non_empty(stderr).unwrap_or_else(|| "no stderr".to_string());
    Verdict { failure: Some(format!("({summary}): {detail}")), ..Default::default() }
}

#[cfg(test)]
mod tests;
