use super::*;
mod recent_context;
use crate::system_reminder;
use crate::tool::mcp::SECTION_SLOT;
use oh_my_moda_model::traits::{Generation, Model, ToolCall};
use serde_json::{json, Value};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use futures::Stream;
use std::pin::Pin;
use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
pub(super) struct MockModel {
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
        if idx < self.responses.len() {
            let resp = self.responses[idx].clone();
            self.call_count.store(idx + 1, Ordering::Relaxed);
            Ok(resp)
        } else {
            Ok(Generation {
    thinking: Vec::new(), usage: None,
                text: "I'm not sure how to help with that.".to_string(),
                tool_calls: Vec::new(),
            })
        }
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        // For simplicity, we'll just convert our generate response to a stream
        let generation = self.generate(_prompt, _tools).await?;
        let stream = futures::stream::once(async move { Ok(oh_my_moda_model::traits::GenerationChunk {
            thinking: None, text: Some(generation.text),
            tool_calls: Some(generation.tool_calls),
        }) });
        Ok(Box::pin(stream))
    }
}
struct TestTool;
#[async_trait]
impl Tool for TestTool {
    fn name(&self) -> String {
        "test_tool".to_string()
    }
    fn description(&self) -> String {
        "A test tool for verification".to_string()
    }
    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "input": {
                    "type": "string",
                    "description": "Input to process"
                }
            },
            "required": ["input"]
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
    let input = args.get("input")
        .and_then(|v| v.as_str())
        .unwrap_or("default");
    Ok(json!({
        "result": format!("Processed: {}", input),
        "tool": "test_tool"
    }))
}
fn as_any(&self) -> &(dyn Any + 'static) {
    self
}
}
#[tokio::test]
async fn test_tool_calling_flow() {
    let mock_model = MockModel {
        responses: vec![
            Generation {
    thinking: Vec::new(), usage: None,
                text: "I'll use the test tool to process this input.".to_string(),
                tool_calls: vec![ToolCall {
                    id: "call_1".to_string(),
                    name: "test_tool".to_string(),
                    args: json!({ "input": "hello world" }),
                }],
            },
            Generation {
    thinking: Vec::new(), usage: None,
                text: "The test tool processed 'hello world' and returned: Processed: hello world".to_string(),
                tool_calls: Vec::new(),
            }
        ],
        call_count: AtomicUsize::new(0),
    };
    // Create agentic loop with mock model and test tool
    let mut tools = HashMap::new();
    tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);
    // Create default settings with no permission prompts
    let mut settings_mut = Settings::default();
    settings_mut.permissions.mode = PermissionMode::DontAsk;
    let settings = Arc::new(settings_mut);
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());
    // Run the agentic loop
    let result = loop_.run("Please use the test tool to process 'hello world'.".to_string(), None).await;
    // Verify the result
    assert!(result.is_ok());
    let final_text = result.unwrap();
    // Check that the final answer incorporates the tool result
    assert!(final_text.contains("Processed: hello world"));
    assert!(final_text.contains("test tool"));
}
fn gate_requires_prompt(g: ToolPermission) -> bool {
    matches!(g, ToolPermission::NeedsPrompt(..))
}
fn gate_is_allow(g: ToolPermission) -> bool {
    matches!(g, ToolPermission::Allow)
}
fn gate_is_deny(g: ToolPermission) -> bool {
    matches!(g, ToolPermission::Deny(_))
}
fn loop_with_mode(mode: PermissionMode) -> AgenticLoop {
    let tools = HashMap::from([("read".to_string(), Arc::new(crate::tool::ReadTool) as Arc<dyn Tool>)]); // D-067：登記真的 read（requires_permission=false）
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    // Auto mode：分類器端點指向關閉的本機埠（不受 ANTHROPIC_* 環境變數影響）。
    settings.model.endpoint = "http://127.0.0.1:9".to_string();
    let settings = Arc::new(settings);
    let mock_model = MockModel {
        responses: vec![Generation {
    thinking: Vec::new(), usage: None,
            text: "Test response".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    AgenticLoop::new(Arc::new(mock_model), tools, settings)
}

#[tokio::test]
async fn test_permission_checking() {
    let loop_ = loop_with_mode(PermissionMode::Manual);
    assert!(gate_requires_prompt(loop_.permission_gate("bash", &json!({"command": "ls /tmp"})).await));
    assert!(gate_requires_prompt(loop_.permission_gate("write", &json!({"path": "/tmp/x"})).await));
    assert!(gate_requires_prompt(loop_.permission_gate("read", &json!({"path": "/tmp/x"})).await)); // D-067：cwd 外唯讀回 Prompt（/tmp/x 不在 cwd 內）
    let loop_ = loop_with_mode(PermissionMode::AcceptEdits);
    for t in ["write", "edit"] { assert!(gate_is_allow(loop_.permission_gate(t, &json!({"path": "d066-x"})).await)); } // D-066：cwd 內放行
    for t in ["write", "edit"] { assert!(gate_requires_prompt(loop_.permission_gate(t, &json!({"path": "/tmp/x"})).await)); } // cwd 外需核准
    assert!(gate_requires_prompt(loop_.permission_gate("read", &json!({"path": "/tmp/x"})).await)); // D-067：cwd 外唯讀回 Prompt（/tmp/x 不在 cwd 內）
    assert!(gate_requires_prompt(loop_.permission_gate("bash", &json!({"command": "curl http://example.com"})).await));
    let cwd = std::env::current_dir().unwrap();
    let fs_cmd = json!({"command": "mkdir -p ./sa153-test-dir"});
    assert!(gate_is_allow(loop_.permission_gate("bash", &fs_cmd).await), "fs 指令 cwd 內應放行（cwd={:?}）", cwd);
    let loop_ = loop_with_mode(PermissionMode::BypassPermissions);
    // SA-254 / REQ-248：系統破壞指令（rm -rf /）由安全政策預設拒絕，
    // 不受 BypassPermissions 影響（hard boundary，FR-248-03）。
    assert!(gate_is_deny(loop_.permission_gate("bash", &json!({"command": "rm -rf /"})).await));
    assert!(gate_is_allow(loop_.permission_gate("write", &json!({"path": "/tmp/x"})).await));
    // NFR-248-01：安全政策的 Deny 訊息不得回顯完整命令，避免洩漏金鑰、token（SA-254）。
    let msg = match loop_
        .permission_gate("bash", &json!({"command": "rm -rf / --key=secret-token-123"}))
        .await
    {
        ToolPermission::Deny(m) => m,
        other => panic!("expected Deny for destructive command, got {other:?}"),
    };
    assert!(!msg.contains("rm -rf /"), "拒絕訊息回顯完整命令：{msg}");
    assert!(!msg.contains("secret-token-123"), "拒絕訊息洩漏憑證：{msg}");
    let loop_ = loop_with_mode(PermissionMode::DontAsk);
    assert!(gate_is_deny(loop_.permission_gate("bash", &json!({"command": "touch x"})).await));
    assert!(gate_is_deny(loop_.permission_gate("write", &json!({"path": "/tmp/x"})).await));
    let loop_ = loop_with_mode(PermissionMode::Plan);
    assert!(gate_requires_prompt(loop_.permission_gate("bash", &json!({"command": "touch x"})).await));
    assert!(gate_requires_prompt(loop_.permission_gate("write", &json!({"path": "/tmp/x"})).await));
    assert!(gate_requires_prompt(loop_.permission_gate("read", &json!({"path": "/tmp/x"})).await)); // D-067：cwd 外唯讀回 Prompt（/tmp/x 不在 cwd 內）
    let loop_ = loop_with_mode(PermissionMode::Auto);
    // 分類器端點不可用：Auto mode 分類器失敗回傳 ClassifierFailed（fail-closed，FR-180-05 / SA-133）。
    assert!(matches!(loop_.permission_gate("bash", &json!({"command": "curl x"})).await, ToolPermission::ClassifierFailed(_)));
    assert!(matches!(loop_.permission_gate("write", &json!({"path": "/tmp/x"})).await, ToolPermission::ClassifierFailed(_)));
}

#[tokio::test]
async fn test_tool_description() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel {
        responses: vec![Generation {
    thinking: Vec::new(), usage: None,
            text: "Test response".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let _loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());
    // Test bash tool description
    let bash_args = json!({ "command": "ls -la" });
    let desc = crate::classifier::tool_description("bash", &bash_args);
    assert_eq!(desc, "Execute bash command: ls -la");

    // Test write tool description
    let write_args = json!({ "path": "/tmp/test.txt" });
    let desc = crate::classifier::tool_description("write", &write_args);
    assert_eq!(desc, "Write to file: /tmp/test.txt");

    // Test edit tool description
    let edit_args = json!({ "path": "/tmp/test.txt" });
    let desc = crate::classifier::tool_description("edit", &edit_args);
    assert_eq!(desc, "Edit file: /tmp/test.txt");

    // Test unknown tool description
    let desc = crate::classifier::tool_description("unknown_tool", &json!({}));
    assert_eq!(desc, "Execute tool: unknown_tool");
}

#[tokio::test]
async fn test_permission_prompts_auto_approves() {
    let tools = HashMap::new();
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Auto;
    let settings = Arc::new(settings);
    let mock_model = MockModel {
        responses: vec![],
        call_count: AtomicUsize::new(0),
    };
    let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

    assert!(matches!(loop_.answer_prompt(&ToolCall { id: "t1".into(), name: "bash".into(), args: json!({}) }, None, "ls", Default::default()).await.unwrap(), super::prompt_answer::PromptAnswer::Allow(None)));
}

#[tokio::test]
async fn test_permission_prompts_deny_denies() {
    let tools = HashMap::new();
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Deny;
    let settings = Arc::new(settings);
    let mock_model = MockModel {
        responses: vec![],
        call_count: AtomicUsize::new(0),
    };
    let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

    assert!(matches!(loop_.answer_prompt(&ToolCall { id: "t1".into(), name: "bash".into(), args: json!({}) }, None, "ls", Default::default()).await.unwrap(), super::prompt_answer::PromptAnswer::Deny(m) if m.contains("denied automatically")));
}

// --- Hook integration tests (BOOT-3) ---

fn hook_settings(event: &str, matcher: &str, command: &str) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::DontAsk;
    settings.permissions.prompts = PermissionPrompts::Deny;
    // SA-153：DontAsk 未命中 allow 規則一律拒絕；此處需該工具先通過權限閘門，
    // 才能測試 hook 路徑，故允許 Bash 全部命令。
    settings.permissions.allow = vec!["Bash(*)".to_string()];
    settings.hooks.hooks.insert(
        event.to_string(),
        vec![oh_my_moda_config::settings::HookMatcher {
            matcher: matcher.to_string(),
            hooks: vec![oh_my_moda_config::settings::HookCommand {
                command: command.to_string(),
                ..Default::default()
            }],
        }],
    );
    settings
}

/// Test tool standing in for `bash`: counts invocations, takes a `command` arg.
struct CountingTool {
    calls: std::sync::Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for CountingTool {
    fn name(&self) -> String { "bash".to_string() }
    fn description(&self) -> String { "Counts invocations".to_string() }
    fn input_schema(&self) -> Value {
        json!({ "type": "object", "properties": { "command": { "type": "string" } }, "required": ["command"] })
    }
    async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(json!({ "ok": true }))
    }
    fn as_any(&self) -> &(dyn Any + 'static) { self }
}

pub(super) fn counting_tool_setup() -> (HashMap<String, Arc<dyn Tool>>, std::sync::Arc<AtomicUsize>) {
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let mut tools = HashMap::new();
    tools.insert(
        "bash".to_string(),
        Arc::new(CountingTool { calls: calls.clone() }) as Arc<dyn Tool>,
    );
    (tools, calls)
}

pub(super) fn tool_call_model(tool_name: &str, args: Value) -> MockModel {
    MockModel {
        responses: vec![
            Generation {
    thinking: Vec::new(), usage: None,
                text: "calling the tool".to_string(),
                tool_calls: vec![ToolCall {
                    id: "call_1".to_string(),
                    name: tool_name.to_string(),
                    args,
                }],
            },
            Generation {
    thinking: Vec::new(), usage: None,
                text: "done".to_string(),
                tool_calls: Vec::new(),
            },
        ],
        call_count: AtomicUsize::new(0),
    }
}

#[tokio::test]
async fn test_pre_tool_use_hook_allow_executes_tool() {
    let settings = Arc::new(hook_settings("PreToolUse", "*", "exit 0"));
    let (tools, calls) = counting_tool_setup();
    let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 1, "tool must execute when the hook allows");
}

#[tokio::test]
async fn test_pre_tool_use_hook_deny_blocks_tool_execution() {
    // exit 2 -> fail-closed deny; tool must NOT execute; loop continues.
    let settings = Arc::new(hook_settings("PreToolUse", "*", "echo '已攔截' >&2; exit 2"));
    let (tools, calls) = counting_tool_setup();
    let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok(), "loop continues after deny: {result:?}");
    assert_eq!(calls.load(Ordering::SeqCst), 0, "denied tool must not execute");
}

#[tokio::test]
async fn test_pre_tool_use_hook_unexpected_failure_is_non_blocking() {
    // D-075: exit 1 is a hook failure, not a decision; the tool still runs.
    let settings = Arc::new(hook_settings("PreToolUse", "*", "exit 1"));
    let (tools, calls) = counting_tool_setup();
    let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 1, "failing hook must not block the tool");
}

#[tokio::test]
async fn test_pre_tool_use_hook_stdout_deny_json_blocks_tool() {
    let settings = Arc::new(hook_settings(
        "PreToolUse",
        "Bash",
        r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}'"#,
    ));
    let (tools, calls) = counting_tool_setup();
    let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn test_settings_deny_rule_blocks_tool() {
    // Settings deny rule (BOOT-3 A7): exact pattern match on the command arg
    let mut base = hook_settings("PreToolUse", "*", "exit 0");
    base.permissions.deny = vec!["Bash(git stash)".to_string()];
    let settings = Arc::new(base);
    let (tools, calls) = counting_tool_setup();
    let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must block the tool");
}

#[tokio::test]
async fn test_settings_deny_rule_wins_over_auto_prompts() {
    // A7: deny wins even when permission prompts are auto.
    let mut base = hook_settings("PreToolUse", "*", "exit 0");
    base.permissions.prompts = PermissionPrompts::Auto;
    base.permissions.deny = vec!["Bash(git stash)".to_string()];
    let settings = Arc::new(base);
    let (tools, calls) = counting_tool_setup();
    let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must win over auto prompts");
}

#[tokio::test]
async fn test_tool_invoke_failure_continues_loop() {
    // Tool invocation failure is reported to the model as an error tool_result; the loop continues.
    struct FailingTool;
    #[async_trait]
    impl Tool for FailingTool {
        fn name(&self) -> String { "failing_tool".to_string() }
        fn description(&self) -> String { "A tool that always fails".to_string() }
        fn input_schema(&self) -> Value {
            json!({ "type": "object", "properties": {}, "required": [] })
        }
        async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
            Err(anyhow::anyhow!("Tool failed intentionally"))
        }
        fn as_any(&self) -> &(dyn Any + 'static) { self }
    }

    let mut tools = HashMap::new();
    tools.insert("failing_tool".to_string(), Arc::new(FailingTool) as Arc<dyn Tool>);
    let settings = Arc::new(Settings::default());
    let mock_model = tool_call_model("failing_tool", json!({}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_unknown_tool_continues_loop() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = tool_call_model("non_existent_tool", json!({}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
}

#[test]
fn test_permission_prompts_from_str_value() {
    assert_eq!(PermissionPrompts::from_str_value("user").unwrap(), PermissionPrompts::User);
    assert_eq!(PermissionPrompts::from_str_value("auto").unwrap(), PermissionPrompts::Auto);
    assert_eq!(PermissionPrompts::from_str_value("deny").unwrap(), PermissionPrompts::Deny);
    // Case-insensitive
    assert_eq!(PermissionPrompts::from_str_value("AUTO").unwrap(), PermissionPrompts::Auto);
    // Invalid value rejected with a helpful message
    let err = PermissionPrompts::from_str_value("bogus").unwrap_err();
    assert!(err.contains("bogus"));
    assert!(err.contains("host"));
    assert!(err.contains("none"));
}

#[test]
fn format_messages_serializes_arguments_to_json_string() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
    let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

    let messages = vec![Generation {
    thinking: Vec::new(), usage: None,
        text: "calling tool".to_string(),
        tool_calls: vec![ToolCall {
            id: "call_1".to_string(),
            name: "test_tool".to_string(),
            args: json!({"path": "/tmp", "n": 3}),
        }],
    }];
    let out = loop_.format_messages_for_openai(&messages);
    let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
    let arguments = &parsed[0]["tool_calls"][0]["function"]["arguments"];
    assert!(arguments.is_string(), "arguments must be a JSON string, got: {arguments}");
    let round_tripped: Value = serde_json::from_str(arguments.as_str().unwrap()).unwrap();
    assert_eq!(round_tripped, json!({"path": "/tmp", "n": 3}));
}

#[test]
fn format_messages_keeps_string_arguments_verbatim() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
    let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

    let raw = "{\"already\":\"a json string\"}".to_string();
    let messages = vec![Generation {
    thinking: Vec::new(), usage: None,
        text: "calling tool".to_string(),
        tool_calls: vec![ToolCall {
            id: "call_2".to_string(),
            name: "test_tool".to_string(),
            args: Value::String(raw.clone()),
        }],
    }];
    let out = loop_.format_messages_for_openai(&messages);
    let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
    let arguments = &parsed[0]["tool_calls"][0]["function"]["arguments"];
    assert_eq!(arguments.as_str().unwrap(), raw, "string args must not be double-encoded");
}

#[test]
fn format_messages_with_system_prompt() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    loop_.system_prompt = Some("You are a helpful assistant.".to_string());

    let messages = vec![
        Generation {
    thinking: Vec::new(), usage: None,
            text: "You are a helpful assistant.".to_string(),
            tool_calls: Vec::new(),
        },
        Generation {
    thinking: Vec::new(), usage: None,
            text: "Hello, how are you?".to_string(),
            tool_calls: Vec::new(),
        },
    ];
    let out = loop_.format_messages_for_openai(&messages);
    let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
    assert_eq!(parsed[0]["role"], "system");
    assert_eq!(parsed[0]["content"], "You are a helpful assistant.");
    assert_eq!(parsed[1]["role"], "user");
    assert_eq!(parsed[1]["content"], "Hello, how are you?");
}

#[test]
fn format_messages_without_system_prompt() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
    let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

    let messages = vec![Generation {
    thinking: Vec::new(), usage: None,
        text: "Hello, how are you?".to_string(),
        tool_calls: Vec::new(),
    }];
    let out = loop_.format_messages_for_openai(&messages);
    let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
    assert_eq!(parsed[0]["role"], "user");
    assert_eq!(parsed[0]["content"], "Hello, how are you?");
}

// --- D-005: no-progress detection & configurable iteration limit ---

pub(super) static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(super) fn allow_bash_settings() -> Arc<Settings> {
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::DontAsk;
    s.permissions.allow = vec!["Bash(*)".to_string()];
    Arc::new(s)
}

fn repeated_tool_call_model(tool_name: &str, args: Value, repeats: usize) -> MockModel {
    let responses = (0..repeats)
        .map(|i| Generation {
            thinking: Vec::new(), usage: None,
            text: format!("calling {i}"),
            tool_calls: vec![ToolCall {
                id: format!("call_{i}"),
                name: tool_name.to_string(),
                args: args.clone(),
            }],
        })
        .collect();
    MockModel { responses, call_count: AtomicUsize::new(0) }
}

fn distinct_tool_call_model(tool_name: &str, n: usize) -> MockModel {
    let responses = (0..n)
        .map(|i| Generation {
            thinking: Vec::new(), usage: None,
            text: format!("calling {i}"),
            tool_calls: vec![ToolCall {
                id: format!("call_{i}"),
                name: tool_name.to_string(),
                args: json!({ "command": format!("echo {i}") }),
            }],
        })
        .collect();
    MockModel { responses, call_count: AtomicUsize::new(0) }
}

#[tokio::test]
async fn test_no_progress_aborts_on_repeated_identical_tool_calls() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
    unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
    unsafe { std::env::set_var("OMMD_NO_PROGRESS_LIMIT", "3") };
    let (tools, calls) = counting_tool_setup();
    let mock_model = repeated_tool_call_model("bash", json!({"command": "echo hi"}), 10);
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, allow_bash_settings());
    let err = loop_.run("go".to_string(), None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("no progress"), "msg: {msg}");
    assert!(msg.contains("bash"), "msg: {msg}");
    assert!(msg.contains("3 times"), "msg: {msg}");
    assert!(msg.contains("Progress so far"), "msg: {msg}");
    assert_eq!(calls.load(Ordering::SeqCst), 2, "third identical call must not execute");
}

