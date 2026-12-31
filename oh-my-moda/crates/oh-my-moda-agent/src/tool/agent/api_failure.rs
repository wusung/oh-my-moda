//! 子代理因 API 錯誤中止時的回報（REQ-403）。

use crate::agent::Agent;
use crate::api_error::{self, category};
use crate::history::HistoryEntry;
use crate::loop_::FallbackExhausted;
use crate::tool::output_limit;
use oh_my_moda_model::anthropic::sse_error::StreamApiError;
use oh_my_moda_model::error::{ErrorDetail, HttpStatusError};
use serde_json::Value;

const PARTIAL_NOTE: &str = "Everything below is PARTIAL output recovered from the agent before it was cut off. \
    The agent did NOT finish its task — treat these results as incomplete.";
/// 部分輸出的字元上限，超過時存檔；與沒有自行宣告上限的工具結果相同（REQ-294）。
const MAX_CHARS: usize = 50_000;

/// 中止前子代理已產生的內容。
#[derive(Default)]
struct Partial {
    texts: Vec<String>,
    /// 用過的工具名稱，依首次使用順序。
    tools: Vec<String>,
}

impl Partial {
    fn of(agent: &Agent) -> Self {
        let mut partial = Self::default();
        let entries = agent.history_recorder.as_ref().map(|r| r.full_snapshot()).unwrap_or_default();
        for entry in entries {
            let HistoryEntry::Assistant { text, tool_calls, .. } = entry else { continue };
            if !text.trim().is_empty() {
                partial.texts.push(text);
            }
            for call in tool_calls {
                let name = oh_my_moda_hooks::claude_tool_name(&call.name).to_string();
                if !partial.tools.contains(&name) {
                    partial.tools.push(name);
                }
            }
        }
        partial
    }
}

/// 中止原因；文字在 [`ApiFailure::message`] 才組成。
pub(super) struct ApiFailure {
    category: category::Category,
    /// 可讀的錯誤文字（已移除控制字元、遮蔽憑證）。
    text: String,
    /// 實際送給 API 的模型。
    model: String,
    partial: Partial,
}

impl ApiFailure {
    /// 不是 API 錯誤時把原錯誤交回。
    pub(super) fn inspect(err: anyhow::Error, agent: &Agent) -> Result<Self, anyhow::Error> {
        let Some(category) = category::of(&err) else { return Err(err) };
        let text = readable(category::cause(&err), category.status);
        Ok(Self { category, text, model: sent_model(&err, agent), partial: Partial::of(agent) })
    }

    /// 可交回部分輸出時回 `Ok`（中止訊息、PARTIAL 註記、用過的工具、文字）；否則回只有中止訊息的錯誤。
    pub(super) fn report(self) -> anyhow::Result<String> {
        if !self.category.partial_ok || self.partial.texts.is_empty() {
            return Err(anyhow::Error::msg(self.message()));
        }
        let mut parts = vec![self.message(), PARTIAL_NOTE.to_string()];
        if !self.partial.tools.is_empty() {
            let tools = self.partial.tools.join(", ");
            parts.push(format!("<tools-used-before-summary>{tools}</tools-used-before-summary>"));
        }
        parts.extend(self.partial.texts);
        Ok(bounded(parts.join("\n\n")))
    }

    fn message(&self) -> String {
        let status = self.category.status.map(|s| format!(", HTTP {s}")).unwrap_or_default();
        format!(
            "Agent terminated early due to an API error: {} (error type {}{status}, model sent to the API: {})",
            self.text, self.category.kind, self.model
        )
    }
}

fn bounded(report: String) -> String {
    match output_limit::current() {
        Some(context) if report.chars().count() > MAX_CHARS => {
            output_limit::save_excerpt(&context.results, "agent", &report, MAX_CHARS)
        }
        _ => report,
    }
}

fn is_json(text: &str) -> bool {
    serde_json::from_str::<Value>(text).is_ok_and(|v| v.is_object() || v.is_array())
}

/// 端點沒有給 `error.message` 時，不貼原始回應 JSON。
fn readable(err: &anyhow::Error, status: Option<u16>) -> String {
    let raw_json = err
        .downcast_ref::<HttpStatusError>()
        .is_some_and(|e| matches!(&e.detail, ErrorDetail::Body(body) if is_json(body)))
        || err.downcast_ref::<StreamApiError>().is_some_and(|e| is_json(&e.message));
    let shown = if raw_json { None } else { api_error::text(err) };
    let fallback = || match status {
        Some(status) => format!("API Error: {status} status code"),
        None => "API Error: stream error".to_string(),
    };
    shown.unwrap_or_else(fallback)
}

fn sent_model(err: &anyhow::Error, agent: &Agent) -> String {
    let tried = err.downcast_ref::<FallbackExhausted>().and_then(|e| e.tried.last().cloned());
    let Some(name) = tried.or_else(|| agent.model.model_name()) else { return "unknown".to_string() };
    agent.settings.model_overrides.get(&name).cloned().unwrap_or(name)
}
