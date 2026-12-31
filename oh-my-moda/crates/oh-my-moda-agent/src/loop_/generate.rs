//! 模型請求的組成與 fallback 模型鏈（REQ-174）。

use super::{AgenticLoop, FallbackExhausted};
use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{error::fallback_status_of, thinking};
use serde_json::{json, Value};
use std::sync::Arc;

// ── REQ-174: fallbackModel 備援模型鏈 ─────────────────────────────
/// 格式化 fallback 切換通知（FR-174-09）：單行、無 ANSI、不含機密；
/// 僅在實際發生切換時輸出一次。
pub(super) fn format_fallback_notice(primary: &str, chosen: &str, status: u16) -> String {
    format!("notice: model-fallback from={primary} to={chosen} reason=http_{status}")
}
/// 單一 turn 內的 fallback 狀態（FR-174-07/08）。每個 `run`/`run_streaming`
/// 呼叫都會重建，因此下一個 turn 一定先以 primary 發出請求。
#[derive(Default)]
pub(super) struct TurnFallback {
    /// turn 內黏著的鏈索引（FR-174-07：一旦切換，本 turn 後續請求沿用）。
    sticky_chain_index: Option<usize>,
    /// 上一次實際服務請求的模型名（用於避免重複輸出 notice）。
    last_served: Option<String>,
    /// 本 turn 內所有失敗紀錄（name, class），用於鏈耗盡時的錯誤訊息。
    failures: Vec<(String, String)>,
    /// 略過窗口比目前模型小的備援模型；只有摘要請求使用（FR-310-14）。
    skip_smaller_windows: bool,
}

impl TurnFallback {
    /// 摘要請求用：略過窗口較小的備援模型。
    pub(super) fn for_summary() -> Self {
        Self { skip_smaller_windows: true, ..Self::default() }
    }
}

impl AgenticLoop {
    /// 收集所有工具的 OpenAI 函式定義（run 與 run_streaming 共用）。
    pub(super) fn tool_definitions(&self) -> Vec<Value> {
        let mut tool_definitions = Vec::new();
        for (_name, tool) in &self.tools {
            tool_definitions.push(json!({
                "type": "function",
                "function": {
                    "name": tool.name(),
                    "description": tool.description(),
                    "parameters": tool.input_schema()
                }
            }));
        }
        tool_definitions
    }

    /// Convert internal message format to OpenAI message format
    pub(super) fn format_messages_for_openai(&self, messages: &[Generation]) -> String {
        let mut openai_messages = Vec::new();

        for (i, msg) in messages.iter().enumerate() {
            if !msg.tool_calls.is_empty() {
                // Assistant message with tool calls
                let mut assistant_message = serde_json::Map::new();
                assistant_message.insert("role".to_string(), json!("assistant"));
                assistant_message.insert("content".to_string(), json!(msg.text));
                thinking::attach(&mut assistant_message, &msg.thinking);
                let mut tool_calls = Vec::new();
                for tool_call in &msg.tool_calls {
                    let mut tc = serde_json::Map::new();
                    tc.insert("id".to_string(), json!(&tool_call.id));
                    tc.insert("type".to_string(), json!("function"));
                    let mut function = serde_json::Map::new();
                    function.insert("name".to_string(), json!(&tool_call.name));
                    // OpenAI wire format: `arguments` is a JSON string. If the
                    // args are already a string, use it verbatim (no double-encode).
                    let arguments = match &tool_call.args {
                        Value::String(s) => Value::String(s.clone()),
                        other => Value::String(
                            serde_json::to_string(other).unwrap_or_else(|_| "null".to_string()),
                        ),
                    };
                    function.insert("arguments".to_string(), arguments);
                    tc.insert("function".to_string(), json!(function));
                    tool_calls.push(json!(tc));
                }
                assistant_message.insert("tool_calls".to_string(), json!(tool_calls));
                openai_messages.push(json!(assistant_message));
            } else {
                // Check if this is a tool result message with prefix
                let (mut role, mut content) = crate::history::assistant_text::plain_role(
                    &msg.text,
                    i == 0 && self.system_prompt.is_some(),
                );
                let mut tool_call_id = None;
                let mut is_error = false;
                let sentinel = if let Some(stripped) = msg.text.strip_prefix("\x00TOOL_CALL_ERROR:") {
                    is_error = true;
                    Some(stripped)
                } else {
                    msg.text.strip_prefix("\x00TOOL_CALL_ID:")
                };
                if let Some(stripped) = sentinel {
                    if let Some(pos) = stripped.find('\n') {
                        let id = &stripped[..pos];
                        content = stripped[pos+1..].to_string();
                        role = "tool";
                        tool_call_id = Some(id.to_string());
                    }
                }

                let mut message = serde_json::Map::new();
                message.insert("role".to_string(), json!(role));
                message.insert("content".to_string(), json!(content));
                thinking::attach(&mut message, &msg.thinking);
                if let Some(id) = tool_call_id {
                    message.insert("tool_call_id".to_string(), json!(id));
                    if is_error {
                        message.insert("is_error".to_string(), json!(true));
                    }
                }

                openai_messages.push(json!(message));
            }
        }

        // FR-030-07：取代系統提示時，把 CLAUDE.md、技能清單、環境資訊、MCP 說明、
        // 輸出風格以 <system-reminder> 夾帶為第一則 user 訊息。不改 messages 本身，
        // 避免影響 i == 0 的判斷；不寫入會話紀錄。
        if let Some(wrapped) = self.context_reminder_text() {
            let mut message = serde_json::Map::new();
            message.insert("role".to_string(), json!("user"));
            message.insert("content".to_string(), json!(wrapped));
            let has_system = openai_messages.first().and_then(|m| m["role"].as_str()) == Some("system");
            let insert_at = if has_system { 1 } else { 0 };
            openai_messages.insert(insert_at, json!(message));
        }

        serde_json::to_string(&openai_messages).unwrap_or_else(|_| "[]".to_string())
    }

