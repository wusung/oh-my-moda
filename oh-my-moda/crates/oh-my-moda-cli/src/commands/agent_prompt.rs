use crate::*;
use crate::commands::args::agent_prompt::AgentPromptArgs;

use oh_my_moda_agent::subagent::AgentType;

/// Prompt an agent by name or label and print its response.
///
/// The response is produced by a throwaway agent (see `Agent::forward_subagent`),
/// so it is shown in the current invocation but is not appended to the main
/// session conversation history (FR-217-04 / AC-217-03).
pub(crate) async fn run(agent_prompt_args: AgentPromptArgs, args: Args, mcp_config: McpConfig) {
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let tools = args.tools.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, args.autocompact.as_deref());
    // Set permission mode to DontAsk to avoid prompts for agent-prompt
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key).with_default_model(settings.resolved_model()));
    let mut agent = Agent::new(model, settings.clone());
    // Register tools based on effective tools configuration
    let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
    for tool_name in effective_tools {
        let tool_name = tool_name.to_lowercase();
        if tool_name == "bash" {
            agent.register_tool(BashTool::new());
        } else if tool_name == "read" {
            agent.register_tool(ReadTool::new());
        } else if tool_name == "write" {
            agent.register_tool(WriteTool::new());
        } else if tool_name == "edit" {
            agent.register_tool(EditTool::new());
        } else if tool_name == "fs" {
            agent.register_tool(FsTool::new());
        } else if tool_name == "glob" {
            agent.register_tool(GlobTool::new());
        } else if tool_name == "grep" {
            agent.register_tool(GrepTool::new());
        } else if tool_name == "webfetch" {
            agent.register_tool(WebFetchTool::new());
        } else {
            // Unknown tool - ignore (validation happened earlier)
        }
    }
    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt;
    agent.prompt_suggestions = args.prompt_suggestions;

    // Load custom agent types from --agents
    if let Some(agents_input) = &args.agents {
        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
            eprintln!("Warning: failed to load agent types: {}", e);
        }
    }

    if agent_prompt_args.json { run_agent_prompt_json(&agent); return; }

    let target = agent_prompt_args.agent.as_deref().unwrap_or("");
    let prompt = agent_prompt_args.prompt.as_deref().unwrap_or("");

    // Resolve the target agent: exact name match first, then fuzzy label match.
    let agent_types = agent.subagent_manager.list_agent_types();
    let agent_type = match resolve_agent(&agent_types, target) {
        Some(name) => name,
        None => {
            let names: Vec<&str> = agent_types.iter().map(|a| a.name.as_str()).collect();
            eprintln!(
                "Error: agent not found: '{}'. Registered agent types: {}",
                target,
                names.join(", ")
            );
            std::process::exit(1);
        }
    };

    let metadata = agent_prompt_args
        .metadata
        .as_ref()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    match agent
        .forward_subagent(
            &agent_type,
            prompt,
            agent_prompt_args.task_id.clone(),
            Some(metadata),
            None,
        )
        .await
    {
        Ok(result) => {
            if let Some(output) = result.get("output").and_then(|v| v.as_str()) {
                println!("{}", output);
            } else {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
        }
        Err(e) => {
            eprintln!("Error: failed to prompt agent '{}': {}", agent_type, e);
            std::process::exit(1);
        }
    }
}

fn run_agent_prompt_json(agent: &Agent) {
    let types = agent.subagent_manager.list_agent_types();
    println!("{}", serde_json::to_string_pretty(&types).unwrap());
}

/// Resolve an agent name or label to a registered agent type name.
///
/// Resolution order:
/// 1. Exact case-sensitive name match.
/// 2. Exact case-insensitive name match.
/// 3. Case-insensitive substring (label) match — must be unambiguous (exactly one).
///
/// Returns `None` when there is no match or the label match is ambiguous.
fn resolve_agent(agent_types: &[AgentType], target: &str) -> Option<String> {
    // 1. Exact case-sensitive name match.
    if let Some(at) = agent_types.iter().find(|a| a.name == target) {
        return Some(at.name.clone());
    }

    // 2. Exact case-insensitive name match.
    let lower = target.to_lowercase();
    let exact_ci: Vec<&AgentType> = agent_types.iter().filter(|a| a.name.to_lowercase() == lower).collect();
    if exact_ci.len() == 1 {
        return Some(exact_ci[0].name.clone());
    }

    // 3. Case-insensitive substring (label) match; must be unambiguous.
    let labeled = filter_by_label(agent_types.to_vec(), target);
    let matches: Vec<&AgentType> = labeled.iter().collect();
    match matches.len() {
        1 => Some(matches[0].name.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
