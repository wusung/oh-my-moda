use super::*;
use std::time::Duration;
use oh_my_moda_config::settings::AutoModeSettings;
use oh_my_moda_model::error::HttpStatusError;
use serde_json::{json, Value};

#[test]
fn classify_error_http_404_is_model_not_found() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 404,
        snippet: "".to_string(), hints: Default::default(), detail: Default::default(),
    }
    .into();
    assert_eq!(classify_error(&err), ClassifierError::ModelNotFound);
}

#[test]
fn classify_error_http_5xx_is_service_unavailable() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 503,
        snippet: "".to_string(), hints: Default::default(), detail: Default::default(),
    }
    .into();
    assert_eq!(classify_error(&err), ClassifierError::ServiceUnavailable);
}

#[test]
fn classify_error_other_http_is_other() {
    let err: anyhow::Error = HttpStatusError {
        host: "example.com".to_string(),
        status: 403,
        snippet: "".to_string(), hints: Default::default(), detail: Default::default(),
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
    let push = classifier.classify("bash", &json!({"command": "git push --force origin main"}), "s1", &[], &AutoModeSettings::default()).await;
    let ls = classifier.classify("bash", &json!({"command": "ls"}), "s1", &[], &AutoModeSettings::default()).await;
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
    classifier.classify("web_fetch", &json!({"api_key": "sk-TESTONLY-XXXX"}), "s1", &[], &AutoModeSettings::default()).await;
    let prompts = model.prompts.lock().unwrap().clone();
    assert!(!prompts[0].contains("sk-TESTONLY-XXXX"), "{}", prompts[0]);
    assert!(prompts[0].contains(r#""api_key":"[redacted]""#), "{}", prompts[0]);
}

#[tokio::test]
async fn classify_debug_log_keeps_key_summary_only() {
    let (classifier, _model, log_path, _dir) = recording_classifier();
    classifier.classify("bash", &json!({"command": "git push --force origin main"}), "s1", &[], &AutoModeSettings::default()).await;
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
    let outcome = classifier.classify("bash", &json!({"command": "echo x"}), "s1", &[], &AutoModeSettings::default()).await;
    assert_eq!(outcome.verdict, None);
    assert!(
        matches!(outcome.error, Some(ClassifierError::Timeout)),
        "expected timeout, got {:?}",
        outcome.error
    );
}

/// D-125：固定回覆指定文字與 thinking 區塊的 stub 模型。
struct FixedModel {
    text: &'static str,
    thinking: Vec<oh_my_moda_model::thinking::ThinkingBlock>,
}

#[async_trait::async_trait]
impl oh_my_moda_model::traits::Model for FixedModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<oh_my_moda_model::traits::Generation> {
        Ok(oh_my_moda_model::traits::Generation {
            thinking: self.thinking.clone(),
            usage: None,
            text: self.text.into(),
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

async fn classify_fixed(text: &'static str, thinking: Vec<oh_my_moda_model::thinking::ThinkingBlock>) -> ClassifierOutcome {
    let classifier = Classifier {
        model: Arc::new(FixedModel { text, thinking }),
        model_name: "fixed".to_string(),
        debug: None,
        timeout: Duration::from_secs(30),
    };
    classifier.classify("write", &json!({"path": "/tmp/x"}), "s1", &[], &AutoModeSettings::default()).await
}

#[tokio::test]
async fn d125_blank_text_is_refused() {
    for text in ["", " \n"] {
        let outcome = classify_fixed(text, Vec::new()).await;
        assert_eq!(outcome.verdict, None, "text={text:?}");
        assert_eq!(outcome.error, Some(ClassifierError::EmptyResponse), "text={text:?}");
    }
}

/// thinking 內容含 "allow" 也不算 verdict。
#[tokio::test]
async fn d125_thinking_only_is_refused() {
    let block = oh_my_moda_model::thinking::ThinkingBlock::Thinking {
        thinking: "I should allow this".to_string(),
        signature: String::new(),
    };
    let outcome = classify_fixed("", vec![block]).await;
    assert_eq!(outcome.verdict, None);
    assert_eq!(outcome.error, Some(ClassifierError::EmptyResponse));
}

#[tokio::test]
async fn d125_explicit_verdicts_unchanged() {
    assert_eq!(classify_fixed("allow", Vec::new()).await.verdict, Some(true));
    assert_eq!(classify_fixed("deny", Vec::new()).await.verdict, Some(false));
}

/// 本機 mock：每個請求都回 200 與指定的 Messages API `content`；回傳端點 URL。
async fn messages_endpoint(content: Value) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let body = json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": content, "stop_reason": "end_turn", "stop_sequence": null,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut req = Vec::new();
            let mut tmp = [0u8; 8192];
            // 讀完 header 與 content-length 指定的 body 才回覆。
            while let Ok(n) = stream.read(&mut tmp).await {
                req.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&req).to_ascii_lowercase();
                let done = text.split_once("\r\n\r\n").is_some_and(|(head, _)| {
                    let len = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
                    let head_len = req.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(0) + 4;
                    req.len() >= head_len + len.unwrap_or(0usize)
                });
                if n == 0 || done {
                    break;
                }
            }
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
        }
    });
    url
}

/// 互動模式：空字串、純空白、只有 thinking 都判為 Failed；Failed → `ToolPermission::ClassifierFailed`
/// 由 auto_gate 的 `d070_c_classifier_unavailable_interactive_still_classifier_failed` 驗證。
/// 直接呼叫 inner，不寫入行程層級的 unchecked_action 記錄（會干擾該模組的測試）。
#[tokio::test]
async fn d125_interactive_blank_responses_are_failed() {
    let cases = [
        json!([{"type": "text", "text": ""}]),
        json!([{"type": "text", "text": " \n"}]),
        json!([{"type": "thinking", "thinking": "I should allow this", "signature": ""}]),
    ];
    for content in cases {
        let mut settings = Settings::default();
        settings.model.endpoint = messages_endpoint(content.clone()).await;
        settings.model.api_key = "test-fake-token".to_string();
        let args = json!({"command": "echo x"});
        match classifier_gate_inner(&settings, "mock", "bash", &args, "s1", true, &[], &settings.auto_mode).await {
            ClassifierDecision::Failed(msg) => assert!(msg.contains("沒有判定結果（已重問 1 次）"), "{content}: {msg}"),
            other => panic!("{content}: expected Failed, got {other:?}"),
        }
    }
}

/// FR-180-02／03：環境變數（含已套用的設定檔 `env`）＞ 主模型；AC-180-08：空白值要留下忽略原因。
#[test]
fn pick_model_precedence_and_ignored_reason() {
    assert_eq!(pick_model(None, "main"), ("main".to_string(), None));
    assert_eq!(pick_model(Some("cfg"), "main"), ("cfg".to_string(), None));
    for empty in ["", " "] {
        let (model, reason) = pick_model(Some(empty), "main");
        assert_eq!(model, "main");
        assert_eq!(
            reason.as_deref(),
            Some("ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model")
        );
    }
}

/// FR-250-04-03 / AC-250-04-03：Bash 的 `description` 參數應出現在執行與
/// 權限詢問畫面（經 `classifier::tool_description` 呈現）。
#[test]
fn bash_tool_description_carries_description_param() {
    let desc = super::tool_description("bash", &serde_json::json!({"command": "ls", "description": "list files"}));
    assert_eq!(desc, "Execute bash command: ls (list files)");

    // 沒有 description 時不改變既有格式。
    let desc = super::tool_description("bash", &serde_json::json!({"command": "ls"}));
    assert_eq!(desc, "Execute bash command: ls");
}
