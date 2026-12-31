//! D-292：子代理沿用父代理的 MCP 工具（REQ-307 AC-307-14 #14b）。
//!
//! 修正前 `AgentTool::invoke()` 建立的 `exec_agent` 沒有 `mcp`，子代理的工具清單
//! 不含 MCP 工具；修正後子代理的工具清單含父代理的 MCP 工具，且仍受子代理類型
//! `tools` 白名單（D-084）限制。

use async_trait::async_trait;
use futures::stream::{self, Stream};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::tool::McpSession;
use oh_my_moda_agent::tool::mcp::McpRefusals;
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::settings::{PermissionPrompts, Settings};
use oh_my_moda_mcp::McpTimeouts;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use crate::tool;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
const MAIN_MARK: &str = "D292_MAIN";
const SUB_MARK: &str = "D292_SUBTASK";

/// 主 agent 第一次呼叫 Agent 工具；subagent（prompt 含 SUB_MARK）記錄收到的工具名稱後回文字。
struct ToolListModel {
    sub_tool_names: Arc<Mutex<Vec<Vec<String>>>>,
    main_calls: Mutex<usize>,
    /// 子代理委派時指定的類型（None＝預設類型）。
    subagent_type: Option<&'static str>,
}

fn call(id: &str, name: &str, args: Value) -> Generation {
    Generation {
        thinking: Vec::new(),
        usage: None,
        text: String::new(),
        tool_calls: vec![ToolCall { id: id.into(), name: name.into(), args }],
    }
}

fn text(t: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: t.into(), tool_calls: Vec::new() }
}

#[async_trait]
impl Model for ToolListModel {
    async fn generate(&self, prompt: &str, tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        // 主 agent 的後續請求會帶著 Agent 工具的 input（含 SUB_MARK），故先判斷 MAIN_MARK。
        if prompt.contains(MAIN_MARK) {
            let mut n = self.main_calls.lock().unwrap();
            *n += 1;
            if *n == 1 {
                let mut args = json!({"description": "d292", "prompt": format!("{SUB_MARK} go")});
                if let Some(t) = self.subagent_type {
                    args["subagent_type"] = json!(t);
                }
                return Ok(call("toolu_d292", "Agent", args));
            }
            return Ok(text("MAIN_DONE"));
        }
        if prompt.contains(SUB_MARK) {
            let names = tools
                .unwrap_or_default()
                .iter()
                .filter_map(|t| t["function"]["name"].as_str().or(t["name"].as_str()).map(str::to_string))
                .collect();
            self.sub_tool_names.lock().unwrap().push(names);
            return Ok(text("sub done"));
        }
        Ok(text("ok"))
    }

    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(prompt, tools).await?;
        Ok(Box::pin(stream::once(async move {
            Ok(GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

/// 整個測試 binary 共用一個沙盤 HOME／記憶目錄，避免寫入真實家目錄。
fn sandbox() -> &'static Mutex<()> {
    static SB: OnceLock<Mutex<()>> = OnceLock::new();
    SB.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        unsafe {
            std::env::set_var("HOME", dir.join("home"));
            std::env::set_var("OMMD_MEMORY_DIR", dir.join("memory"));
        }
        std::env::set_current_dir(&dir).unwrap();
        Mutex::new(())
    })
}

async fn mcp_session() -> McpSession {
    let servers = json!({"t": {"command": "python3", "args": ["-I", FAKE]}});
    let config = McpConfig::from_str(&json!({"mcpServers": servers}).to_string()).unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(20), request: Duration::from_secs(20), tool_call: Duration::from_secs(20), ..McpTimeouts::default() };
    McpSession::with_timeouts(Arc::default(), config, false, false, 128, timeouts, McpRefusals::new())
}

/// 跑一次「主 agent（已附 MCP）→ Agent 工具 → subagent」，回傳 subagent 收到的工具名稱清單。
async fn subagent_tool_names(subagent_type: Option<&'static str>, custom_type_tools: Option<&str>) -> Vec<String> {
    let _g = sandbox().lock().unwrap_or_else(|e| e.into_inner());
    let model = Arc::new(ToolListModel {
        sub_tool_names: Arc::new(Mutex::new(Vec::new())),
        main_calls: Mutex::new(0),
        subagent_type,
    });
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Auto;
    let mut agent = Agent::new(model.clone(), Arc::new(settings));
    if let Some(tools) = custom_type_tools {
        agent
            .subagent_manager
            .load_agent_types_from_json(
                &format!(r#"{{"name":"d292-limited","description":"d","prompt":"p","tools":{tools}}}"#),
                false,
            )
            .unwrap();
    }
    agent.attach_mcp(mcp_session().await, oh_my_moda_agent::tool::StartMode::Foreground { permission_tool: None }).await;
    let out = agent.run(format!("{MAIN_MARK} go"), None).await.expect("main run");
    assert!(out.contains("MAIN_DONE"), "主回合未續行：{out}");

    let seen = model.sub_tool_names.lock().unwrap().clone();
    assert_eq!(seen.len(), 1, "subagent 應被執行一次，實際 {}", seen.len());
    seen.into_iter().next().unwrap()
}

#[tokio::test]
async fn subagent_offers_parent_mcp_tools() {
    crate::isolated::isolated!();
    let names = subagent_tool_names(None, None).await;
    assert!(names.iter().any(|n| n == "mcp__t__echo"), "子代理工具清單缺少父代理的 MCP 工具：{names:?}");
}

#[tokio::test]
async fn subagent_type_whitelist_still_blocks_mcp_tools() {
    crate::isolated::isolated!();
    // D-084：類型 tools 白名單外的 MCP 工具不得因接上父代理 MCP 而放寬。
    let names = subagent_tool_names(Some("d292-limited"), Some(r#"["read"]"#)).await;
    assert!(
        !names.iter().any(|n| n.starts_with("mcp__")),
        "白名單外的 MCP 工具不應出現在子代理工具清單：{names:?}"
    );
}
