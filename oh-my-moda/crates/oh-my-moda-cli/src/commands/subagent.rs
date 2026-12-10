use crate::*;

pub(crate) async fn run(subagent_cmd: SubagentCommands, args: Args, mcp_config: McpConfig) {
    let settings = Arc::new(load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref()));
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key));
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
            // Load additional agent types if provided
            if let Some(agents_input) = agents {
                if let Err(e) = agent.subagent_manager.load_agent_types_from_json(&agents_input, agents_file) {
                    eprintln!("Warning: failed to load agent types: {}", e);
                }
            }

            let isolation_mode = match isolation.as_str() {
                "none" => IsolationMode::None,
                "worktree" => IsolationMode::Worktree,
                "remote" => IsolationMode::Remote,
                _ => {
                    eprintln!("Invalid isolation mode: {}, defaulting to 'none'", isolation);
                    IsolationMode::None
                }
            };

            match agent.subagent_manager.create_subagent(&agent_type, Some(isolation_mode)) {
                Ok(subagent_id) => println!("Created subagent: {}", subagent_id),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        SubagentCommands::List => {
            let subagents = agent.subagent_manager.list_subagents();
            if subagents.is_empty() {
                println!("No active subagents.");
            } else {
                println!("Active subagents:");
                for subagent in subagents {
                    println!("- {}: {} (isolation: {:?}, status: {:?})", subagent.id, subagent.agent_type, subagent.isolation, subagent.status);
                }
            }
        }
        SubagentCommands::Status { uuid } => {
            match Uuid::parse_str(&uuid) {
                Ok(id) => {
                    if let Some(subagent) = agent.subagent_manager.get_subagent(&id) {
                        println!("Subagent {}:", id);
                        println!("- Type: {}", subagent.agent_type);
                        println!("- Isolation: {:?}", subagent.isolation);
                        println!("- Status: {:?}", subagent.status);
                    } else {
                        eprintln!("Subagent not found: {}", id);
                    }
                }
                Err(e) => eprintln!("Invalid UUID: {}", e),
            }
        }
        SubagentCommands::Terminate { uuid } => {
            match Uuid::parse_str(&uuid) {
                Ok(id) => {
                    if let Err(e) = agent.subagent_manager.terminate_subagent(&id) {
                        eprintln!("Error: {}", e);
                    } else {
                        println!("Terminated subagent: {}", id);
                    }
                }
                Err(e) => eprintln!("Invalid UUID: {}", e),
            }
        }
        SubagentCommands::Send { uuid, message } => {
            match Uuid::parse_str(&uuid) {
                Ok(id) => {
                    if let Err(e) = agent.subagent_manager.send_message(&id, &message) {
                        eprintln!("Error: {}", e);
                    } else {
                        println!("Message sent to subagent: {}", id);
                    }
                }
                Err(e) => eprintln!("Invalid UUID: {}", e),
            }
        }
    }
}
