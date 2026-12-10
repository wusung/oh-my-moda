use crate::*;

pub(crate) async fn run(session_cmd: SessionCommands, args: Args, mcp_config: McpConfig) {
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let tools = args.tools.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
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
        SessionCommands::Agents => {
            let sessions = session_manager.list_sessions();
            if sessions.is_empty() {
                println!("No background sessions.");
            } else {
                println!("Background sessions:");
                for session in sessions {
                    let _worktree_display = session.worktree_path.as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "-".to_string());
                    println!("- ID: {}, Name: {:?}, Status: {}, Agent Type: {}",
                           session.id, session.name, session.status, session.agent_type);
                }
            }
        }
        SessionCommands::Attach { id } => {
            // Try to parse as UUID first, if it fails, treat as session name
            let session = if let Ok(uid) = Uuid::parse_str(&id) {
                // Try to find by UUID
                session_manager.get_session(&uid)
            } else {
                // Try to find by name
                let sessions = session_manager.list_sessions();
                sessions.into_iter()
                    .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
            };

            if let Some(session) = session {
                if let Err(e) = session_manager.attach_session(&session.id) {
                    eprintln!("Failed to attach to session: {}", e);
                } else {
                    println!("Attached to session {}", id);
                }
            } else {
                eprintln!("Session not found: {}", id);
            }
        }
        SessionCommands::Logs { id } => {
            // Try to parse as UUID first, if it fails, treat as session name
            let session = if let Ok(uid) = Uuid::parse_str(&id) {
                // Try to find by UUID
                session_manager.get_session(&uid)
            } else {
                // Try to find by name
                let sessions = session_manager.list_sessions();
                sessions.into_iter()
                    .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
            };

            if let Some(session) = session {
                match session_manager.get_session_logs(&session.id) {
                    Ok(logs) => {
                        println!("{}", logs);
                    }
                    Err(e) => eprintln!("Failed to get logs for session: {}", e),
                }
            } else {
                eprintln!("Session not found: {}", id);
            }
        }
        SessionCommands::Stop { id } => {
            // Try to parse as UUID first, if it fails, treat as session name
            let session = if let Ok(uid) = Uuid::parse_str(&id) {
                // Try to find by UUID
                session_manager.get_session(&uid)
            } else {
                // Try to find by name
                let sessions = session_manager.list_sessions();
                sessions.into_iter()
                    .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
            };

            if let Some(session) = session {
                if let Err(e) = session_manager.stop_session(&session.id) {
                    eprintln!("Failed to stop session: {}", e);
                } else {
                    println!("Stopped session {}", id);
                }
            } else {
                eprintln!("Session not found: {}", id);
            }
        }
        SessionCommands::Kill { id } => {
            // Kill is an alias for stop
            // Try to parse as UUID first, if it fails, treat as session name
            let session = if let Ok(uid) = Uuid::parse_str(&id) {
                // Try to find by UUID
                session_manager.get_session(&uid)
            } else {
                // Try to find by name
                let sessions = session_manager.list_sessions();
                sessions.into_iter()
                    .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
            };

            if let Some(session) = session {
                if let Err(e) = session_manager.kill_session(&session.id) {
                    eprintln!("Failed to kill session: {}", e);
                } else {
                    println!("Killed session {}", id);
                }
            } else {
                eprintln!("Session not found: {}", id);
            }
        }
        SessionCommands::Rm { id } => {
            // Try to parse as UUID first, if it fails, treat as session name
            let session = if let Ok(uid) = Uuid::parse_str(&id) {
                // Try to find by UUID
                session_manager.get_session(&uid)
            } else {
                // Try to find by name
                let sessions = session_manager.list_sessions();
                sessions.into_iter()
                    .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
            };

            if let Some(session) = session {
                if let Err(e) = session_manager.remove_session(&session.id) {
                    eprintln!("Failed to remove session: {}", e);
                } else {
                    println!("Removed session {}", id);
                }
            } else {
                eprintln!("Session not found: {}", id);
            }
        }
        SessionCommands::Respawn { id, all } => {
            if all {
                match session_manager.respawn_all_sessions() {
                    Ok(count) => {
                        println!("Respawned {} sessions", count);
                    }
                    Err(e) => {
                        eprintln!("Failed to respawn sessions: {}", e);
                    }
                }
            } else if let Some(session_id) = id {
                // Try to parse as UUID first, if it fails, treat as session name
                let session = if let Ok(uid) = Uuid::parse_str(&session_id) {
                    // Try to find by UUID
                    session_manager.get_session(&uid)
                } else {
                    // Try to find by name
                    let sessions = session_manager.list_sessions();
                    sessions.into_iter()
                        .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&session_id)))
                };

                if let Some(session) = session {
                    if let Err(e) = session_manager.respawn_session(&session.id) {
                        eprintln!("Failed to respawn session: {}", e);
                    } else {
                        println!("Respawned session {}", session_id);
                    }
                } else {
                    eprintln!("Session not found: {}", session_id);
                }
            } else {
                // If neither id nor all is specified, respawn all stopped sessions (default behavior)
                match session_manager.respawn_all_sessions() {
                    Ok(count) => {
                        println!("Respawned {} sessions", count);
                    }
                    Err(e) => {
                        eprintln!("Failed to respawn sessions: {}", e);
                    }
                }
            }
        }
    }
}
