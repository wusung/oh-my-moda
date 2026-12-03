use clap::{Parser, CommandFactory};
use oh_my_omda_agent::agent::Agent;
use oh_my_omda_config::settings::Settings;
use oh_my_omda_model::moda::ModaModel;
use std::sync::Arc;
use serde_json;

mod startup;
use startup::download_startup_file;

#[derive(Debug, clap::Args)]
struct ForwardSubagentArgs {
    /// The type of subagent to forward to (e.g., "claude", "explore").
    #[clap(long)]
    subagent_type: String,

    /// The prompt to forward to the subagent.
    #[clap(long)]
    prompt: String,

    /// Optional task ID for tracking.
    #[clap(long)]
    task_id: Option<String>,

    /// Optional metadata in JSON format.
    #[clap(long)]
    metadata: Option<String>,
}

#[derive(Debug, clap::Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Download startup files
    #[arg(long)]
    startup_download: bool,

    /// Run in interactive mode
    #[arg(long, action = clap::ArgAction::SetTrue)]
    interactive: bool,
}

#[derive(Debug, clap::Subcommand)]
enum Commands {
    /// Forward a prompt to a subagent
    ForwardSubagent {
        #[arg(long)]
        subagent_type: String,
        #[arg(long)]
        prompt: String,
        #[arg(long)]
        task_id: Option<String>,
        #[arg(long)]
        metadata: Option<String>,
    },
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    match args.command {
        Some(Commands::ForwardSubagent { subagent_type, prompt, task_id, metadata }) => {
            let settings = Settings::load().expect("Failed to load settings");
            let endpoint = settings.model_endpoint().unwrap_or_else(|| "https://api.moda.ai/v1".to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let agent = Agent::new(model, Arc::new(settings));

            let metadata = metadata.map(|s| serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({})));
            let result = agent.forward_subagent(&subagent_type, &prompt, task_id, metadata).await;
            match result {
                Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        None => {
            if args.startup_download {
                if let Err(e) = download_startup_file().await {
                    eprintln!("Startup download failed: {}", e);
                    std::process::exit(1);
                }
            } else if args.interactive {
                // 進入互動模式
                println!("Interactive mode. Type 'exit' to quit.");
                let mut rl = rustyline::DefaultEditor::new().expect("Failed to initialize readline");
                loop {
                    let readline = rl.readline(">> ");
                    match readline {
                        Ok(line) => {
                            let line = line.trim();
                            if line == "exit" {
                                println!("Exiting interactive mode.");
                                std::process::exit(0);
                            }
                            // 執行指令邏輯（簡化示範：echo）
                            println!("test");
                        }
                        Err(rustyline::error::ReadlineError::Interrupted) => {
                            println!("\nUse 'exit' to quit.");
                        }
                        Err(rustyline::error::ReadlineError::Eof) => {
                            println!("\nExiting interactive mode.");
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
            } else {
                println!("Hello, omda!");
                let _ = Args::command().print_help();
            }
        }
    }
}