#[tokio::test]
async fn test_max_iterations_env_override_and_progress_summary() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    max_turns::TEST_LIMIT.with(|c| c.set(Some(Some(2)))); // 不改 env：避免並行 loop 測試讀到上限 2
    unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
    let (tools, calls) = counting_tool_setup();
    let mock_model = distinct_tool_call_model("bash", 10);
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, allow_bash_settings());
    let result = loop_.run("go".to_string(), None).await;
    max_turns::TEST_LIMIT.with(|c| c.set(None));
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("maximum iterations (2)"), "msg: {msg}");
    assert!(msg.contains("Progress so far"), "msg: {msg}");
    assert!(msg.contains("echo 0"), "msg: {msg}");
    assert!(!msg.contains("echo 1"), "msg: {msg}");
    assert!(msg.contains("Not completed"), "msg: {msg}");
    // REQ-196 Lead OQ-2(b): wrap-up counts toward the limit — the 2nd model
    // response is the wrap-up turn; its text is carried, its tool call ignored.
    assert!(msg.contains("Wrap-up:\ncalling 1"), "msg: {msg}");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "msg: {msg}");
}

#[tokio::test]
async fn test_no_progress_limit_env_override() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
    unsafe { std::env::set_var("OMMD_NO_PROGRESS_LIMIT", "5") };
    let (tools, calls) = counting_tool_setup();
    let mock_model = repeated_tool_call_model("bash", json!({"command": "ls"}), 10);
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, allow_bash_settings());
    let result = loop_.run("go".to_string(), None).await;
    unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("5 times"), "msg: {msg}");
    assert!(msg.contains("bash"), "msg: {msg}");
    assert_eq!(calls.load(Ordering::SeqCst), 4, "5th identical call must not execute");
}

