use clap::{Parser, Subcommand};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::session::{SessionManager, SessionCommands};
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_agent::tool::jupyter::JupyterTool;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use std::sync::Arc;
use tokio;

/// ommd - A Rust implementation of Claude Code connected to moda model
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long)]
    jupyter_kernel: bool,
    #[command(subcommand)]
    command: Commands,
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
            let settings = Settings::load().unwrap_or_default();

            // Get model configuration
            let endpoint = settings.model_endpoint().unwrap_or_else(|| "http://127.0.0.1:4000".to_string());
            let api_key = settings.model_api_key().expect("MODA_API_KEY not set in settings or environment");

            // Create the model
            let model = ModaModel::new(endpoint, Some(api_key));
            let mut agent = Agent::new(Arc::new(model));

            // Register basic tools
            agent.register_tool(FsTool::new());
            agent.register_tool(BashTool::new());
            agent.register_tool(JupyterTool::new());

            let prompt = if args.jupyter_kernel {
                "Please install Jupyter core, start a notebook server in the current directory, execute a code cell that prints 'hello world', and then shutdown the server.".to_string()
            } else {
                "List the files in the current directory".to_string()
            };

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
        Commands::Config => {
            println!("Configuration placeholder");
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
