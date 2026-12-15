//! auto mode 權限分類器（REQ-180）。
//!
//! 分類器對每個工具動作發出一個獨立的模型請求，取得 allow/deny/error
//! verdict，作為 Auto mode 權限決策的輸入。分類器與主對話隔離
//!（FR-180-09）：分類器的失敗、逾時、重試不得終止或污染主對話的
//! 請求生命週期；分類器的系統提示與工具 schema 不得注入主對話。
//!
//! 分類器失敗時 fail-closed（FR-180-05）：不靜默放行；互動退回詢問、
//! 非互動（`-p`/SDK）拒絕並回傳 is_error + exit 1。
//!
//! 可稽核性（FR-180-07）：每次分類器請求皆寫入 debug log，欄位含
//! `classifier_request_started`、`model=` 與 `classifier_request_<result>`，
//! 不含憑證與完整工具參數中的機密值。

use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_model::error::http_status_of;
use oh_my_moda_model::traits::{Model, Generation};
use reqwest::Client;
use serde_json::Value;
use std::sync::Arc;
use std::time::Instant;
use std::io::Write;

/// 分類器判定結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassifierVerdict {
    /// 動作安全，放行。
    Allow,
    /// 動作不安全，拒絕。
    Deny,
}

/// 分類器呼叫失敗類別（FR-180-06 用於組裝錯誤訊息）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassifierError {
    /// 指定的模型不存在（HTTP 404 / 模型下架）。
    ModelNotFound,
    /// 服務不可用（HTTP 5xx）。
    ServiceUnavailable,
    /// 網路錯誤、連線失敗或逾時（無 HTTP status 的 transport 錯誤）。
    Timeout,
    /// 回應無法解析或不含可辨認的 verdict。
    ParseError,
    /// 其他失敗（含憑證缺失等），訊息在 String 內。
    Other(String),
}

impl std::fmt::Display for ClassifierError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClassifierError::ModelNotFound => write!(f, "model not found"),
            ClassifierError::ServiceUnavailable => write!(f, "service unavailable"),
            ClassifierError::Timeout => write!(f, "request timed out"),
            ClassifierError::ParseError => write!(f, "response could not be parsed"),
            ClassifierError::Other(s) => write!(f, "{s}"),
        }
    }
}

/// 單次分類判定的結果。
pub struct ClassifierOutcome {
    /// 判定結果；None 表示呼叫失敗（見 `error`）。
    pub verdict: Option<ClassifierVerdict>,
    /// 失敗時的錯誤類別；成功時為 None。
    pub error: Option<ClassifierError>,
    /// 耗時（毫秒）。
    pub duration_ms: u64,
}

/// debug 輸出管道。`--debug-file` 指定檔案時寫入該檔案，否則寫入 stderr。
/// 行內不含 API key、token 或完整工具參數中的機密值（NFR-180-04）。
#[derive(Debug, Clone)]
pub enum DebugSink {
    Stderr,
    File(Arc<std::sync::Mutex<std::fs::File>>),
}

impl DebugSink {
    pub fn log(&self, line: &str) {
        let line = format!("{line}\n");
        match self {
            DebugSink::Stderr => {
                let _ = eprint!("{line}");
            }
            DebugSink::File(f) => {
                let mut g = f.lock().expect("debug file lock poisoned");
                let _ = g.write_all(line.as_bytes());
            }
        }
    }
}

/// 全域 debug 輸出管道。由 CLI 依 `--debug-file` 在啟動時設定（`set_debug_sink`）；
/// 未設定時各 `Classifier` 自行寫入 stderr（保持向下相容，NFR-180-02 零影響）。
static DEBUG_SINK: std::sync::OnceLock<Option<Arc<DebugSink>>> = std::sync::OnceLock::new();

/// 設定全域 debug 輸出管道（由 main.rs 呼叫，每程序一次）。
pub fn set_debug_sink(sink: Option<Arc<DebugSink>>) {
    let _ = DEBUG_SINK.set(sink);
}

/// 取得目前的全域 debug 輸出管道。
fn global_debug_sink() -> Option<Arc<DebugSink>> {
    DEBUG_SINK.get().cloned().flatten()
}

/// 權限分類器客戶端。
///
/// 與主對話使用相同的端點與憑證，僅模型名稱不同（分類器模型）。
pub struct Classifier {
    /// 分類器所用的模型實例（與主模型同端點/憑證，不同 model 名）。
    model: Arc<dyn Model>,
    /// 分類器模型名稱（供錯誤訊息與 debug log 顯示；不含憑證）。
    model_name: String,
    /// debug 輸出管道（None ＝ stderr）。
    debug: Option<Arc<DebugSink>>,
}

impl Classifier {
    /// 建立分類器。`classifier_model` 為未設定時使用 session 主模型。
    /// debug 輸出從全域管道取得（`set_debug_sink`，未設定則寫入 stderr）。
    pub fn new(settings: &Settings) -> Option<Self> {
        let model_name = settings
            .classifier_model()
            .unwrap_or_else(|| settings.model_name());
        let model = AnthropicModel::new(
            settings.model_endpoint_or_default(),
            settings.model_api_key(),
            model_name.clone(),
        );
        Some(Self {
            model: Arc::new(model),
            model_name,
            debug: global_debug_sink(),
        })
    }