#[test]
fn test_max_iterations_legacy_fallback_and_new_name_wins() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    // 舊名後備：OMD_MAX_ITERATIONS 仍生效
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
    unsafe { std::env::set_var("OMD_MAX_ITERATIONS", "7") };
    assert_eq!(max_turns::resolve_turn_limit().0, Some(7));
    // 新舊同設：以新名為準
    unsafe { std::env::set_var("OMMD_MAX_ITERATIONS", "9") };
    assert_eq!(max_turns::resolve_turn_limit().0, Some(9));
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
    unsafe { std::env::remove_var("OMD_MAX_ITERATIONS") };
    assert_eq!(max_turns::resolve_turn_limit().0, Some(DEFAULT_MAX_ITERATIONS_INTERACTIVE));
}

// ── REQ-174: fallbackModel 鏈 ───────────────────────────────────────

#[derive(Clone)]
enum MockOutcome {
    Gen(Generation),
    Http(u16),
    HttpCryptanalysis,
    Transport,
}

impl MockOutcome {
    fn text(s: &str) -> Self {
        MockOutcome::Gen(Generation {
            thinking: Vec::new(), usage: None,
            text: s.to_string(),
            tool_calls: Vec::new(),
        })
    }
}

#[derive(Default)]
struct FallbackWorld {
    calls: Vec<String>,
    plans: HashMap<String, std::collections::VecDeque<MockOutcome>>,
}

