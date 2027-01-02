//! `StopFailure` API 錯誤結束 hook（FR-309-23；REQ-309 第二批）。
//!
//! API 錯誤結束回合時觸發（取代 `Stop`；涵蓋非 HTTP、串流中斷、子代理錯誤）。輸出與
//! 結束碼皆忽略（`terminalSequence` 除外由呼叫端處理），`-p` 主回合須等 hook 執行完才結束。
use super::{format_hook_failure, HookOutcome, HookPaths, Hooks};
use super::failure::display_name;
use oh_my_moda_config::settings::HookCommand;
use serde_json::json;

const EVENT: &str = "StopFailure";

/// hook 收到的內容；`Option` 沒有值時省略該欄位。
#[derive(Debug, Clone, Copy, Default)]
pub struct StopFailureInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub paths: HookPaths<'a>,
    /// 錯誤類別（`server_error`、`authentication_failed`、`model_not_found`、`unknown` 等）。
    pub error: &'a str,
    /// 畫面顯示的錯誤文字，不含部分輸出。
    pub last_assistant_message: &'a str,
    /// 模型呼叫的 reasoning effort（有才帶）。
    pub effort: Option<&'a str>,
    /// 使用的模型名稱（有才帶）。
    pub model: Option<&'a str>,
    /// 視窗大小（有才帶）。
    pub context_window: Option<u64>,
}

/// 執行結果：輸出全部忽略，只記錄失敗供 debug。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StopFailureOutcome {
    /// 失敗細節；由呼叫端記入 debug log。
    pub failures: Vec<String>,
}

impl Hooks {
    /// 是否有符合的 `StopFailure` hook；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_stop_failure(&self) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, "").is_empty()
    }

    /// 執行全部 `StopFailure` hook；輸出與結束碼均不採用。
    pub async fn run_stop_failure(&self, input: StopFailureInput<'_>) -> StopFailureOutcome {
        let matched = self.matching_hooks(EVENT, "");
        if matched.is_empty() {
            return StopFailureOutcome::default();
        }
        let mut context = json!({
            "hook_event_name": EVENT,
            "session_id": input.session_id,
            "cwd": input.cwd,
            "error": input.error,
            "last_assistant_message": input.last_assistant_message,
        });
        input.paths.add_to(&mut context);
        if let Some(effort) = input.effort { context["effort"] = json!(effort); }
        if let Some(model) = input.model { context["model"] = json!(model); }
        if let Some(window) = input.context_window { context["context_window"] = json!(window); }
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, self.heartbeat_enabled));
        let mut merged = StopFailureOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            match outcome {
                HookOutcome::Success { .. } | HookOutcome::Exit2 { .. } | HookOutcome::Exited { .. } => {}
                HookOutcome::Failed { code, stderr } => merged.failures.push(format!("{EVENT}:{} hook failed\n{}", display_name(&matched.hook), format_hook_failure(code, &stderr))),
                HookOutcome::TimedOut(limit) => merged.failures.push(format!("{EVENT}:{} hook timed out after {:.0}s", display_name(&matched.hook), limit.as_secs())),
            }
            oh_my_moda_config::debug::log_with("hooks", || format!("{EVENT} hook {} ran (output ignored)", display_name(&matched.hook)));
        }
        merged
    }
}

#[cfg(test)]
mod tests;
