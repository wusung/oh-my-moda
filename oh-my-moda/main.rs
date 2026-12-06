use clap::{Parser, Subcommand};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::session::{SessionManager, SessionCommands};
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio;
use uuid::Uuid;

/// ommd - A Rust implementation of Claude Code connected to moda model
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,

    /// Resume a session by ID
    #[arg(long)]
    resume: Option<String>,

    /// Continue a session by ID (alias for --resume)
    #[arg(long)]
    continue_: Option<String>,

/// Enable debug mode
    #[arg(long, short = 'd')]
    debug: Option<std::ffi::OsString>,

    /// Write debug log to specified file
    #[arg(long)]
    debug_file: Option<std::path::PathBuf>,
    /// Allowed tools list (comma or space separated)
    #[arg(long)]
    allowed_tools: Option<String>,

    /// Disallowed tools list (comma or space separated)
    #[arg(long)]
    disallowed_tools: Option<String>,

    /// Path to a custom settings file
    #[arg(long)]
    settings: Option<std::path::PathBuf>,

    /// Comma-separated list of setting sources to load (user,project,local)
    #[arg(long)]
    setting_sources: Option<String>,

    /// Teleport to a session (optional session ID)
    #[arg(long, num_args(0..=1))]
    teleport: Option<Option<String>>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run the agentic loop
    Run,
    /// Show configuration
    Config,
    /// Manage background sessions
    Session(SessionCommands),
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Handle debug mode
    let debug_enabled = args.debug.is_some() || args.debug_file.is_some();
    let debug_filter = args.debug.as_ref().map(|s| s.to_string_lossy().into_owned());
    let debug_file = args.debug_file.clone();

    // Show current debug mode status and filter settings (FR-016-06)
    if debug_enabled {
        eprintln!("Debug mode: enabled");
        if let Some(ref filter) = debug_filter {
            eprintln!("Debug filter: {}", filter);
        } else {
            eprintln!("Debug filter: (none)");
        }
        if let Some(ref file) = debug_file {
            eprintln!("Debug file: {}", file.display());
        }
    } else {
        eprintln!("Debug mode: disabled");
    }

    // Set environment variables from command line arguments
    if let Some(settings_path) = &args.settings {
        std::env::set_var("OMMD_SETTINGS_FILE", settings_path.to_string_lossy());
    }
    if let Some(sources) = &args.setting_sources {
        std::env::set_var("OMMD_SETTING_SOURCES", sources);
    }

    match args.command {
        Commands::Run => {
            // Load settings
            let settings = Settings::load().unwrap_or_default();

            // Get model configuration
            let endpoint = settings.model_endpoint().unwrap_or_else(|| "http://127.0.0.1:4000".to_string());
            let api_key = settings.model_api_key().expect("MODA_API_KEY not set in settings or environment");

            // Create the model
            let model = ModaModel::new(endpoint, Some(api_key));
            let subagent_manager = Arc::new(SubagentManager::new(settings.as_ref().clone()));
            let mut session_manager = SessionManager::new(subagent_manager);

            // Check if teleport flag is present
            if let Some(teleport_option) = args.teleport {
                // Teleport mode
                let session_id_to_attach = match teleport_option {
                    Some(session_id) => {
                        // Specific session ID provided
                        uuid::Uuid::parse_str(&session_id).ok()
                    },
                    None => {
                        // No session ID provided, get the most recent session
                        session_manager.get_most_recent_session().map(|s| s.id)
                    }
                };

                if let Some(id) = session_id_to_attach {
                    // Attach to the session
                    if let Err(e) = session_manager.attach_session(&id) {
                        eprintln!("Failed to resume session {}: {}", id, e);
                        return;
                    }
                    // Set teleport mode to true
                    let mut sessions = session_manager.sessions.lock().map_err(|_| "lock poisoned")?;
                    if let Some(session) = sessions.get_mut(&id) {
                        session.teleport_mode = true;
                    }
                    println!("Teleported to session {}", id);
                } else {
                    eprintln!("No session available for teleport");
                    return;
                }
            } else {
                // Not in teleport mode: use existing logic for --resume/--continue or new agent
                let session_id = args
                    .resume
                    .or(args.continue_)
                    .and_then(|id| uuid::Uuid::parse_str(&id).ok());

                if let Some(id) = session_id {
                    // Resume existing session
                    if let Err(e) = session_manager.attach_session(&id) {
                        eprintln!("Failed to resume session {}: {}", id, e);
                        return;
                    }
                    println!("Resumed session {}", id);
                } else {
                    // Create and run a new agent with a simple test task
                    let mut agent = Agent::new(Arc::new(model.clone()));

                    // Apply tool allowlist/denylist from settings
                    if let Some(allowed) = &settings.allowed_tools {
                        agent.set_allowed_tools(allowed);
                    }
                    if let Some(disallowed) = &settings.disallowed_tools {
                        agent.set_disallowed_tools(disallowed);
                    }
                    // Override with command line arguments if provided
                    if let Some(allowed) = &args.allowed_tools {
                        agent.set_allowed_tools(allowed);
                    }
                    if let Some(disallowed) = &args.disallowed_tools {
                        agent.set_disallowed_tools(disallowed);
                    }

                    // Register basic tools
                    agent.register_tool(FsTool::new());
                    agent.register_tool(BashTool::new());

                    // For now, run a simple test task: list the current directory
                    let prompt = "List the files in the current directory".to_string();
                    match agent.run(prompt).await {
                        Ok(result) => {
                            println!("Agent result:");
                            println!("{}", result);
                        }
                        Err(e) => {
                            eprintln!("Error running agent: {}", e);
                        }
                    }
                }
            }
        }
        Commands::Config => {
            // Load settings
            let settings = Settings::load().unwrap_or_default();

            println!("Current tool allowlist/denylist configuration:");
            println!("  Allowed tools: {:?}", settings.allowed_tools);
            println!("  Disallowed tools: {:?}", settings.disallowed_tools);
        }
        Commands::Session(subcommand) => {
            // Load settings
            let settings = Settings::load().unwrap_or_default();
            let subagent_manager = Arc::new(SubagentManager::new(settings.as_ref().clone()));
            let session_manager = SessionManager::new(subagent_manager);

            match subcommand {
                SessionCommands::Agents => {
                    let sessions = session_manager.list_sessions();
                    if sessions.is_empty() {
                        println!("No background sessions.");
                    } else {
                        println!("Background sessions:");
                        for session in sessions {
                            println!(
                                "  ID: {}, Name: {:?}, Status: {}, Agent Type: {}",
                                session.id,
                                session.name,
                                session.status,
                                session.agent_type
                            );
                        }
                    }
                }
                SessionCommands::Attach { id } => {
                    let session_id = match uuid::Uuid::parse_str(&id) {
                        Ok(uuid) => uuid,
                        Err(_) => {
                            eprintln!("Invalid UUID format: {}", id);
                            return;
                        }
                    };
                    if let Err(e) = session_manager.attach_session(&session_id) {
                        eprintln!("Failed to attach to session: {}", e);
                    } else {
                        println!("Attached to session {}", id);
                    }
                }
                SessionCommands::Logs { id } => {
                    let session_id = match uuid::Uuid::parse_str(&id) {
                        Ok(uuid) => uuid,
                        Err(_) => {
                            eprintln!("Invalid UUID format: {}", id);
                            return;
                        }
                    };
                    match session_manager.get_session_logs(&session_id) {
                        Ok(logs) => {
                            println!("{}", logs);
                        }
                        Err(e) => {
                            eprintln!("Failed to get logs for session: {}", e);
                        }
                    }
                }
                SessionCommands::Stop { id } => {
                    let session_id = match uuid::Uuid::parse_str(&id) {
                        Ok(uuid) => uuid,
                        Err(_) => {
                            eprintln!("Invalid UUID format: {}", id);
                            return;
                        }
                    };
                    if let Err(e) = session_manager.stop_session(&session_id) {
                        eprintln!("Failed to stop session: {}", e);
                    } else {
                        println!("Stopped session {}", id);
                    }
                }
                SessionCommands::Kill { id } => {
                    let session_id = match uuid::Uuid::parse_str(&id) {
                        Ok(uuid) => uuid,
                        Err(_) => {
                            eprintln!("Invalid UUID format: {}", id);
                            return;
                        }
                    };
                    if let Err(e) = session_manager.kill_session(&session_id) {
                        eprintln!("Failed to kill session: {}", e);
                    } else {
                        println!("Killed session {}", id);
                    }
                }
                SessionCommands::Rm { id } => {
                    let session_id = match uuid::Uuid::parse_str(&id) {
                        Ok(uuid) => uuid,
                        Err(_) => {
                            eprintln!("Invalid UUID format: {}", id);
                            return;
                        }
                    };
                    if let Err(e) = session_manager.remove_session(&session_id) {
                        eprintln!("Failed to remove session: {}", e);
                    } else {
                        println!("Removed session {}", id);
                    }
                }
                SessionCommands::Respawn => {
                    match session_manager.respawn_all_sessions() {
                        Ok(count) => {
                            println!("Respawned {} sessions", count);
                        }
                        Err(e) => {
                            eprintln!("Failed to respawn sessions: {}", e);
                        }
                    }
                }
                SessionCommands::RespawnOne { id } => {
                    let session_id = match uuid::Uuid::parse_str(&id) {
                        Ok(uuid) => uuid,
                        Err(_) => {
                            eprintln!("Invalid UUID format: {}", id);
                            return;
                        }
                    };
                    if let Err(e) = session_manager.respawn_session(&session_id) {
                        eprintln!("Failed to respawn session: {}", e);
                    } else {
                        println!("Respawned session {}", id);
                    }
                }
            }
        }
    }
}