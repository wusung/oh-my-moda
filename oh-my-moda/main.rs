use clap::{Parser, Subcommand};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::session::{SessionManager, SessionCommands};
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_agent::history::{self, HistoryEntry, HistoryRecorder};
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

    /// When resuming, create a new session ID instead of reusing the original
    #[arg(long)]
    fork_session: bool,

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
                // Not in teleport mode: handle --resume/--continue with optional --fork-session
                let session_id = args
                    .resume
                    .or(args.continue_)
                    .and_then(|id| uuid::Uuid::parse_str(&id).ok());

                // Handle --fork-session flag
                if args.fork_session {
                    if let Some(id) = session_id {
                        // Fork the session: create a new session ID while preserving history
                        println!("Forking session {}...", id);

                        // Read history from the original session
                        let history_path = format!("{}.messages.jsonl", id);
                        let history_entries = match history::read_history(Path::new(&history_path)) {
                            Ok(entries) => entries,
                            Err(e) => {
                                eprintln!("Warning: Failed to read history for session {}: {}", id, e);
                                Vec::new() // Continue with empty history if we can't read it
                            }
                        };

                        // Create a new session
                        let new_session_id = match session_manager.create_session(None, "default", None) {
                            Ok(id) => id,
                            Err(e) => {
                                eprintln!("Failed to create new session: {}", e);
                                // Fall back to using the original session
                                if let Err(e) = session_manager.attach_session(&id) {
                                    eprintln!("Failed to resume session {}: {}", id, e);
                                    return;
                                }
                                println!("Resumed session {} (fork failed)", id);
                                let mut agent = Agent::new(Arc::new(model.clone()));
                                agent.register_tool(FsTool::new());
                                agent.register_tool(BashTool::new());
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
                                return;
                            }
                        };

                        // Set up history recorder for the new session with copied history
                        let new_history_path = format!("{}.messages.jsonl", new_session_id);
                        let mut new_history_entries = history_entries.clone();
                        let recorder = HistoryRecorder::open(PathBuf::from(&new_history_path), new_history_entries);

                        // Attach to the new session
                        if let Err(e) = session_manager.attach_session(&new_session_id) {
                            eprintln!("Failed to attach to new session {}: {}", new_session_id, e);
                            return;
                        }
                        println!("Forked to new session {}", new_session_id);

                        // Create and run agent with the new session's history
                        let mut agent = Agent::new(Arc::new(model.clone()));
                        agent.set_history_recorder(Some(recorder));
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
                    } else {
                        // --fork-session used without --resume or --continue
                        eprintln!("Warning: --fork-session has no effect without --resume or --continue");
                        // Create and run a new agent with a simple test task
                        let mut agent = Agent::new(Arc::new(model.clone()));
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
                } else {
                    --fork-session not used, proceed with normal logic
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