//! SA-305 Lead OQ-3：工具名上限依端點型別（Anthropic Messages 128、moda／OpenAI 相容 64），
//! 超過不註冊、不截斷。兩種端點各驗一次。
#![cfg(unix)]

use oh_my_moda_agent::tool::mcp_tool::{sync_tools, McpHub, McpHubEntry};
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Model, ANTHROPIC_TOOL_NAME_MAX, OPENAI_COMPAT_TOOL_NAME_MAX};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;

const STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-cli/tests/fixtures/sa305_stub_mcp.py");

/// `mcp__t__` + 57 = 65 字元；`mcp__t__` + 56 = 64 字元。
async fn offered(limit: usize) -> Vec<String> {
    let tools = json!([{"name": "a".repeat(57)}, {"name": "b".repeat(56)}]).to_string();
    let cfg = json!({"mcpServers": {"t": {"command": "python3", "args": ["-I", STUB], "env": {"STUB_TOOLS": tools}}}});
    let hub = McpHub::new(Arc::new(Settings::default()), McpConfig::from_str(&cfg.to_string()).unwrap(), false, false);
    let mut map: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    map.insert("mcp".into(), Arc::new(McpHubEntry(hub)));
    sync_tools(&mut map, limit).await;
    let mut names: Vec<String> = map.keys().filter(|k| k.starts_with("mcp__")).cloned().collect();
    names.sort();
    names
}

#[tokio::test]
async fn moda_openai_compatible_endpoint_limit_is_64() {
    assert_eq!(offered(OPENAI_COMPAT_TOOL_NAME_MAX).await, vec![format!("mcp__t__{}", "b".repeat(56))]);
}

#[tokio::test]
async fn anthropic_messages_endpoint_limit_is_128() {
    assert_eq!(
        offered(ANTHROPIC_TOOL_NAME_MAX).await,
        vec![format!("mcp__t__{}", "a".repeat(57)), format!("mcp__t__{}", "b".repeat(56))]
    );
}

/// The hub caches its adapters; they must not keep it (and its server
/// processes, `kill_on_drop`) alive once the tool table is gone.
#[tokio::test]
async fn hub_is_released_when_the_tool_table_is_dropped() {
    let cfg = json!({"mcpServers": {"t": {"command": "python3", "args": ["-I", STUB]}}});
    let hub = McpHub::new(Arc::new(Settings::default()), McpConfig::from_str(&cfg.to_string()).unwrap(), false, false);
    let weak = Arc::downgrade(&hub);
    let mut map: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    map.insert("mcp".into(), Arc::new(McpHubEntry(hub)));
    sync_tools(&mut map, ANTHROPIC_TOOL_NAME_MAX).await;
    assert!(map.contains_key("mcp__t__echo") && map.contains_key("ReadMcpResourceTool"));
    drop(map);
    assert!(weak.upgrade().is_none(), "reference cycle keeps the MCP hub alive");
}

#[test]
fn limits_are_bound_to_the_endpoint_type() {
    let anthropic = oh_my_moda_model::anthropic::AnthropicModel::new("http://127.0.0.1:9".into(), None, "m".into());
    let moda = oh_my_moda_model::moda::ModaModel::new("http://127.0.0.1:9".into(), None);
    assert_eq!(anthropic.tool_name_limit(), 128);
    assert_eq!(moda.tool_name_limit(), 64);
}
