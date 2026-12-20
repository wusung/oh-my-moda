//! D-070：Auto 模式＋`--permission-prompts auto` 不走分類器；分類器拒絕／不可用如實說明。

use super::*;
use crate::loop_::AgenticLoop;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

/// 不應被呼叫的模型（permission_gate 不經主模型）。
struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("NoModel: not expected to be called")
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("NoModel: not expected to be called")
    }
}

fn auto_loop(prompts: PermissionPrompts, deny: &[&str]) -> AgenticLoop {
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::Auto;
    settings.permissions.prompts = prompts;
    settings.permissions.deny = deny.iter().map(|s| s.to_string()).collect();
    // 分類器端點指向關閉的本機埠：若誤走分類器會「不可用」→ 非 TTY Deny。
    settings.model.endpoint = "http://127.0.0.1:9".to_string();
    AgenticLoop::new(Arc::new(NoModel), HashMap::new(), Arc::new(settings))
}

fn stub_deny() -> impl Future<Output = ClassifierDecision> {
    async { ClassifierDecision::Deny("permission denied by classifier (model stub): bash(echo hello)".to_string()) }
}

#[tokio::test]
async fn d070_a_explicit_prompts_auto_skips_classifier() {
    let classify = async { panic!("classifier must not be consulted with --permission-prompts auto") };
    assert!(matches!(gate(PermissionPrompts::Auto, false, classify).await, ToolPermission::Allow));
    let loop_ = auto_loop(PermissionPrompts::Auto, &[]);
    let got = loop_.permission_gate("bash", &json!({"command": "echo hello"})).await;
    assert!(matches!(got, ToolPermission::Allow), "Auto＋明示 prompts=auto 應直接放行：{got:?}");
}

#[tokio::test]
async fn d070_b_classifier_deny_explains_reason_and_override() {
    for prompts in [PermissionPrompts::User, PermissionPrompts::Deny] {
        match gate(prompts, false, stub_deny()).await {
            ToolPermission::Deny(msg) => {
                assert!(msg.contains("分類器拒絕") && msg.contains("bash(echo hello)"), "{msg}");
                assert!(msg.contains("--permission-mode bypassPermissions") && msg.contains("acceptEdits"), "{msg}");
            }
            other => panic!("expected Deny, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn d070_b_classifier_unavailable_falls_back_to_allow() {
    // 分類器不可用時，非互動不應封鎖操作（D-105）；Auto mode 已放行，deny 規則已先行執行。
    let failed1 = async { ClassifierDecision::Failed("classifier unavailable".to_string()) };
    assert!(matches!(
        gate(PermissionPrompts::Deny, false, failed1).await,
        ToolPermission::Allow
    ));
    let failed2 = async { ClassifierDecision::Failed("classifier unavailable".to_string()) };
    assert!(matches!(
        gate(PermissionPrompts::User, false, failed2).await,
        ToolPermission::Allow
    ));
}

#[tokio::test]
async fn d070_c_classifier_unavailable_interactive_still_classifier_failed() {
    let failed = async { ClassifierDecision::Failed("x".to_string()) };
    assert!(matches!(
        gate(PermissionPrompts::User, true, failed).await,
        ToolPermission::ClassifierFailed(_)
    ));
}

#[tokio::test]
async fn d070_c_deny_rule_still_wins_with_prompts_auto() {
    let loop_ = auto_loop(PermissionPrompts::Auto, &["write(*)"]);
    match loop_.permission_gate("write", &json!({"path": "/tmp/d070-x"})).await {
        ToolPermission::Deny(msg) => assert!(msg.contains("denied by settings"), "{msg}"),
        other => panic!("deny 規則在明示 prompts=auto 下仍須拒絕：{other:?}"),
    }
}
