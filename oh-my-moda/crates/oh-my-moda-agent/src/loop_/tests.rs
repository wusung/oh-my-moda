use super::*;
use oh_my_moda_model::traits::{Generation, Model, ToolCall};
use serde_json::{json, Value};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use futures::Stream;
use std::pin::Pin;
use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};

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
        if idx < self.responses.len() {
            let resp = self.responses[idx].clone();
            self.call_count.store(idx + 1, Ordering::Relaxed);
            Ok(resp)
        } else {
            // Default response if we run out of predefined responses
            Ok(Generation {
    usage: None,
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
            text: Some(generation.text),
            tool_calls: Some(generation.tool_calls),
        }) });
        Ok(Box::pin(stream))
    }
}

// Simple test tool that returns a fixed response
struct TestTool;

#[async_trait]
impl Tool for TestTool {
    fn name(&self) -> &'static str {
        "test_tool"
    }

    fn description(&self) -> &'static str {
        "A test tool for verification"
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
    // Create a mock model that will:
    // 1. First call: return a tool call to test_tool
    // 2. Second call: return a final answer after seeing the tool result
    let mock_model = MockModel {
        responses: vec![
            // First response: ask to use the test tool
            Generation {
    usage: None,
                text: "I'll use the test tool to process this input.".to_string(),
                tool_calls: vec![ToolCall {
                    id: "call_1".to_string(),
                    name: "test_tool".to_string(),
                    args: json!({ "input": "hello world" }),
                }],
            },
            // Second response: final answer after seeing tool result
            Generation {
    usage: None,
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

fn gate_requires_prompt(g: &ToolPermission) -> bool {
    matches!(g, ToolPermission::NeedsPrompt(_))
}
fn gate_is_allow(g: &ToolPermission) -> bool {
    matches!(g, ToolPermission::Allow)
}
fn gate_is_deny(g: &ToolPermission) -> bool {
    matches!(g, ToolPermission::Deny(_))
}

fn loop_with_mode(mode: PermissionMode) -> AgenticLoop {
    let tools = HashMap::new();
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    let settings = Arc::new(settings);
    let mock_model = MockModel {
        responses: vec![Generation {
    usage: None,
            text: "Test response".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    AgenticLoop::new(Arc::new(mock_model), tools, settings)
}

#[tokio::test]
async fn test_permission_checking() {
    // SA-153 矩陣（預設無任何規則、無 fail-closed）：
    // Manual: 唯讀放行、其餘提示
    let loop_ = loop_with_mode(PermissionMode::Manual);
    assert!(gate_requires_prompt(&loop_.permission_gate("bash", &json!({"command": "ls /tmp"}))));
    assert!(gate_requires_prompt(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
    assert!(gate_is_allow(&loop_.permission_gate("read", &json!({"path": "/tmp/x"}))));

    // AcceptEdits: 唯讀／檔案編輯放行；fs 指令 cwd 內放行；其餘提示
    let loop_ = loop_with_mode(PermissionMode::AcceptEdits);
    assert!(gate_is_allow(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
    assert!(gate_is_allow(&loop_.permission_gate("edit", &json!({"path": "/tmp/x"}))));
    assert!(gate_is_allow(&loop_.permission_gate("read", &json!({"path": "/tmp/x"}))));
    assert!(gate_requires_prompt(&loop_.permission_gate("bash", &json!({"command": "curl http://example.com"}))));
    // cwd 內 fs 指令（mkdir/touch 等）自動放行
    let cwd = std::env::current_dir().unwrap();
    let fs_cmd = json!({"command": "mkdir -p ./sa153-test-dir"});
    assert!(gate_is_allow(&loop_.permission_gate("bash", &fs_cmd)), "fs 指令 cwd 內應放行（cwd={:?}）", cwd);

    // BypassPermissions: 全部放行（deny 規則除外——見規則測試）
    let loop_ = loop_with_mode(PermissionMode::BypassPermissions);
    assert!(gate_is_allow(&loop_.permission_gate("bash", &json!({"command": "rm -rf /"}))));
    assert!(gate_is_allow(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));

    // DontAsk: 未命中 allow 一律拒絕
    let loop_ = loop_with_mode(PermissionMode::DontAsk);
    assert!(gate_is_deny(&loop_.permission_gate("bash", &json!({"command": "ls"}))));
    assert!(gate_is_deny(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));

    // Plan: 唯讀放行；寫入類提示
    let loop_ = loop_with_mode(PermissionMode::Plan);
    assert!(gate_requires_prompt(&loop_.permission_gate("bash", &json!({"command": "ls"}))));
    assert!(gate_requires_prompt(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
    assert!(gate_is_allow(&loop_.permission_gate("read", &json!({"path": "/tmp/x"}))));

    // Auto: 全部放行（無 classifier）
    let loop_ = loop_with_mode(PermissionMode::Auto);
    assert!(gate_is_allow(&loop_.permission_gate("bash", &json!({"command": "ls"}))));
    assert!(gate_is_allow(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
}

#[tokio::test]
async fn test_tool_description() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel {
        responses: vec![Generation {
    usage: None,
            text: "Test response".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

    // Test bash tool description
    let bash_args = json!({ "command": "ls -la" });
    let desc = loop_.get_tool_description("bash", &bash_args);
    assert_eq!(desc, "Execute bash command: ls -la");

    // Test write tool description
    let write_args = json!({ "path": "/tmp/test.txt" });
    let desc = loop_.get_tool_description("write", &write_args);
    assert_eq!(desc, "Write to file: /tmp/test.txt");

    // Test edit tool description
    let edit_args = json!({ "path": "/tmp/test.txt" });
    let desc = loop_.get_tool_description("edit", &edit_args);
    assert_eq!(desc, "Edit file: /tmp/test.txt");

    // Test unknown tool description
    let desc = loop_.get_tool_description("unknown_tool", &json!({}));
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

    // Auto target: prompt is answered without any stdin interaction
    assert!(loop_.prompt_permission("Execute bash command: ls").await.unwrap());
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

    // Deny target: prompt is denied without any stdin interaction
    assert!(!loop_.prompt_permission("Execute bash command: ls").await.unwrap());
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
                kind: "command".to_string(),
                command: command.to_string(),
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
    fn name(&self) -> &'static str { "bash" }
    fn description(&self) -> &'static str { "Counts invocations" }
    fn input_schema(&self) -> Value {
        json!({ "type": "object", "properties": { "command": { "type": "string" } }, "required": ["command"] })
    }
    async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(json!({ "ok": true }))
    }
    fn as_any(&self) -> &(dyn Any + 'static) { self }
}

fn counting_tool_setup() -> (HashMap<String, Arc<dyn Tool>>, std::sync::Arc<AtomicUsize>) {
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let mut tools = HashMap::new();
    tools.insert(
        "bash".to_string(),
        Arc::new(CountingTool { calls: calls.clone() }) as Arc<dyn Tool>,
    );
    (tools, calls)
}

fn tool_call_model(tool_name: &str, args: Value) -> MockModel {
    MockModel {
        responses: vec![
            Generation {
    usage: None,
                text: "calling the tool".to_string(),
                tool_calls: vec![ToolCall {
                    id: "call_1".to_string(),
                    name: tool_name.to_string(),
                    args,
                }],
            },
            Generation {
    usage: None,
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
async fn test_pre_tool_use_hook_unexpected_failure_fails_closed() {
    // exit 1 -> treated as deny (fail-closed), not as allow.
    let settings = Arc::new(hook_settings("PreToolUse", "*", "exit 1"));
    let (tools, calls) = counting_tool_setup();
    let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    let result = loop_.run("go".to_string(), None).await;
    assert!(result.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 0, "failing hook must fail closed");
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
        fn name(&self) -> &'static str { "failing_tool" }
        fn description(&self) -> &'static str { "A tool that always fails" }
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
    assert!(err.contains("user"));
    assert!(err.contains("auto"));
    assert!(err.contains("deny"));
}


#[test]
fn format_messages_serializes_arguments_to_json_string() {
    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
    let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

    let messages = vec![Generation {
    usage: None,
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
    usage: None,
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
    usage: None,
            text: "You are a helpful assistant.".to_string(),
            tool_calls: Vec::new(),
        },
        Generation {
    usage: None,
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
    usage: None,
        text: "Hello, how are you?".to_string(),
        tool_calls: Vec::new(),
    }];
    let out = loop_.format_messages_for_openai(&messages);
    let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
    assert_eq!(parsed[0]["role"], "user");
    assert_eq!(parsed[0]["content"], "Hello, how are you?");
}

// --- D-005: no-progress detection & configurable iteration limit ---

static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn allow_bash_settings() -> Arc<Settings> {
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::DontAsk;
    s.permissions.allow = vec!["Bash(*)".to_string()];
    Arc::new(s)
}

fn repeated_tool_call_model(tool_name: &str, args: Value, repeats: usize) -> MockModel {
    let responses = (0..repeats)
        .map(|i| Generation {
            usage: None,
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
            usage: None,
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
    let mock_model = repeated_tool_call_model("bash", json!({"command": "find / -maxdepth 4"}), 10);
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
    unsafe { std::env::set_var("OMMD_MAX_ITERATIONS", "2") };
    unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
    let (tools, calls) = counting_tool_setup();
    let mock_model = distinct_tool_call_model("bash", 10);
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, allow_bash_settings());
    let result = loop_.run("go".to_string(), None).await;
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("maximum iterations (2)"), "msg: {msg}");
    assert!(msg.contains("Progress so far"), "msg: {msg}");
    assert!(msg.contains("echo 0"), "msg: {msg}");
    assert!(msg.contains("echo 1"), "msg: {msg}");
    assert!(msg.contains("Not completed"), "msg: {msg}");
    // FR-196-05: the 3rd model response is the wrap-up turn; its text is
    // carried in the error and its tool call is not executed.
    assert!(msg.contains("Wrap-up:\ncalling 2"), "msg: {msg}");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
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
    assert_eq!(max_iterations(), 7);
    // 新舊同設：以新名為準
    unsafe { std::env::set_var("OMMD_MAX_ITERATIONS", "9") };
    assert_eq!(max_iterations(), 9);
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
    unsafe { std::env::remove_var("OMD_MAX_ITERATIONS") };
    assert_eq!(max_iterations(), DEFAULT_MAX_ITERATIONS);
}

// ── REQ-174: fallbackModel 鏈 ───────────────────────────────────────

#[derive(Clone)]
enum MockOutcome {
    Gen(Generation),
    Http(u16),
    Transport,
}

impl MockOutcome {
    fn text(s: &str) -> Self {
        MockOutcome::Gen(Generation {
            usage: None,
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
                snippet: "SECRET-BODY".to_string(),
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
        usage: None,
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

// --- REQ-246: webFetchAllowRulesSkipAsk 权限閘門 ---

fn skip_ask_settings(skip_ask: bool, allow: Vec<&str>) -> Arc<Settings> {
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::Manual;
    s.permissions.web_fetch_allow_rules_skip_ask = skip_ask;
    s.permissions.allow = allow.into_iter().map(String::from).collect();
    Arc::new(s)
}

#[tokio::test]
async fn web_fetch_skip_ask_allows_when_url_matches_allow_rule() {
    // REQ-246-01/02：skip_ask=true 且 URL 符合 allow 規則 → 直接放行，不提示
    let settings = skip_ask_settings(true, vec!["WebFetch(example.org *)"]);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_is_allow(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://example.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_does_not_skip_when_url_not_in_allow_list() {
    // REQ-246-03：skip_ask=true 但 URL 不在 allow 清單 → 依既有權限模式（Manual → Prompt）
    let settings = skip_ask_settings(true, vec!["WebFetch(example.org *)"]);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_requires_prompt(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://other-site.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_false_respects_normal_mode() {
    // skip_ask=false → 不跳過提示，Manual 模式下 webfetch 需 Prompt
    let settings = skip_ask_settings(false, vec!["WebFetch(example.org *)"]);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_requires_prompt(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://example.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_allows_when_no_rules_and_auto_mode() {
    // skip_ask=true、無規則、Auto 模式 → 正常放行（不受 skip_ask 影響，因為未命中 allow）
    let mut s = Settings::default();
    s.permissions.mode = PermissionMode::Auto;
    s.permissions.web_fetch_allow_rules_skip_ask = true;
    let settings = Arc::new(s);
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), settings);
    assert!(gate_is_allow(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://any-site.org/page" }),
    )));
}

#[tokio::test]
async fn web_fetch_skip_ask_allow_wins_over_ask_rule() {
    // REQ-246 FR-246-02：skip_ask=true，URL 同時命中 ask 與 allow 規則 → 仍直接放行，不
    // 得因 ask 規則（例如 WebFetch(*) 對所有網站詢問）而彈出權限提示。
    let mut s = skip_ask_settings(true, vec!["WebFetch(example.org *)"]);
    Arc::get_mut(&mut s).unwrap().permissions.ask = vec!["WebFetch(*)".to_string()];
    let mock_model = MockModel {
        responses: vec![Generation {
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        }],
        call_count: AtomicUsize::new(0),
    };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), HashMap::new(), s);
    assert!(gate_is_allow(&loop_.permission_gate(
        "webfetch",
        &json!({ "url": "https://example.org/page" }),
    )));
}
