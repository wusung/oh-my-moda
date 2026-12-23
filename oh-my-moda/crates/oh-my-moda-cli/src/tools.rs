use crate::*;
use oh_my_moda_agent::plan_mode::{PlanModeState, PlanSeq};
use uuid::Uuid;

/// Get the effective built-in tools to register based on CLI args, settings, and default.
/// Priority: CLI args > settings > default (bash and the non-overlapping built-ins).
/// This version takes CLI tools as Option<&Vec<String>> for use in agent/subagent commands.
pub(crate) fn get_effective_tools_tools(cli_tools: Option<&Vec<String>>, settings: &Settings) -> Vec<String> {
    let explicit = cli_tools.is_some() || settings.tools.is_some();
    let mut tools = base_effective_tools(cli_tools, settings);
    // REQ-013：未明確指定 --tools／settings.tools 時，允許清單點名的內建工具一併開放
    // （ommd 預設僅 bash，對標 Claude Code「全部工具可用」）；裸名 deny 的工具自清單移除。
    if !explicit {
        let valid = valid_builtin_tool_names();
        for name in oh_my_moda_config::tool_rules::allowed_tool_names(settings) {
            if valid.contains(&name.as_str()) && !tools.contains(&name) {
                tools.push(name);
            }
        }
    }
    tools.retain(|t| !oh_my_moda_config::tool_rules::builtin_fully_denied(settings, t));
    tools
}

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

/// REQ-291：`--tools` 未列出 `Skill`、`--disable-slash-commands`（REQ-027）或 safe mode
/// （REQ-051：不載入自訂內容）時，模型不得有 `Skill` 工具。
pub(crate) fn apply_skill_flags(agent: &mut Agent, args: &Args) {
    let listed = args.tools.as_ref().is_none_or(|tools| {
        tools.iter().any(|t| t.eq_ignore_ascii_case("skill") || t.eq_ignore_ascii_case("default"))
    });
    if !listed || args.disable_slash_commands || args.safe_mode {
        agent.tools_mut().remove(oh_my_moda_agent::tool::skill::SKILL_TOOL_NAME);
    }
}

fn base_effective_tools(cli_tools: Option<&Vec<String>>, settings: &Settings) -> Vec<String> {
    if let Some(tools) = cli_tools {
        // Claude Code parity：`--tools default` 代表全部內建工具（REL-v0.1.4：SA-204 把預設改成 bash-only 後，boot2 測試以 --tools default 取得 read/edit，但這個值沒有展開）
        let mut out = Vec::new();
        for t in tools {
            if t.eq_ignore_ascii_case("default") {
                for b in ["bash", "read", "write", "edit", "glob", "grep", "webfetch", "create_subagent", "get_subagent", "list_subagents", "terminate_subagent", "agent", "memory", "skill"] {
                    if !out.iter().any(|x: &String| x == b) { out.push(b.to_string()); }
                }
            } else if !out.iter().any(|x: &String| x.eq_ignore_ascii_case(t)) {
                out.push(t.clone());
            }
        }
        oh_my_moda_config::removed_tools::replace_fs(&out)
    } else if let Some(tools) = &settings.tools {
        oh_my_moda_config::removed_tools::replace_fs(tools)
    } else {
        // Default for ommd: bash-only plus non-overlapping built-ins
        // Non-overlapping built-ins: agent (AgentTool), memory (MemoryTool),
        // and subagent management tools (create_subagent, get_subagent, list_subagents, terminate_subagent)
        vec![
            "bash".to_string(),
            "create_subagent".to_string(),
            "get_subagent".to_string(),
            "list_subagents".to_string(),
            "terminate_subagent".to_string(),
            "agent".to_string(),
            "memory".to_string(),
        ]
    }
}

