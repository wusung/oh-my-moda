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
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::Settings;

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
    fn name(&self) -> String { "mcp".to_string() }
    fn description(&self) -> String { "Counts mcp invocations".to_string() }
    fn input_schema(&self) -> Value {
        json!({ "type": "object", "properties": { "operation": { "type": "string" }, "server_name": { "type": "string" }, "tool_name": { "type": "string" }, "tool_args": { "type": "object" } }, "required": ["operation"] })
    }
    async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(json!({ "ok": true }))
    }
    fn as_any(&self) -> &(dyn Any + 'static) { self }
}

// SA-305：個別 mcp__<server>__<tool> 與通用 mcp 工具的參數級規則判定。
// 回傳規則決策（未含 accept-program 閘門，由呼叫端再套用 accepted_program_gate::apply）。
pub(super) fn mcp_rule_decision(
    tool_name: &str,
    tool_args: &Value,
    settings: &Settings,
    registered: Option<&Arc<dyn Tool>>,
) -> RuleDecision {
    let allow = &settings.permissions.allow;
    let ask = &settings.permissions.ask;
    let deny = &settings.permissions.deny;
    if tool_name == "mcp" {
        // 通用 mcp 工具：從參數取得 server/tool，套用參數級規則（SA-117 / SA-272）。
        oh_my_moda_config::permission_rules::evaluate_mcp_for_tool_args(allow, ask, deny, tool_args)
    } else if let Some(rest) = tool_name.strip_prefix("mcp__") {
        // 個別 mcp__<server>__<tool> 工具：server/tool 已編碼在名稱中，套用參數級規則（SA-272 不退步）。
        // server 名可含 `__`，以已註冊工具的 server 為準（FR-287-09）；未註冊時取第一個 `__` 之前。
        let known = registered.and_then(|t| t.as_any().downcast_ref::<crate::tool::mcp::McpServerTool>());
        let server = known.map(|t| oh_my_moda_config::mcp_names::normalize(t.server()));
        let split = server.as_deref().and_then(|s| Some((s, rest.strip_prefix(s)?.strip_prefix("__")?)));
        let (server, tool) = split.or_else(|| rest.split_once("__")).unwrap_or((rest, ""));
        oh_my_moda_config::permission_rules::evaluate_mcp_rules(allow, ask, deny, server, tool, tool_args)
    } else {
        RuleDecision::Unmatched
    }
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

// ---------- SA-305：個別工具與通用工具名的 deny ----------

#[tokio::test]
async fn individual_tool_names_follow_the_same_rules() {
    let decide = |deny: &str, name: &str, args: Value| {
        let mut settings = Settings::default();
        settings.permissions.deny = vec![deny.to_string()];
        mcp_rule_decision(name, &args, &settings, None)
    };
    let hit = |d: RuleDecision| matches!(d, RuleDecision::Deny(_));
    assert!(hit(decide("mcp__my.srv__get data", "mcp__my_srv__get_data", json!({}))));
    assert!(hit(decide("mcp__a__b", "mcp__a__b__c", json!({}))));
    assert!(hit(decide("mcp__s__t(q:secret*)", "mcp__s__t", json!({"q": "secret1"}))));
    assert!(!hit(decide("mcp__s__t(q:secret*)", "mcp__s__t", json!({"q": "ok"}))));
}
