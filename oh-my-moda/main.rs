use clap::{Parser, CommandFactory};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::tool::{BashTool, FsTool};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use std::sync::Arc;
use tokio;

/// ommd - A Rust implementation of Claude Code connected to moda model
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Run the agentic loop
    #[arg(short, long)]
    run: bool,

    /// Show configuration
    #[arg(short, long)]
    config: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.config {
        println!("Configuration placeholder");
        return;
    }

    if args.run {
        // Load settings
        let settings = Settings::load().unwrap_or_default();

        // Get model configuration
        let endpoint = settings.model_endpoint().unwrap_or_else(|| "https://api.moda.ai/v1".to_string());
        let api_key = settings.model_api_key().expect("MODA_API_KEY not set in settings or environment");

        // Create the model
        let model = ModaModel::new(endpoint, Some(api_key));
        let mut agent = Agent::new(Arc::new(model));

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
        return;
    }

    // If no arguments, print help
    let _ = Args::command().print_help();
}