struct ScriptedModel {
    name: String,
    world: Arc<std::sync::Mutex<FallbackWorld>>,
}

impl ScriptedModel {
    fn new(name: &str, world: Arc<std::sync::Mutex<FallbackWorld>>) -> Arc<Self> {
        Arc::new(Self {
            name: name.to_string(),
            world,
        })
    }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        let outcome = {
            let mut world = self.world.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            world.calls.push(self.name.clone());
            world
                .plans
                .get_mut(&self.name)
                .and_then(|q| q.pop_front())
                .unwrap_or_else(|| MockOutcome::text("default-ok"))
        };
        match outcome {
            MockOutcome::Gen(g) => Ok(g),
            MockOutcome::Http(status) => Err(anyhow::Error::new(oh_my_moda_model::error::HttpStatusError {
                host: "mock.local".to_string(),
                status,
                snippet: "SECRET-BODY".to_string(), hints: Default::default(), detail: Default::default(),
            })),
            MockOutcome::HttpCryptanalysis => Err(anyhow::Error::new(oh_my_moda_model::error::HttpStatusError {
                host: "mock.local".to_string(),
                status: 403,
                snippet: "cryptanalysis flagged: message refused".to_string(), hints: Default::default(), detail: Default::default(),
            })),
            MockOutcome::Transport => Err(anyhow::anyhow!("connection refused")),
        }
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        Err(anyhow::anyhow!("ScriptedModel does not support stream"))
    }

    fn with_model(&self, model: &str) -> Option<Arc<dyn Model>> {
        Some(Arc::new(ScriptedModel {
            name: model.to_string(),
            world: self.world.clone(),
        }))
    }

    fn model_name(&self) -> Option<String> {
        Some(self.name.clone())
    }
}