    /// primary 模型名：優先取模型實例回報的名稱，退到 settings 解析結果。
    pub(super) fn primary_model_name(&self) -> String {
        self.model
            .model_name()
            .unwrap_or_else(|| self.settings.model_name())
    }

    /// 目前可用的備援清單。
    fn usable_fallbacks(&self, primary: &str) -> Vec<String> {
        // FR-174-13／FR-175-10：使用點再依模型政策過濾（防禦非 load_settings 路徑建構的 Settings）。
        // removed > 0 → 一行 stderr 警告；過濾後為空視同未設（鏈為空 → 無候選，原 5xx 行為不變）。
        let raw = self.settings.fallback_model.clone().unwrap_or_default();
        let (mut kept, removed) = self.settings.filter_fallbacks(&raw);
        if removed > 0 {
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: fallbackModel：{removed} 個條目被模型政策移除"));
        }
        // FR-323-09：專案設定的清單不能換供應商。以目前的模型判斷，`--model` 與 `/model` 才會算進去。
        if self.settings.fallback_from_repo() {
            let before = kept.len();
            kept.retain(|name| !self.settings.changes_provider(name, primary));
            if kept.len() < before {
                static WARNED: std::sync::Once = std::sync::Once::new();
                WARNED.call_once(|| oh_my_moda_config::terminal_output::print(|| eprintln!("warning: fallbackModel：專案設定不能更換供應商，已忽略 {} 個條目", before - kept.len())));
            }
        }
        kept
    }

