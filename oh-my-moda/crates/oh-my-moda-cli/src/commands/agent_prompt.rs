use crate::*;

pub(crate) async fn run(agent_prompt_args: AgentPromptArgs, args: Args, mcp_config: McpConfig) {
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let tools = args.tools.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
    // Set permission mode to DontAsk to avoid prompts for agent-prompt
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key));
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

    let _metadata = agent_prompt_args.metadata.as_ref().map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap_or_else(|_| serde_json::json!({})));
    let agent_types = agent.subagent_manager.list_agent_types();

    // Filter agent types by label (fuzzy match, case-insensitive)
    let filtered_agents = match &agent_prompt_args.label {
        Some(label) => filter_by_label(agent_types, label),
        None => agent_types,
    };

    // Default to JSON output
    if agent_prompt_args.json {
        println!("{}", serde_json::to_string_pretty(&filtered_agents).unwrap());
    } else {
        for agent_type in filtered_agents {
            println!("- {}", agent_type.name);
        }
    }
}
