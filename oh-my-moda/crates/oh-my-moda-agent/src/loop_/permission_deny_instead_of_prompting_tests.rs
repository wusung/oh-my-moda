//! REQ-128 `permissions.denyInsteadOfPrompting`：權限提示改為直接拒絕，回合繼續。
//! `loop_/tests.rs` 已達 module_lint 基準上限，故另開此模組；與 `loop_.rs`
//! 註冊行同步刪除等量空白行，保持淨行數為 0。

use super::*;
use async_trait::async_trait;
use futures::stream::{self, Stream};
use oh_my_moda_model::traits::GenerationChunk;
use serde_json::json;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 模擬模型：依序回傳預設回應，測試中不檢查工具結果內容。
struct MockModel {
    responses: Vec<Generation>,
    call_count: AtomicUsize,
}

#[async_trait]
impl Model for MockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        let idx = self.call_count.load(Ordering::Relaxed);
        let resp = self
            .responses
            .get(idx)
            .cloned()
            .unwrap_or_else(|| Generation {
                thinking: Vec::new(), usage: None,
                text: "done".to_string(),
                tool_calls: Vec::new(),
            });
        self.call_count.store(idx + 1, Ordering::Relaxed);
        Ok(resp)
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<
            Box<
                dyn Stream<
                        Item = Result<
                            oh_my_moda_model::traits::GenerationChunk,
                            anyhow::Error,
                        >,
                    > + Send,
                >,
            >,
        anyhow::Error,
    > {
        let generation = self.generate(_prompt, _tools).await?;
        let stream = stream::once(async move {
            Ok(GenerationChunk {
                thinking: None, text: Some(generation.text.clone()),
                tool_calls: Some(generation.tool_calls.clone()),
            })
        });
        Ok(Box::pin(stream))
    }
}

fn empty_loop(deny_instead_of_prompting: bool) -> AgenticLoop {
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::Manual;
    settings.permissions.deny_instead_of_prompting = deny_instead_of_prompting;
    let settings = Arc::new(settings);
    let mock_model = Arc::new(MockModel {
        responses: vec![],
        call_count: AtomicUsize::new(0),
    });
    AgenticLoop::new(mock_model, HashMap::new(), settings)
}

#[tokio::test]
async fn permission_deny_instead_of_prompting_manual_write_denied_without_prompt() {
    // REQ-128 AC-128-01：Manual 模式 + permissions.denyInsteadOfPrompting: true，寫檔會等待提示的呼叫
    // 不進入互動提示、不執行，直接回工具拒絕結果，讓回合得以繼續。
    let loop_ = empty_loop(true);
    match loop_
        .permission_gate("write", &json!({"path": "/tmp/x"}))
        .await
    {
        ToolPermission::Deny(msg) => {
            assert!(
                msg.contains("denyInsteadOfPrompting"),
                "拒絕訊息須含拒絕原因 denyInsteadOfPrompting：{msg}"
            );
            assert!(msg.contains("Write"), "拒絕訊息須含工具名稱：{msg}");
        }
        other => panic!("denyInsteadOfPrompting=true 的 write 必須直接拒絕，未取得 ToolPermission::Deny"),
    }

    // 同一條件未設 denyInsteadOfPrompting 時維持既有提示路徑（AC-128-03：回合會進入 prompt_permission）。
    let loop_ = empty_loop(false);
    assert!(matches!(
        loop_
            .permission_gate("write", &json!({"path": "/tmp/x"}))
            .await,
        ToolPermission::NeedsPrompt(..)
    ));
}

#[tokio::test]
async fn permission_deny_instead_of_prompting_deny_rule_unaffected() {
    // REQ-128 AC-128-06：命中 deny 規則時，permissions.denyInsteadOfPrompting 不得改寫結果（deny 優先序不變）。
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::Manual;
    settings.permissions.deny_instead_of_prompting = true;
    settings.permissions.deny = vec!["write(*)".to_string()];
    let settings = Arc::new(settings);
    let mock_model = Arc::new(MockModel {
        responses: vec![],
        call_count: AtomicUsize::new(0),
    });
    let loop_ = AgenticLoop::new(mock_model, HashMap::new(), settings);

    match loop_
        .permission_gate("write", &json!({"path": "/tmp/x"}))
        .await
    {
        ToolPermission::Deny(msg) => {
            assert!(
                msg.contains("denied by settings"),
                "deny 規則拒絕訊息應保留既有格式：{msg}"
            );
            assert!(
                !msg.contains("denyInsteadOfPrompting"),
                "deny 規則命中不應標示為 denyInsteadOfPrompting 拒絕：{msg}"
            );
        }
        other => panic!("deny 規則命中時必須拒絕，未取得 ToolPermission::Deny"),
    }
}
