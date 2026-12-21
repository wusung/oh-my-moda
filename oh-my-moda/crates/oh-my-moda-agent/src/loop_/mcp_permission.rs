use super::*;
use crate::tool::Tool;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_model::traits::GenerationChunk;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::any::Any;

// ---------- FR-266 / AC-266-01：參數級 deny 規則阻擋符合條件的 mcp 呼叫 ----------

/// Mock model that issues one mcp call then answers.
struct McpMockModel {
    args: Value,
    called: AtomicUsize,
}

#[async_trait]
impl Model for McpMockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        if self.called.fetch_add(1, Ordering::SeqCst) == 0 {
            Ok(Generation {
                thinking: Vec::new(), usage: None,
                text: "call mcp".to_string(),
                tool_calls: vec![ToolCall {
                    id: "call_1".to_string(),
                    name: "mcp".to_string(),
                    args: self.args.clone(),
                }],
            })
        } else {
            Ok(Generation {
                thinking: Vec::new(), usage: None,
                text: "done".to_string(),
                tool_calls: Vec::new(),
            })
        }
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        let r#gen = self.generate(_prompt, _tools).await?;
        Ok(Box::pin(futures::stream::once(async move {
            Ok(GenerationChunk {
                thinking: None, text: Some(r#gen.text),
                tool_calls: Some(r#gen.tool_calls),
            })
        })))
    }
}

/// Test tool standing in for `mcp`: counts invocations.
struct McpCountingTool {
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for McpCountingTool {
    fn name(&self) -> &'static str { "mcp" }
    fn description(&self) -> &'static str { "Counts mcp invocations" }
    fn input_schema(&self) -> Value {
        json!({ "type": "object", "properties": { "operation": { "type": "string" }, "server_name": { "type": "string" }, "tool_name": { "type": "string" }, "tool_args": { "type": "object" } }, "required": ["operation"] })
    }
    async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(json!({ "ok": true }))
    }
    fn as_any(&self) -> &(dyn Any + 'static) { self }
}

#[tokio::test]
async fn test_mcp_parameter_level_deny_blocks_call() {
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::DontAsk;
    settings.permissions.prompts = PermissionPrompts::Deny;
    settings.permissions.deny = vec!["mcp__github__create_pull_request(repo:acme*)".to_string()];
    let settings = Arc::new(settings);

    let calls = Arc::new(AtomicUsize::new(0));
    let mut tools = HashMap::new();
    tools.insert(
        "mcp".to_string(),
        Arc::new(McpCountingTool { calls: calls.clone() }) as Arc<dyn Tool>,
    );
    let mock_model = McpMockModel {
        args: json!({
            "operation": "call_tool",
            "server_name": "github",
            "tool_name": "create_pull_request",
            "tool_args": {"repo": "acme-org", "title": "hi"}
        }),
        called: AtomicUsize::new(0),
    };

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must block the mcp call");
}

#[tokio::test]
async fn test_mcp_parameter_level_deny_blocks_in_bypass_permissions() {
    // BypassPermissions 下 deny 規則仍須生效（FR-153-05 / AC-266-01）。
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.prompts = PermissionPrompts::Deny;
    settings.permissions.deny = vec!["mcp__github__create_pull_request(repo:acme*)".to_string()];
    let settings = Arc::new(settings);

    let calls = Arc::new(AtomicUsize::new(0));
    let mut tools = HashMap::new();
    tools.insert(
        "mcp".to_string(),
        Arc::new(McpCountingTool { calls: calls.clone() }) as Arc<dyn Tool>,
    );
    let mock_model = McpMockModel {
        args: json!({
            "operation": "call_tool",
            "server_name": "github",
            "tool_name": "create_pull_request",
            "tool_args": {"repo": "acme-org", "title": "hi"}
        }),
        called: AtomicUsize::new(0),
    };

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must block even in BypassPermissions");
}

#[tokio::test]
async fn test_mcp_parameter_level_deny_non_matching_param_allows() {
    // 參數不符合時不應阻擋：BypassPermissions 預設放行，但 deny 規則仍生效。
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.prompts = PermissionPrompts::Deny;
    settings.permissions.deny = vec!["mcp__github__create_pull_request(repo:acme*)".to_string()];
    let settings = Arc::new(settings);

    let calls = Arc::new(AtomicUsize::new(0));
    let mut tools = HashMap::new();
    tools.insert(
        "mcp".to_string(),
        Arc::new(McpCountingTool { calls: calls.clone() }) as Arc<dyn Tool>,
    );
    let mock_model = McpMockModel {
        args: json!({
            "operation": "call_tool",
            "server_name": "github",
            "tool_name": "create_pull_request",
            "tool_args": {"repo": "other-org", "title": "hi"}
        }),
        called: AtomicUsize::new(0),
    };

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 1, "non-matching param should be allowed");
}

// ---------- FR-266-02 / AC-266-02：ask 規則命中時非互動預設拒絕 ----------

#[tokio::test]
async fn test_mcp_parameter_level_ask_denies_in_non_interactive() {
    // BypassPermissions 預設放行，但 ask/deny 規則仍生效（FR-153-05）。
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.prompts = PermissionPrompts::Deny;
    settings.permissions.ask = vec!["mcp__github__create_pull_request(repo:acme*)".to_string()];
    let settings = Arc::new(settings);

    let loop_ = AgenticLoop::new(
        Arc::new(McpMockModel {
            args: json!({}),
            called: AtomicUsize::new(0),
        }),
        HashMap::new(),
        settings.clone(),
    );
    let decision = loop_
        .permission_gate(
            "mcp",
            &json!({
                "operation": "call_tool",
                "server_name": "github",
                "tool_name": "create_pull_request",
                "tool_args": {"repo": "acme-org", "title": "hi"}
            }),
        )
        .await;
    let reason = match &decision {
        ToolPermission::Deny(reason) => reason.clone(),
        other => panic!("ask rule in non-interactive should deny"),
    };
    assert!(
        reason.contains("mcp__github__create_pull_request(repo:acme*)"),
        "deny reason should contain the ask rule text"
    );

    // 非 call_tool 操作不應被參數級規則攔截
    let decision2 = loop_
        .permission_gate(
            "mcp",
            &json!({
                "operation": "list_servers",
                "server_name": "github",
            }),
        )
        .await;
    assert!(matches!(decision2, ToolPermission::Allow), "list_servers should be allowed");
}
