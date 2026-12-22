use crate::*;

mod create;
mod list;
mod status;
mod terminate;
mod send;

pub(crate) async fn run(subagent_cmd: SubagentCommands, args: Args, mcp_config: McpConfig) {
    let settings = Arc::new(load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref()));
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key).with_default_model(settings.resolved_model()));
    let mut agent = Agent::new(model, settings.clone());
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

    match subagent_cmd {
        SubagentCommands::Create { agent: agent_type, isolation, agents, agents_file } => {
            create::run(agent_type, isolation, agents, agents_file, &agent);
        }
        SubagentCommands::List => {
            list::run(&agent);
        }
        SubagentCommands::Status { uuid } => {
            status::run(uuid, &agent);
        }
        SubagentCommands::Terminate { uuid } => {
            terminate::run(uuid, &agent);
        }
        SubagentCommands::Send { uuid, message } => {
            send::run(uuid, message, &agent);
        }
    }
}
