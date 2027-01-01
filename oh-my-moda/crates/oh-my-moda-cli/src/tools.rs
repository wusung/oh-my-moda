use crate::*;
use oh_my_moda_agent::tool::mcp::McpRefusals;

mod selection;
pub(crate) use selection::{apply as apply_tool_selection, select as select_tools};

/// REQ-013：套用 `--allowed-tools`／`--disallowed-tools` 與 settings 的 allowedTools／disallowedTools；
/// 無效項目印警告到 stderr 後繼續（FR-013-06）。
pub(crate) fn with_tool_rules(mut settings: Settings, allowed: &[String], disallowed: &[String]) -> Settings {
    for w in oh_my_moda_config::tool_rules::apply_tool_rules(&mut settings, allowed, disallowed) {
        eprintln!("{w}");
    }
    settings
}

/// REQ-013：移除被裸名 deny（如 `--disallowed-tools Bash`）的已註冊工具，模型看不到該工具。
pub(crate) fn drop_denied_tools(mut agent: Agent) -> Agent {
    remove_denied_tools(&mut agent);
    agent
}

/// 同 [`drop_denied_tools`]，就地版本（`--print` 路徑）。
pub(crate) fn remove_denied_tools(agent: &mut Agent) {
    let settings = agent.settings.clone();
    agent.tools_mut().retain(|name, _| !oh_my_moda_config::tool_rules::builtin_fully_denied(&settings, name));
}

/// REQ-291：`--tools` 未列出 `Skill`、`--disable-slash-commands`（REQ-027）時，模型不得有 `Skill` 工具。
/// safe mode 保留工具（FR-051-10）；使用者、專案、外掛的技能與自訂命令由 `load_skill_catalog` 排除。
pub(crate) fn apply_skill_flags(agent: &mut Agent, args: &Args) {
    agent.skill_manager.discover = !args.disable_slash_commands && !args.safe_mode;
    let listed = args.tools.is_empty()
        || tool_tokens(&args.tools).iter().any(|t| t.eq_ignore_ascii_case("skill") || t.eq_ignore_ascii_case("default"));
    if !listed || args.disable_slash_commands {
        agent.tools_mut().remove(oh_my_moda_agent::tool::skill::SKILL_TOOL_NAME);
    }
}

/// Start the configured MCP servers and offer their tools (REQ-287).
pub(crate) async fn register_mcp_tools(
    agent: &mut Agent,
    settings: &Settings,
    mcp_config: &McpConfig,
    mcp_refusals: &McpRefusals,
    strict_mcp_config: bool,
    restricted: bool,
    mode: oh_my_moda_agent::tool::StartMode,
) {
    let name_limit = agent.model.max_tool_name_len();
    let settings = Arc::new(settings.clone());
    let (mut config, mut refusals) = (mcp_config.clone(), mcp_refusals.clone());
    // 外掛的伺服器要在代理的內嵌伺服器之前併入，代理才能引用 `plugin:<外掛>:<鍵>`。
    crate::plugin_mcp::join(agent, strict_mcp_config, &mut config, &mut refusals);
    oh_my_moda_agent::subagent::session_agent::join_mcp_servers(agent, &mut config);
    check_prompt_tool(&mode, &config);
    let session = oh_my_moda_agent::tool::McpSession::new(
        settings,
        config,
        strict_mcp_config,
        restricted,
        name_limit,
        refusals,
    );
    agent.attach_mcp(session, mode).await;
}

/// `--permission-prompt-tool` 的 server 未設定時啟動即報錯（exit 1），不讓每次提示都失敗。
fn check_prompt_tool(mode: &oh_my_moda_agent::tool::StartMode, config: &McpConfig) {
    let oh_my_moda_agent::tool::StartMode::Foreground { permission_tool: Some(tool) } = mode else { return };
    if oh_my_moda_config::mcp_names::split_configured(tool, config).is_none() {
        let server = oh_my_moda_config::permission_prompts::split_prompt_tool(tool).map_or("", |(server, _)| server);
        eprintln!(
            "ommd: --permission-prompt-tool {tool}: MCP server '{server}' is not configured; pass --mcp-config <file> listing it"
        );
        std::process::exit(1);
    }
}

/// `-p` 的 MCP 等待方式（FR-319-18）：等待 `--permission-prompt-tool` 所在的伺服器。
pub(crate) fn print_start_mode(args: &crate::Args) -> oh_my_moda_agent::tool::StartMode {
    oh_my_moda_agent::tool::StartMode::Foreground { permission_tool: args.permission_prompt_tool.clone() }
}

/// stream-json `system/init` 的 `tools`：與送往模型的工具相同（SA-017 L6）。
/// 內建工具排序後接 MCP 工具；`Agent` 顯示為 `Task`（REQ-016 OQ-4，只在這裡對應，工具名稱不變）。
pub(crate) fn init_tool_names(agent: &Agent) -> Vec<String> {
    // SA-035 P2：主會話的 tools／disallowedTools 同時套用到內建與 MCP 工具。
    let mut builtin: Vec<String> = agent
        .tools
        .keys()
        .filter(|n| agent.tool_allowed(n))
        .map(|n| if n == "Agent" { "Task".to_string() } else { n.clone() })
        .collect();
    let mcp: Vec<String> = agent
        .mcp
        .iter()
        .flat_map(|m| m.tools())
        .map(|t| t.name())
        .filter(|n| agent.tool_allowed(n))
        .collect();
    let mut names: Vec<String> = builtin.into_iter().chain(mcp).collect();
    names.sort();
    names.dedup(); // MCP 會話的資源工具同時出現在兩處；送往模型的清單每個工具只一筆
    names
}

/// `--tools` 的每個引數再以逗號或空白切分（REQ-016 FR-016-01）：去頭尾空白、略過空項。
/// `""` 得到空清單（沒有內建工具，AC-016-01）。未知名稱與 `default` 混用時在 `Agent::new` 靜默忽略（FR-016-03）。
pub(crate) fn tool_tokens(values: &[String]) -> Vec<String> {
    values
        .iter()
        .flat_map(|v| v.split(|c: char| c == ',' || c.is_whitespace()))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests;