pub(crate) fn register_effective_tools(
    agent: &mut Agent,
    effective_tools: &[String],
    settings: &Settings,
    plan_mode: PlanModeState,
    mcp_config: &McpConfig,
    strict_mcp_config: bool,
    restricted: bool,
) {
    for tool_name in effective_tools {
        match tool_name.as_str() {
            "bash" => {
                if !restricted {
                    agent.register_tool(BashTool::new());
                }
            }
            "read" => {
                if !restricted {
                    agent.register_tool(ReadTool::new());
                }
            }
            "write" => {
                if !restricted {
                    agent.register_tool(WriteTool::new());
                }
            }
            "edit" => {
                if !restricted {
                    agent.register_tool(EditTool::new());
                }
            }
            "glob" => {
                if !restricted {
                    agent.register_tool(GlobTool::new());
                }
            }
            "grep" => {
                if !restricted {
                    agent.register_tool(GrepTool::new());
                }
            }
            "webfetch" => {
                if !restricted {
                    agent.register_tool(WebFetchTool::new());
                }
            }
            "enter_plan_mode" => {
                if !restricted {
                    agent.register_tool(EnterPlanMode::new(plan_mode.clone()));
                }
            }
            "exit_plan_mode" => {
                if !restricted {
                    agent.register_tool(ExitPlanMode::new(Arc::new(settings.clone()), plan_mode.clone(), Uuid::new_v4().to_string(), PlanSeq::default()));
                }
            }
            "agent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::AgentTool::new(agent.subagent_manager.clone(), settings));
                }
            }
            "memory" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::MemoryTool::from_env());
                }
            }
            // Accepted for compatibility: the generic `mcp` tool is gone and
            // register_mcp_tools() offers the servers' tools regardless of --tools.
            "mcp" => {}
            "skill" | "Skill" if !restricted => { agent.register_tool(oh_my_moda_agent::tool::SkillTool::new()); }
            "create_subagent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::CreateSubagentTool::new(agent.subagent_manager.clone()));
                }
            }
            "get_subagent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::GetSubagentTool::new(agent.subagent_manager.clone()));
                }
            }
            "list_subagents" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::ListSubagentsTool::new(agent.subagent_manager.clone()));
                }
            }
            "terminate_subagent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::TerminateSubagentTool::new(agent.subagent_manager.clone()));
                }
            }
            _ => {}
        }
    }
}

/// Start the configured MCP servers and offer their tools (REQ-287).
pub(crate) async fn register_mcp_tools(
    agent: &mut Agent,
    settings: &Settings,
    mcp_config: &McpConfig,
    strict_mcp_config: bool,
    restricted: bool,
) {
    let name_limit = agent.model.max_tool_name_len();
    let settings = Arc::new(settings.clone());
    let session = oh_my_moda_agent::tool::McpSession::new(settings, mcp_config.clone(), strict_mcp_config, restricted, name_limit);
    agent.attach_mcp(session).await;
}

/// Tool names for the stream-json `init` event: built-in tools, then MCP tools by name.
pub(crate) fn init_tool_names(effective_tools: &[String], agent: &Agent) -> Vec<String> {
    let mut mcp: Vec<String> = agent.mcp.iter().flat_map(|m| m.tools()).map(|t| t.name()).collect();
    mcp.sort();
    effective_tools.iter().filter(|t| !t.eq_ignore_ascii_case("mcp")).cloned().chain(mcp).collect()
}

/// `--tools` / settings.tools 可接受的內建工具名稱（小寫）。
/// 與 `register_effective_tools` 的 match 分支保持一致。
pub(crate) fn valid_builtin_tool_names() -> Vec<&'static str> {
    vec![
        "bash", "read", "write", "edit", "glob", "grep", "webfetch",
        "enter_plan_mode", "exit_plan_mode", "agent", "memory", "mcp",
        "create_subagent", "get_subagent", "list_subagents", "terminate_subagent", "skill",
    ]
}

/// Parse `--tools <TOOLS>`（逗號/空白分割）。
/// - `""` ＝不允許任何工具，拒絕（`--tools requires at least one tool name`）。
/// - 未知工具名 fail-closed：回傳錯誤並列出合法名稱（REQ-250 AC-250-R04）。
/// `"default"` 保留，由 `get_effective_tools_tools` 展開為完整內建集合。
pub(crate) fn parse_tools(s: &str) -> Result<Vec<String>, String> {
    let tools: Vec<String> = s
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if tools.is_empty() {
        return Err("--tools requires at least one tool name".to_string());
    }
    let valid = valid_builtin_tool_names();
    for t in &tools {
        // `fs` 已移除，由 `base_effective_tools` 換成 read、write、glob（D-182）。
        if t.eq_ignore_ascii_case("default") || oh_my_moda_config::removed_tools::is_fs(t) {
            continue;
        }
        if !valid.iter().any(|v| t.eq_ignore_ascii_case(v)) {
            return Err(format!(
                "unknown tool '{}'; valid tools: {}",
                t,
                valid.join(", ")
            ));
        }
    }
    Ok(tools)
}

#[cfg(test)]
mod tests;
