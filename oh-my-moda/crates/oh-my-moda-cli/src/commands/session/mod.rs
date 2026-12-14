use crate::*;

mod attach;
mod create;
mod kill;
mod list;
mod logs;
mod respawn;
mod respawn_one;
mod rm;
mod stop;

pub(crate) async fn run(session_cmd: SessionCommands, args: Args, mcp_config: McpConfig) {
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let tools = args.tools.clone();
    let allowed_tools = args.allowed_tools.clone();
    let disallowed_tools = args.disallowed_tools.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, allowed_tools, disallowed_tools);
    // Set permission mode to DontAsk to avoid prompts for session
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

    // Import session management functions
    use oh_my_moda_agent::session::{SessionManager, SessionCommands};
    use std::sync::Arc;

    // Create a session manager that shares the agent's subagent manager
    let session_manager = SessionManager::new(agent.subagent_manager.clone());

    match session_cmd {
        SessionCommands::List => {
            list::run(&session_manager);
        }
        SessionCommands::Attach { id } => {
            attach::run(id, &session_manager);
        }
        SessionCommands::Logs { id } => {
            logs::run(id, &session_manager);
        }
        SessionCommands::Stop { id } => {
            stop::run(id, &session_manager);
        }
        SessionCommands::Kill { id } => {
            kill::run(id, &session_manager);
        }
        SessionCommands::Rm { id } => {
            rm::run(id, &session_manager);
        }
        SessionCommands::Respawn { id } => {
            respawn::run(id, &session_manager);
        }
        SessionCommands::RespawnOne => {
            respawn_one::run(&session_manager);
        }
        SessionCommands::Create { name } => {
            create::run(
                name,
                args.agent.as_deref().unwrap_or("default"),
                &session_manager,
            );
        }
    }
}