fn fallback_world(plans: &[(&str, Vec<MockOutcome>)]) -> Arc<std::sync::Mutex<FallbackWorld>> {
    let mut world = FallbackWorld::default();
    for (name, outcomes) in plans {
        world
            .plans
            .insert(name.to_string(), outcomes.iter().cloned().collect());
    }
    Arc::new(std::sync::Mutex::new(world))
}

fn fallback_settings(chain: &[&str]) -> Arc<Settings> {
    let mut s = Settings::default();
    s.model.name = "primary".to_string();
    s.permissions.mode = PermissionMode::DontAsk;
    s.fallback_model = if chain.is_empty() {
        None
    } else {
        Some(chain.iter().map(|s| s.to_string()).collect())
    };
    Arc::new(s)
}

fn world_calls(world: &Arc<std::sync::Mutex<FallbackWorld>>) -> Vec<String> {
    world.lock().unwrap().calls.clone()
}

#[test]
fn fallback_notice_format_is_single_line() {
    assert_eq!(
        format_fallback_notice("primary-x", "fb-a", 529),
        "notice: model-fallback from=primary-x to=fb-a reason=http_529"
    );
}

#[tokio::test]
async fn fallback_529_switches_to_chain_entry() {
    // AC-174-01：primary 529 → 鏈上第一個模型接手
    let world = fallback_world(&[
        ("primary", vec![MockOutcome::Http(529)]),
        ("fb-a", vec![MockOutcome::text("from fb-a")]),
    ]);
    let model = ScriptedModel::new("primary", world.clone());
    let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a"]));
    let out = loop_.run("hi".to_string(), None).await.expect("fallback 應成功");
    assert!(out.contains("from fb-a"), "實際輸出: {out}");
    assert_eq!(world_calls(&world), vec!["primary".to_string(), "fb-a".to_string()]);
}

