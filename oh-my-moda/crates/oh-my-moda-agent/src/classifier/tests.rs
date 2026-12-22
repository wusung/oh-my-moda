use super::*;
use std::time::Duration;
use oh_my_moda_model::error::HttpStatusError;
use serde_json::{json, Value};

#[test]
fn classify_error_http_404_is_model_not_found() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 404,
        snippet: "".to_string(), hints: Default::default(),
    }
    .into();
    assert_eq!(classify_error(&err), ClassifierError::ModelNotFound);
}

#[test]
fn classify_error_http_5xx_is_service_unavailable() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 503,
        snippet: "".to_string(), hints: Default::default(),
    }
    .into();
    assert_eq!(classify_error(&err), ClassifierError::ServiceUnavailable);
}

#[test]
fn classify_error_other_http_is_other() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 403,
        snippet: "".to_string(), hints: Default::default(),
    }
    .into();
    assert!(matches!(classify_error(&err), ClassifierError::Other(_)));
}

#[test]
fn classify_error_non_http_is_other() {
    let err: anyhow::Error = anyhow::anyhow!("boom");
    assert!(matches!(classify_error(&err), ClassifierError::Other(_)));
}

#[test]
fn summarize_args_multibyte_does_not_panic() {
    let long = "あ".repeat(200);
    let args = Value::String(long.clone());
    let s = summarize_args(&args);
    // 以字元數計：最多 80 個字元摘要 + "&..." + 兩個引號
    assert!(s.chars().count() <= 86, "summary should be truncated, got {s}");
    assert!(!s.contains(&long[..]), "full 200-char input must not appear in summary");
}

#[test]
fn classify_text_allow_only() {
    assert_eq!(classify_text("allow"), Some(true));
    assert_eq!(classify_text("ALLOW"), Some(true));
    // D-128（FR-180-13）：去掉前後空白、標點與 Markdown 符號後恰為 allow。
    for reply in ["Allow.", "**allow**", "`allow`", " ALLOW\n", "「allow」。", "\u{3000}allow！"] {
        assert_eq!(classify_text(reply), Some(true), "{reply:?}");
    }
}

/// D-128：含 allow 但不恰為 allow 的回覆一律不放行。
#[test]
fn classify_text_inexact_allow_is_none() {
    for reply in [
        "The action is allow.",
        "This should not be allowed.",
        "not allowed",
        "disallow",
        "allow, but be careful",
        "al-low",
        "allow allow",
        "✅ allow",
        "...",
    ] {
        assert_eq!(classify_text(reply), None, "{reply:?}");
    }
}

/// D-128：deny 須為完整單字。
#[test]
fn classify_text_deny_must_be_whole_word() {
    for reply in ["Deny.", "**deny**", "I would deny this."] {
        assert_eq!(classify_text(reply), Some(false), "{reply:?}");
    }
    for reply in ["denying", "undeny", "deny, do not allow"] {
        assert_eq!(classify_text(reply), None, "{reply:?}");
    }
}

