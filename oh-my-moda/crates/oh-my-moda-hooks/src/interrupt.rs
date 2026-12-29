//! `Interrupt` hook event。
//!
//! 當一個進行中的 turn 被中斷時觸發，並在事件 payload 中標明中斷來源：
//! `user`（使用者）、`session`（另一個 session）、`system`（系統限制／逾時／安全機制）。
//! 參照 REQ-109 FR-109-01～08。
//!
//! # Payload 欄位（stdin JSON）
//! - `hook_event_name`: `"Interrupt"`
//! - `session_id`: 當前 session 識別
//! - `cwd`: 目前工作目錄
//! - `source`: `user`／`session`／`system`；`reason`、`via`、`ommd_source_session`、`ommd_reason`
//!   見 [`InterruptSource::to_json_value`]
//! - `scratchpad_dir`: 選擇性（REQ-197-06(a) 對齊）
//!
//! # 決策協定（FR-109-07）
//! `Interrupt` 預設不得改變中斷結果（中斷仍然發生）；hook 失敗只寫入偵錯日誌，
//! 繼續完成中斷流程，不得因 hook 失敗而恢復已被中止的 turn。因此 `run_interrupt`
//! 採 fail-open，一律回傳 `InterruptDecision::Allow`。

use serde_json::{Value, json};
use std::path::Path;

use oh_my_moda_config::debug;
use oh_my_moda_config::settings::{hook_events, interrupt_matcher};

use super::hook::{format_hook_failure, non_empty, timeout_detail, HookOutcome};

/// 中斷來源；payload 的值見 [`InterruptSource::kind`]。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterruptSource {
    /// 由人觸發（鍵盤 Esc、UI 按鈕、訊號等）。`channel` 為觸發管道，無法可靠取得時留空。
    Person { channel: Option<String> },
    /// 由人在權限提示時中斷，等於拒絕這次操作。
    PermissionDenied { channel: Option<String> },
    /// 由另一個 session 停止。`source_session` 為來源 session 識別；不可得時使用 `"unknown"`。
    Session { source_session: String },
    /// 由系統中斷（逾時、政策、資源限制、關機等）。`reason` 為原因類別；分類不明時使用 `"unknown"`。
    System { reason: String },
}

impl InterruptSource {
    /// payload 的 `source`，也是 `matcher` 比對的值（FR-109-03、09）。要求方不明時視為使用者。
    pub fn kind(&self) -> &'static str {
        match self {
            InterruptSource::Person { .. } | InterruptSource::PermissionDenied { .. } => "user",
            InterruptSource::Session { source_session } if ["", "unknown"].contains(&source_session.as_str()) => "user",
            InterruptSource::Session { .. } => "session",
            InterruptSource::System { .. } => "system",
        }
    }

    /// payload 中說明來源的欄位（FR-109-04～06）。
    pub fn to_json_value(&self) -> Value {
        let mut fields = json!({"source": self.kind(), "reason": "stop"});
        match self {
            InterruptSource::Person { .. } => fields["via"] = json!("terminal"),
            InterruptSource::PermissionDenied { .. } => {
                fields["reason"] = json!("permission_denied");
                fields["via"] = json!("terminal");
            }
            InterruptSource::Session { source_session } if self.kind() == "session" => {
                fields["ommd_source_session"] = json!(source_session);
            }
            InterruptSource::Session { .. } => {}
            InterruptSource::System { reason } => {
                fields["reason"] = json!("other");
                if reason == "timeout" {
                    fields["ommd_reason"] = json!("timeout");
                }
            }
        }
        fields
    }
}

/// `matcher` 是否符合中斷來源（FR-109-09）：名稱清單完整比對並區分大小寫，其他寫法是不錨定的正規表示式。
/// 無效的正規表示式不執行該組，每個行程只警告一次。
pub(crate) fn source_matches(matcher: &str, kind: &str) -> bool {
    let matcher = matcher.trim();
    if matcher.is_empty() || matcher == "*" {
        return true;
    }
    if let Some(names) = interrupt_matcher::names(matcher) {
        return names.contains(&kind);
    }
    match regex::Regex::new(matcher) {
        Ok(regex) => regex.is_match(kind),
        Err(_) => {
            let shown = hook_events::display_name(matcher);
            crate::http::warn_once(format!("invalid Interrupt hook matcher \"{shown}\"; its hooks will not run"));
            false
        }
    }
}

/// `Interrupt` hook 決策：中斷不可被攔截，僅允許（FR-109-07）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterruptDecision {
    /// 不阻斷也不恢復中斷；中斷照常發生。
    Allow,
}

/// Hooks manager 的 `Interrupt` 分支。
impl super::Hooks {
    /// 執行所有註冊的 `Interrupt` hook（FR-109-01：支援與其他事件相同的類型）。
    ///
    /// 失敗只寫入偵錯日誌，不阻斷也不改變中斷結果（FR-109-07）。
    pub async fn run_interrupt(
        &self,
        session_id: &str,
        cwd: &str,
        source: InterruptSource,
        scratchpad_dir: Option<&Path>,
    ) -> InterruptDecision {
        let mut context = source.to_json_value();
        context["hook_event_name"] = json!("Interrupt");
        context["session_id"] = json!(session_id);
        context["cwd"] = json!(cwd);
        if let Some(dir) = scratchpad_dir {
            context["scratchpad_dir"] = json!(dir.to_string_lossy());
        }
        for matched in self.matching_hooks("Interrupt", source.kind()) {
            match self.run_handler("Interrupt", &matched, &context, false).await {
                HookOutcome::Success { .. } => {}
                HookOutcome::Exit2 { stderr, .. } => {
                    let detail = non_empty(stderr).unwrap_or_else(|| "no stderr".to_string());
                    debug::log_with("interrupt", || format!("Interrupt hook exited 2: {detail}"));
                }
                HookOutcome::Failed { code, stderr } | HookOutcome::Exited { code, stderr, .. } => {
                    let detail = non_empty(stderr).unwrap_or_else(|| "no stderr".to_string());
                    debug::log_with("interrupt", || {
                        format!("Interrupt hook failed: {}", format_hook_failure(code, &detail))
                    });
                }
                HookOutcome::TimedOut(limit) => debug::log_with("interrupt", || {
                    format!("Interrupt hook failed: {}", format_hook_failure(None, &timeout_detail(limit)))
                }),
            }
        }
        InterruptDecision::Allow
    }
}

#[cfg(test)]
mod tests;
