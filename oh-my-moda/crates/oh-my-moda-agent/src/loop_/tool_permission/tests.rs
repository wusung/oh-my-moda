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

/// 以 `settings` 判定一次 Bash 呼叫；分類器端點關閉。
pub(in crate::loop_) async fn gate_with(mut settings: Settings, args: Value) -> ToolPermission {
    settings.model.endpoint = "http://127.0.0.1:9".to_string();
    AgenticLoop::new(Arc::new(NoModel), HashMap::new(), Arc::new(settings)).permission_gate("bash", &args).await
}

/// 分類器端點關閉：`ClassifierFailed` 表示送了分類器，`Allow` 表示沒有送。
async fn bash_gate(mode: PermissionMode, allow: &[&str], command: &str) -> ToolPermission {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.permissions.allow = allow.iter().map(|rule| rule.to_string()).collect();
    gate_with(settings, json!({ "command": command })).await
}

/// FR-289-05 b：過寬的規則視為不存在。複合命令只要有一段靠過寬的規則，就要送分類器。
#[tokio::test]
async fn broad_rules_do_not_count_in_auto_mode() {
    let compound = "git gc && python3 x.py";
    let sent: [(&[&str], &str); 4] = [
        (&["Bash"], "python3 x.py"),
        (&["Bash(python3 *)"], "python3 x.py"),
        (&["Bash(git *)", "Bash(python3 *)"], compound),
        (&["Bash(python3 *)", "Bash(git *)"], compound),
    ];
    for (allow, command) in sent {
        let gate = bash_gate(PermissionMode::Auto, allow, command).await;
        assert!(matches!(gate, ToolPermission::ClassifierFailed(_)), "{allow:?} {command}: {gate:?}");
        // 對照：同一組規則在 Manual 模式放行
        let gate = bash_gate(PermissionMode::Manual, allow, command).await;
        assert!(matches!(gate, ToolPermission::Allow), "manual {allow:?} {command}: {gate:?}");
    }
    let runs: [(&[&str], &str); 3] =
        [(&["Bash", "Bash(git *)"], "git gc"), (&["Bash(git *)", "Bash(python3 x.py *)"], compound), (&[], "mkdir d133-new")];
    for (allow, command) in runs {
        let gate = bash_gate(PermissionMode::Auto, allow, command).await;
        assert!(matches!(gate, ToolPermission::Allow), "{allow:?} {command}: {gate:?}");
    }
}