#[tokio::test]
async fn fallback_two_hops_uses_last_entry() {
    // AC-174-02：primary 529、fb-a 529 → fb-b 成功（單次 run，單一 notice）
    let world = fallback_world(&[
        ("primary", vec![MockOutcome::Http(529)]),
        ("fb-a", vec![MockOutcome::Http(529)]),
        ("fb-b", vec![MockOutcome::text("from fb-b")]),
    ]);
    let model = ScriptedModel::new("primary", world.clone());
    let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a", "fb-b"]));
    let out = loop_.run("hi".to_string(), None).await.expect("第三個模型應成功");
    assert!(out.contains("from fb-b"));
    assert_eq!(
        world_calls(&world),
        vec!["primary".to_string(), "fb-a".to_string(), "fb-b".to_string()]
    );
}

#[tokio::test]
async fn fallback_chain_exhausted_error_lists_models_and_status_without_body() {
    // AC-174-03：鏈耗盡 → 錯誤列出 primary 與已試模型＋HTTP status；不含 body；不 panic
    let world = fallback_world(&[
        ("primary", vec![MockOutcome::Http(529)]),
        ("fb-a", vec![MockOutcome::Http(503)]),
    ]);
    let model = ScriptedModel::new("primary", world.clone());
    let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a"]));
    let err = loop_.run("hi".to_string(), None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("all fallback models exhausted"), "實際: {msg}");
    assert!(msg.contains("primary"), "應列出 primary，實際: {msg}");
    assert!(msg.contains("fb-a"), "應列出 fb-a，實際: {msg}");
    assert!(msg.contains("529") && msg.contains("503"), "應列出各自狀態，實際: {msg}");
    assert!(!msg.contains("SECRET-BODY"), "錯誤不得含 body，實際: {msg}");
}

