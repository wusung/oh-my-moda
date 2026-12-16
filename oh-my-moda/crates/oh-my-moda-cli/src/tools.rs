use crate::*;

/// Get the effective built-in tools to register based on CLI args, settings, and default.
/// Priority: CLI args > settings > default (bash and mcp).
/// This version takes CLI tools as Option<&Vec<String>> for use in agent/subagent commands.
pub(crate) fn get_effective_tools_tools(cli_tools: Option<&Vec<String>>, settings: &Settings) -> Vec<String> {
    if let Some(tools) = cli_tools {
        // Claude Code parity：`--tools default` 代表全部內建工具（REL-v0.1.4：SA-204 把預設改成 bash-only 後，boot2 測試以 --tools default 取得 read/edit，但這個值沒有展開）
        let mut out = Vec::new();
        for t in tools {
            if t.eq_ignore_ascii_case("default") {
                for b in ["bash", "read", "write", "edit", "glob", "grep", "webfetch", "create_subagent", "get_subagent", "list_subagents", "terminate_subagent", "agent", "memory", "mcp"] {
                    if !out.iter().any(|x: &String| x == b) { out.push(b.to_string()); }
                }
            } else if !out.iter().any(|x: &String| x.eq_ignore_ascii_case(t)) {
                out.push(t.clone());
            }
        }
        out
    } else if let Some(tools) = &settings.tools {
        tools.clone()
    } else {
        // Default for ommd: bash-only plus non-overlapping built-ins
        // Non-overlapping built-ins: agent (AgentTool), memory (MemoryTool), mcp (McpTool),
        // and subagent management tools (create_subagent, get_subagent, list_subagents, terminate_subagent)
        vec![
            "bash".to_string(),
            "create_subagent".to_string(),
            "get_subagent".to_string(),
            "list_subagents".to_string(),
            "terminate_subagent".to_string(),
            "agent".to_string(),
            "memory".to_string(),
            "mcp".to_string(),
        ]
    }
}

pub(crate) fn register_effective_tools(
    agent: &mut Agent,
    effective_tools: &[String],
    settings: &Settings,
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
            "fs" => {
                if !restricted {
                    agent.register_tool(FsTool::new());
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
                    agent.register_tool(EnterPlanMode::new());
                }
            }
            "exit_plan_mode" => {
                if !restricted {
                    agent.register_tool(ExitPlanMode::new(Arc::new(settings.clone())));
                }
            }
            "agent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::AgentTool::new(
                        agent.subagent_manager.clone(),
                        settings,
                    ));
                }
            }
            "memory" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::MemoryTool::from_env());
                }
            }
            "mcp" => {
                // Always register McpTool, but pass the restricted flag to its constructor
                agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(
                        Arc::new(settings.clone()),
                        mcp_config.clone(),
                        strict_mcp_config,
                        restricted,
                    ));
            }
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
            _ => {
                // Unknown tool - ignore
            }
        }
    }
}

/// `--tools` / settings.tools 可接受的內建工具名稱（小寫）。
/// 與 `register_effective_tools` 的 match 分支保持一致。
pub(crate) fn valid_builtin_tool_names() -> Vec<&'static str> {
    vec![
        "bash", "read", "write", "edit", "fs", "glob", "grep", "webfetch",
        "enter_plan_mode", "exit_plan_mode", "agent", "memory", "mcp",
        "create_subagent", "get_subagent", "list_subagents", "terminate_subagent",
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
        if t.eq_ignore_ascii_case("default") {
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
