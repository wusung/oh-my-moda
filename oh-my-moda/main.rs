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

    /// --tools flag to specify which built-in tools to make available.
    #[arg(long, value_name = "TOOLS", value_parser = parse_tools)]
    tools: Option<Vec<String>>,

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

    match args.command {
        Commands::Run => {
            // Load settings
            let mut settings = Settings::load().unwrap_or_default();

            // Apply --tools CLI flag if provided (overrides settings)
            if let Some(tools) = &args.tools {
                settings.tools = Some(
                    tools
                        .split(|c: char| c == ',' || c.is_whitespace())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string())
                        .collect(),
                );
            }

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
                    let mut agent = Agent::new(Arc::new(model.clone()), Arc::new(settings.clone()));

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

            println!("Current tools configuration:");
            println!("  Tools: {:?}", settings.tools);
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

/// Parse the --tools value. Returns an error listing valid values on failure.
fn parse_tools(s: &str) -> Result<Vec<String>, String> {
    let tools: Vec<String> = s
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if tools.is_empty() {
        Err("--tools requires at least one tool name".to_string())
    } else {
        Ok(tools)
    }
}