use clap::{Parser, CommandFactory};
use oh_my_omda_agent::agent::Agent;
use oh_my_omda_agent::tool::{BashTool, FsTool};
use oh_my_omda_config::settings::Settings;
use oh_my_omda_model::moda::ModaModel;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio;
use crate::remote_control::{RemoteControlServer, RemoteControlClient};

mod remote_control;

/// omd - A Rust implementation of Claude Code connected to moda model
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Run the agentic loop
    #[arg(short, long)]
    run: bool,

    /// Show configuration
    #[arg(short, long)]
    config: bool,

    /// Enable remote control server
    #[arg(long, value_name = "NAME", num_args = 0..=1, require_equals = true, default_missing_value = "default")]
    remote_control: Option<String>,

    /// Remote control client: connect to server
    #[arg(long, value_name = "SERVER_IP")]
    remote_control_client: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.config {
        println!("Configuration placeholder");
        return;
    }

    // Handle remote control server
    if let Some(session_name) = args.remote_control {
        let bind_addr: SocketAddr = "0.0.0.0:15001".parse()
            .expect("Invalid bind address");
        let authorized_keys = vec!["test-key".to_string()]; // In real implementation, load from config
        let server = RemoteControlServer::new(bind_addr, authorized_keys, session_name).await
            .expect("Failed to start remote control server");

        // Run server in background
        tokio::spawn(async move {
            if let Err(e) = server.run().await {
                eprintln!("Remote control server error: {}", e);
            }
        });
    }

    // Handle remote control client
    if let Some(server_ip) = args.remote_control_client {
        let client = RemoteControlClient::new(format!("{}:15001", server_ip));
        if let Err(e) = client.connect().await {
            eprintln!("Remote control client error: {}", e);
            std::process::exit(1);
        }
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