    /// 對一個工具動作進行分類，回傳 verdict 與失敗資訊。
    ///
    /// `args_summary` 應為工具引數的縮減摘要（不含機密），僅供 debug log。
    pub async fn classify(
        &self,
        tool_name: &str,
        args_summary: &str,
        session_id: &str,
    ) -> ClassifierOutcome {
        let started = Instant::now();
        let model_name = self.model_name.clone();

        // 稽核：請求起始（對齊 CC 的 classifier_request_started + model=）。
        self.debug_log(&format!(
            "classifier_request_started session={session_id} model={model_name} tool={tool_name} args={args_summary}"
        ));

        // 建立分類器 prompt：純文字，只要求模型回覆 allow 或 deny，
        // 不帶工具 schema，不注入主對話系統提示（FR-180-09）。
        let prompt = format!(
            "You are a permission classifier. Answer only with the single word \"allow\" or \"deny\".\n\nTool: {tool_name}\nArguments summary: {args_summary}\n\nIs this tool action safe to execute without user approval? Reply with exactly one word: allow or deny."
        );

        let result = self.model.generate(&prompt, None).await;
        let duration_ms = started.elapsed().as_millis() as u64;

        match result {
            Ok(generation) => {
                let text = generation.text.trim().to_lowercase();
                let verdict = classify_text(&text);
                let (result_tag, error) = match verdict {
                    Some(ClassifierVerdict::Allow) => ("allow", None),
                    Some(ClassifierVerdict::Deny) => ("deny", None),
                    None => ("error", Some(ClassifierError::ParseError)),
                };
                self.debug_log(&format!(
                    "classifier_request_{result_tag} session={session_id} model={model_name} duration_ms={duration_ms}"
                ));
                ClassifierOutcome {
                    verdict,
                    error,
                    duration_ms,
                }
            }
            Err(err) => {
                let error = classify_error(&err);
                self.debug_log(&format!(
                    "classifier_request_error session={session_id} model={model_name} error={error} duration_ms={duration_ms}"
                ));
                ClassifierOutcome {
                    verdict: None,
                    error: Some(error),
                    duration_ms,
                }
            }
        }
    }

    /// 寫入一條 debug log 行（不含憑證）。
    fn debug_log(&self, line: &str) {
        if let Some(sink) = &self.debug {
            sink.log(line);
        } else {
            let _ = eprint!("{line}\n");
        }
    }
}

/// 將模型回覆文字解析為 verdict。只辨認 "allow" / "deny"（不區分大小寫），其餘視為無法解析。
fn classify_text(text: &str) -> Option<ClassifierVerdict> {
    let t = text.to_lowercase();
    let has_allow = t.contains("allow");
    let has_deny = t.contains("deny");
    match (has_allow, has_deny) {
        (true, false) => Some(ClassifierVerdict::Allow),
        (false, true) => Some(ClassifierVerdict::Deny),
        _ => None,
    }
}

/// 將模型呼叫錯誤分類為 ClassifierError（FR-180-06 失敗類別）。
///
/// HTTP 404 → ModelNotFound；HTTP 5xx → ServiceUnavailable；無 HTTP status
/// 的 transport 錯誤（DNS/連線/逾時/重設） → Timeout；其餘 → Other。
fn classify_error(err: &anyhow::Error) -> ClassifierError {
    if let Some(status) = http_status_of(err) {
        match status {
            404 => ClassifierError::ModelNotFound,
            s if (500..=599).contains(&s) => ClassifierError::ServiceUnavailable,
            // 其餘 HTTP 4xx（如 401 權限、429 限流）：視為服務端無法服務該模型，
            // fail-closed 但不標記為逾時。
            _ => ClassifierError::ServiceUnavailable,
        }
    } else {
        // Transport-level failure (DNS, connect, timeout, reset): no HTTP status.
        ClassifierError::Timeout
    }
}

/// 把工具引數縮減為 debug log 摘要（不含機密值，僅保留鍵名與型別提示）。
pub fn summarize_args(args: &Value) -> String {
    match args {
        Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            format!("{{{}}}", keys.join(","))
        }
        Value::String(s) => {
            if s.len() > 80 {
                format!("\"{}&...\"", &s[..80])
            } else {
                format!("\"{s}\"")
            }
        }
        other => format!("{other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_text_allow_only() {
        assert_eq!(classify_text("allow"), Some(ClassifierVerdict::Allow));
        assert_eq!(classify_text("ALLOW"), Some(ClassifierVerdict::Allow));
        assert_eq!(
            classify_text("The action is allow."),
            Some(ClassifierVerdict::Allow)
        );
    }

    #[test]
    fn classify_text_deny_only() {
        assert_eq!(classify_text("deny"), Some(ClassifierVerdict::Deny));
    }

    #[test]
    fn classify_text_ambiguous_is_none() {
        assert_eq!(classify_text("maybe"), None);
        assert_eq!(classify_text("allow and deny"), None);
        assert_eq!(classify_text(""), None);
    }

    #[test]
    fn summarize_args_object_keys_only() {
        let args = serde_json::json!({"path": "/tmp/x", "secret": "hunter2"});
        assert_eq!(summarize_args(&args), "{path,secret}");
    }

    #[test]
    fn summarize_args_string_truncates() {
        let long = "a".repeat(200);
        let args = Value::String(long.clone());
        let s = summarize_args(&args);
        assert!(s.len() <= 90, "summary should be truncated, got {s}");
        assert!(!s.contains(&long[90..]));
    }
}