    /// REQ-174：以 fallback 鏈呼叫模型。
    ///
    /// 依 `turn.sticky_chain_index`（若有）從鏈中該位置開始；否則先 primary、
    /// 再依鏈序嘗試。僅 HTTP 5xx 觸發切換；其餘錯誤原樣返回。鏈耗盡時回傳
    /// 列出 primary 與所有已試模型及其狀態的錯誤（不含 body）。
    pub(super) async fn generate_with_fallback(
        &mut self,
        formatted_prompt: &str,
        tool_definitions: &[Value],
        turn: &mut TurnFallback,
    ) -> Result<Generation, anyhow::Error> {
        let primary = self.primary_model_name();
        let mut chain = self.usable_fallbacks(&primary);
        if turn.skip_smaller_windows {
            chain = self.drop_smaller_windows(chain).await;
        }

        // 候選集：(名稱, 模型實例, 鏈索引)。sticky 時略過 primary 與先前已排除的條目。
        let mut candidates: Vec<(String, Option<Arc<dyn Model>>, Option<usize>)> = Vec::new();
        match turn.sticky_chain_index {
            Some(start) => {
                for (i, entry) in chain.iter().enumerate().skip(start) {
                    candidates.push((entry.clone(), crate::model_access::switch(&self.model, &*self.settings, entry), Some(i)));
                }
            }
            None => {
                candidates.push((primary.clone(), Some(self.model.clone()), None));
                for (i, entry) in chain.iter().enumerate() {
                    candidates.push((entry.clone(), crate::model_access::switch(&self.model, &*self.settings, entry), Some(i)));
                }
            }
        }

        let mut last_status: Option<u16> = None;
        let mut last_error = None;
        // FR-168-24：後面還有可用候選時，同一模型的 5xx 只重試 2 次就切換。
        let last_usable = candidates.iter().rposition(|(_, model, _)| model.is_some());
        let mut from = turn.last_served.clone().unwrap_or_else(|| primary.clone());
        for (i, (name, model, chain_index)) in candidates.into_iter().enumerate() {
            let Some(model) = model else {
                turn.failures.push((name.clone(), "model switch unsupported".to_string()));
                continue;
            };
            if let Some(notice) = crate::model_access::destination_notice(&self.settings, &from, &name) {
                oh_my_moda_config::terminal_output::print(|| eprintln!("{notice}"));
            }
            from.clone_from(&name);
            match self.generate_once(&retry_scope(model, Some(i) < last_usable), formatted_prompt, tool_definitions).await {
                Ok(generation) => {
                    if chain_index.is_some() {
                        if turn.last_served.as_deref() != Some(name.as_str()) {
                            let status = last_status.unwrap_or(0);
                            oh_my_moda_config::terminal_output::print(|| eprintln!("{}", format_fallback_notice(&primary, &name, status)));
                        }
                        turn.sticky_chain_index = chain_index;
                    }
                    turn.last_served = Some(name);
                    return Ok(generation);
                }
                Err(err) => {
                    // REQ-245：保險絲標記失敗時，原始錯誤寫入 turn.failures；鏈非空則 continue，空則 return Err(原始錯誤)。
                    if chain_index.is_none() {
                        if let Some(to) = oh_my_moda_model::safeguard::detect_switch(&err, &name).filter(|to| self.within_moda(&name, to)) {
                            if let Some(alt_model) = crate::model_access::switch(&self.model, &*self.settings, &to) {
                                oh_my_moda_config::terminal_output::print(|| eprintln!("notice: model-safeguard-switch from={name} to={to}"));
                                match self.generate_once(&retry_scope(alt_model, Some(i) < last_usable), formatted_prompt, tool_definitions).await {
                                    Ok(generation) => return Ok(generation),
                                    Err(err2) => {
                                        turn.failures.push((name.clone(), format!("safeguard alternative {to} failed: {err2}; original: {err}")));
                                        if chain.is_empty() { return Err(err); }
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    match fallback_status_of(&err) {
                        Some(status) if (500..=599).contains(&status) => {
                            turn.failures.push((name.clone(), format!("HTTP {status}")));
                            last_status = Some(status);
                            if chain.is_empty() {
                                // 未設定鏈：原樣返回錯誤（零行為變更路徑）。
                                return Err(err);
                            }
                            last_error = Some(err); // 試下一個候選
                        }
                        // 非 5xx（含 4xx／transport／parse）：原樣返回。
                        _ => return Err(err),
                    }
                }
            }
        }

        // 鏈耗盡（或所有候選皆無法具現化）：列出 primary 與所有已試模型。
        Err(FallbackExhausted::new(&turn.failures, last_error).into())
    }

    /// 保險絲的替代模型只在 moda 內切換：回應中的名稱不得讓對話改送到別的供應商。
    fn within_moda(&self, from: &str, to: &str) -> bool {
        use crate::model_access::{route, Route};
        [from, to].iter().all(|name| matches!(route(&self.settings, name), Ok(Route::Moda(_))))
    }
}

/// 告知重試模組此模型之後是否還有 fallback 候選（FR-168-24）。
fn retry_scope(model: Arc<dyn Model>, has_next: bool) -> Arc<dyn Model> {
    if has_next { model.with_fallback_next().unwrap_or(model) } else { model }
}
