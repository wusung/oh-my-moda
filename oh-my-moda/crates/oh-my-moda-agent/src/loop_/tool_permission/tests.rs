//! FR-189-13 `auto` 欄（REGRESS-37f7cf48f Q3）：`Tool::auto_ask` 回傳時，auto 模式一律詢問、不送分類器。

use super::*;
use crate::tool::{Loss, Tool};
use oh_my_moda_config::settings::{PermissionMode, Settings};
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::json;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        anyhow::bail!("model is not used by the permission gate")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("model is not used by the permission gate")
    }
}

/// 需要權限、而且 `auto_ask` 回傳說明的假工具（對應 7e、7f）。
struct AutoAskTool(Option<&'static str>);

#[async_trait]
impl Tool for AutoAskTool {
    fn name(&self) -> String {
        "FakeWorktree".to_string()
    }
    fn description(&self) -> String {
        "fake worktree tool".to_string()
    }
    async fn invoke(&self, _: Value) -> anyhow::Result<Value> {
        Ok(json!({}))
    }
    fn as_any(&self) -> &(dyn std::any::Any + 'static) {
        self
    }
    fn auto_ask(&self, _: &Value) -> Option<Loss> {
        self.0.map(|text| Loss { text: text.into(), detail: String::new(), always_ask: false })
    }
}

fn loop_with_tool(mode: PermissionMode, tool: AutoAskTool) -> AgenticLoop {
    let tools = HashMap::from([("FakeWorktree".to_string(), Arc::new(tool) as Arc<dyn Tool>)]);
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    // 分類器端點指向關閉的埠：若送出分類器請求，結果會是 ClassifierFailed，測試即失敗。
    settings.model.endpoint = "http://127.0.0.1:9".to_string();
    AgenticLoop::new(Arc::new(NoModel), tools, Arc::new(settings))
}

#[tokio::test]
async fn auto_ask_is_answered_by_user_without_classifier() {
    let loop_ = loop_with_tool(PermissionMode::Auto, AutoAskTool(Some("worktree change")));
    let gate = loop_.permission_gate("FakeWorktree", &json!({})).await;
    assert!(matches!(gate, ToolPermission::AutoAsk(ref l) if l.text == "worktree change"), "{gate:?}");
}

#[tokio::test]
async fn auto_ask_does_not_apply_outside_auto_mode() {
    let loop_ = loop_with_tool(PermissionMode::Manual, AutoAskTool(Some("worktree change")));
    let gate = loop_.permission_gate("FakeWorktree", &json!({})).await;
    assert!(matches!(gate, ToolPermission::NeedsPrompt(..)), "{gate:?}");
}

#[tokio::test]
async fn no_auto_ask_keeps_auto_classifier_path() {
    let loop_ = loop_with_tool(PermissionMode::Auto, AutoAskTool(None));
    let gate = loop_.permission_gate("FakeWorktree", &json!({})).await;
    assert!(matches!(gate, ToolPermission::ClassifierFailed(_)), "{gate:?}");
}