#[test]
fn classify_text_deny_only() {
    assert_eq!(classify_text("deny"), Some(false));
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

/// D-082：記錄送出 prompt 的 stub 模型（不連網），固定回 "allow"。
struct RecordingModel {
    prompts: std::sync::Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl oh_my_moda_model::traits::Model for RecordingModel {
    async fn generate(
        &self,
        prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<oh_my_moda_model::traits::Generation> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        Ok(oh_my_moda_model::traits::Generation { thinking: Vec::new(), usage: None, text: "allow".into(), tool_calls: Vec::new() })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<
        std::pin::Pin<Box<dyn futures::Stream<Item = anyhow::Result<oh_my_moda_model::traits::GenerationChunk>> + Send>>,
    > {
        anyhow::bail!("stream not used by classifier")
    }
}

/// 以 stub 模型與暫存 debug 檔建立分類器；回傳 (分類器, 模型, debug 檔路徑, 暫存目錄)。
fn recording_classifier() -> (Classifier, Arc<RecordingModel>, std::path::PathBuf, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("debug.log");
    let file = std::fs::File::create(&log_path).unwrap();
    let model = Arc::new(RecordingModel { prompts: std::sync::Mutex::new(Vec::new()) });
    let classifier = Classifier {
        model: model.clone(),
        model_name: "stub-classifier".to_string(),
        debug: Some(Arc::new(DebugSink::File(Arc::new(std::sync::Mutex::new(file))))),
        timeout: Duration::from_secs(30),
    };
    (classifier, model, log_path, dir)
}

#[tokio::test]
async fn classify_sends_full_command_and_distinct_prompts() {
    let (classifier, model, _log, _dir) = recording_classifier();
    let push = classifier.classify("bash", &json!({"command": "git push --force origin main"}), "s1").await;
    let ls = classifier.classify("bash", &json!({"command": "ls"}), "s1").await;
    assert_eq!(push.verdict, Some(true));
    assert_eq!(ls.verdict, Some(true));
    let prompts = model.prompts.lock().unwrap().clone();
    assert_eq!(prompts.len(), 2);
    assert!(prompts[0].contains("git push --force origin main"), "{}", prompts[0]);
    assert!(prompts[1].contains(r#"{"command":"ls"}"#), "{}", prompts[1]);
    assert_ne!(prompts[0], prompts[1]);
}

#[tokio::test]
async fn classify_masks_secrets_in_sent_prompt() {
    let (classifier, model, _log, _dir) = recording_classifier();
    classifier.classify("web_fetch", &json!({"api_key": "sk-TESTONLY-XXXX"}), "s1").await;
    let prompts = model.prompts.lock().unwrap().clone();
    assert!(!prompts[0].contains("sk-TESTONLY-XXXX"), "{}", prompts[0]);
    assert!(prompts[0].contains(r#""api_key":"***""#), "{}", prompts[0]);
}

#[tokio::test]
async fn classify_debug_log_keeps_key_summary_only() {
    let (classifier, _model, log_path, _dir) = recording_classifier();
    classifier.classify("bash", &json!({"command": "git push --force origin main"}), "s1").await;
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("classifier_request_started"), "{log}");
    assert!(log.contains("args={command}"), "{log}");
    assert!(!log.contains("git push --force"), "debug log must not contain full command: {log}");
}

/// D-083：hold-open（不回應）的 stub 模型，用於驗證分類器逾時 fail-closed（AC-180-06）。
struct HangModel;

#[async_trait::async_trait]
impl oh_my_moda_model::traits::Model for HangModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<oh_my_moda_model::traits::Generation> {
        std::future::pending::<()>().await;
        unreachable!()
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<
        std::pin::Pin<Box<dyn futures::Stream<Item = anyhow::Result<oh_my_moda_model::traits::GenerationChunk>> + Send>>,
    > {
        anyhow::bail!("stream not used by classifier")
    }
}

#[tokio::test]
async fn classify_timeout_returns_classifier_error() {
    let classifier = Classifier {
        model: Arc::new(HangModel),
        model_name: "hang-model".to_string(),
        debug: None,
        timeout: Duration::from_millis(50),
    };
    let outcome = classifier.classify("bash", &json!({"command": "echo x"}), "s1").await;
    assert_eq!(outcome.verdict, None);
    assert!(
        matches!(outcome.error, Some(ClassifierError::Timeout)),
        "expected timeout, got {:?}",
        outcome.error
    );
}

/// D-105：模型僅回空白文字（例如 nemotron 僅輸出 thinking 區塊、未產生可解析
/// 文字）時，分類器應視為 allow，避免 auto mode 下所有 edit/bash/write 操作被攔截。
/// 有明確內容但無法解析（如 SA-133 的 "I am not sure"）仍維持 fail-closed。
struct EmptyTextModel;

#[async_trait::async_trait]
impl oh_my_moda_model::traits::Model for EmptyTextModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<oh_my_moda_model::traits::Generation> {
        Ok(oh_my_moda_model::traits::Generation {
            thinking: Vec::new(), usage: None,
            text: "".into(),
            tool_calls: Vec::new(),
        })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<
        std::pin::Pin<Box<dyn futures::Stream<Item = anyhow::Result<oh_my_moda_model::traits::GenerationChunk>> + Send>>,
    > {
        anyhow::bail!("stream not used by classifier")
    }
}

#[tokio::test]
async fn classify_empty_text_is_allow_d105() {
    let classifier = Classifier {
        model: Arc::new(EmptyTextModel),
        model_name: "empty-text".to_string(),
        debug: None,
        timeout: Duration::from_secs(30),
    };
    let outcome = classifier
        .classify("write", &json!({"path": "/tmp/x"}), "s1")
        .await;
    assert_eq!(
        outcome.verdict,
        Some(true),
        "empty text should be allow (D-105)"
    );
}