async fn assert_fallback_not_triggered(outcome: MockOutcome, label: &str) {
    let world = fallback_world(&[
        ("primary", vec![outcome]),
        ("fb-a", vec![MockOutcome::text("from fb-a")]),
    ]);
    let model = ScriptedModel::new("primary", world.clone());
    let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a"]));
    let _ = loop_.run("hi".to_string(), None).await;
    assert_eq!(
        world_calls(&world),
        vec!["primary".to_string()],
        "{label} 不應觸發 fallback"
    );
}

#[tokio::test]
async fn fallback_not_triggered_on_401() {
    // AC-174-04
    assert_fallback_not_triggered(MockOutcome::Http(401), "401").await;
}

#[tokio::test]
async fn fallback_not_triggered_on_403() {
    assert_fallback_not_triggered(MockOutcome::Http(403), "403").await;
}

#[tokio::test]
async fn fallback_not_triggered_on_402() {
    assert_fallback_not_triggered(MockOutcome::Http(402), "402").await;
}

#[tokio::test]
async fn fallback_not_triggered_on_429() {
    // AC-174-05
    assert_fallback_not_triggered(MockOutcome::Http(429), "429").await;
}

#[tokio::test]
async fn fallback_not_triggered_on_transport() {
    // AC-174-06
    assert_fallback_not_triggered(MockOutcome::Transport, "transport").await;
}

#[tokio::test]
async fn fallback_unset_preserves_original_error() {
    // AC-174-07：未設鏈 → 單次請求、原始錯誤原樣、無 fallback 行為
    let world = fallback_world(&[("primary", vec![MockOutcome::Http(529)])]);
    let model = ScriptedModel::new("primary", world.clone());
    let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&[]));
    let err = loop_.run("hi".to_string(), None).await.unwrap_err();
    let msg = err.to_string();
    assert_eq!(msg, "model endpoint mock.local returned HTTP 529: SECRET-BODY");
    assert_eq!(world_calls(&world), vec!["primary".to_string()]);
}

#[tokio::test]
async fn fallback_next_turn_starts_at_primary() {
    // AC-174-11：turn 範圍隔離；下一 turn 先以 primary 發出
    let world = fallback_world(&[
        ("primary", vec![MockOutcome::Http(529), MockOutcome::text("primary again")]),
        ("fb-a", vec![MockOutcome::text("from fb-a")]),
    ]);
    let model = ScriptedModel::new("primary", world.clone());
    let settings = fallback_settings(&["fb-a"]);
    let mut loop_ = AgenticLoop::new(model, HashMap::new(), settings);
    let first = loop_.run("one".to_string(), None).await.unwrap();
    assert!(first.contains("from fb-a"));
    let second = loop_.run("two".to_string(), None).await.unwrap();
    assert!(second.contains("primary again"));
    assert_eq!(
        world_calls(&world),
        vec!["primary".to_string(), "fb-a".to_string(), "primary".to_string()]
    );
}

#[tokio::test]
async fn fallback_sticky_within_turn_across_tool_iterations() {
    // FR-174-07：同一 turn 內切換後黏著；後續 tool 迭代沿用鏈上模型
    let tool_call = Generation {
        thinking: Vec::new(), usage: None,
        text: "calling tool".to_string(),
        tool_calls: vec![ToolCall {
            id: "call_1".to_string(),
            name: "test_tool".to_string(),
            args: json!({"input": "hello"}),
        }],
    };
    let world = fallback_world(&[
        ("primary", vec![MockOutcome::Http(529)]),
        ("fb-a", vec![MockOutcome::Gen(tool_call), MockOutcome::text("fb-a final")]),
    ]);
    let model = ScriptedModel::new("primary", world.clone());
    let mut tools = HashMap::new();
    tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);
    let mut loop_ = AgenticLoop::new(model, tools, fallback_settings(&["fb-a"]));
    let out = loop_.run("hi".to_string(), None).await.expect("turn 應成功");
    assert!(out.contains("fb-a final"), "實際: {out}");
    assert_eq!(
        world_calls(&world),
        vec!["primary".to_string(), "fb-a".to_string(), "fb-a".to_string()]
    );
}
#[tokio::test]
async fn safeguard_cryptanalysis_switches_to_alternative() {
    // AC-245-01／02：primary 標記密碼分析，切換替代模型並取得回應。
    for (primary, alt, alt_text) in [
        ("Fable 5.2", "Fable 5.1", "from Fable 5.1"),
        ("Opus 5.5", "Opus 5", "from Opus 5"),
    ] {
        let world = fallback_world(&[(primary, vec![MockOutcome::HttpCryptanalysis]), (alt, vec![MockOutcome::text(alt_text)])]);
        let model = ScriptedModel::new(primary, world.clone());
        let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&[alt]));
        let out = loop_.run("hi".to_string(), None).await.expect("替代模型應取得回應");
        assert!(out.contains(alt_text));
        assert_eq!(world_calls(&world), vec![primary.to_string(), alt.to_string()]);
    }
}

#[test]
fn context_reminder_text_none_when_no_content() {
    // 沒有 context_reminder 時，回 None，請求中不會多出 user 訊息。
    let loop_ = AgenticLoop::new(
        Arc::new(MockModel { responses: vec![], call_count: AtomicUsize::new(0) }),
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    assert_eq!(loop_.context_reminder_text(), None);
}

#[test]
fn context_reminder_text_section_slot_none_without_mcp() {
    // context_reminder 只有 SECTION_SLOT 且沒有 MCP 說明 → filled 空白 → None。
    let mut loop_ = AgenticLoop::new(
        Arc::new(MockModel { responses: vec![], call_count: AtomicUsize::new(0) }),
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    loop_.context_reminder = Some(SECTION_SLOT.to_string());
    assert_eq!(loop_.context_reminder_text(), None);
}

#[test]
fn context_reminder_text_exact_wrap() {
    // 有內容時，恰好等於 system_reminder::wrap("REMINDER")。
    let mut loop_ = AgenticLoop::new(
        Arc::new(MockModel { responses: vec![], call_count: AtomicUsize::new(0) }),
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    loop_.context_reminder = Some("REMINDER".to_string());
    assert_eq!(loop_.context_reminder_text(), Some(system_reminder::wrap("REMINDER")));
}

#[test]
fn format_messages_for_openai_reminder_first() {
    // 有提醒時，第一則 user 訊息是提醒，原本的 user 訊息在後面。
    let mut loop_ = AgenticLoop::new(
        Arc::new(MockModel { responses: vec![], call_count: AtomicUsize::new(0) }),
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    loop_.context_reminder = Some("REMINDER".to_string());
    let messages = vec![
        Generation { text: "user query".to_string(), ..Default::default() },
    ];
    let formatted = loop_.format_messages_for_openai(&messages);
    let parsed: Value = serde_json::from_str(&formatted).unwrap();
    let arr = parsed.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["role"], "user");
    assert!(arr[0]["content"].as_str().unwrap().contains("REMINDER"));
    assert!(arr[0]["content"].as_str().unwrap().contains("<system-reminder>"));
    assert_eq!(arr[1]["role"], "user");
    assert_eq!(arr[1]["content"], "user query");
}

#[test]
fn format_messages_for_openai_section_slot_no_extra_message() {
    // 提醒只有 SECTION_SLOT（無 MCP 說明）→ context_reminder_text 為 None → 訊息數不變。
    let loop_ = AgenticLoop::new(
        Arc::new(MockModel { responses: vec![], call_count: AtomicUsize::new(0) }),
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    // 需要可變的 loop_ 來設 context_reminder，但 format_messages_for_openai 是 &self。
    // 用另一個建構。
    let mut l = AgenticLoop::new(
        Arc::new(MockModel { responses: vec![], call_count: AtomicUsize::new(0) }),
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    l.context_reminder = Some(SECTION_SLOT.to_string());
    let messages = vec![
        Generation { text: "user query".to_string(), ..Default::default() },
    ];
    let formatted = l.format_messages_for_openai(&messages);
    let parsed: Value = serde_json::from_str(&formatted).unwrap();
    let arr = parsed.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["content"], "user query");
}
