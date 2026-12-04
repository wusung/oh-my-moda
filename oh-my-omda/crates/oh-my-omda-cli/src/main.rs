use clap::{Parser, CommandFactory};
use oh_my_omda_agent::agent::Agent;
use oh_my_omda_agent::slash_commands::SlashCommandHandler;
use oh_my_omda_config::settings::Settings;
use oh_my_omda_model::moda::ModaModel;
use std::sync::Arc;
use serde_json;
use std::io::{self, Write};
use tokio::sync::Mutex;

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

    /// Disable all slash commands
    #[arg(long, default_value_t = false)]
    disable_slash_commands: bool,

    /// Run in interactive mode
    #[arg(long, action = clap::ArgAction::SetTrue)]
    interactive: bool,

    /// Print the given text and exit
    #[arg(long)]
    print: Option<String>,

    /// Append custom text to the system prompt
    #[arg(long)]
    append_system_prompt: Option<String>,

    /// Run in background mode (daemon)
    #[arg(short = 'b', long)]
    background: bool,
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

fn main() {
    let args = Args::parse();

    if args.background {
        use std::io::Write as _;

        // Machine-readable stdout (subcommand path) keeps stdout clean; banner goes to stderr.
        if args.command.is_some() {
            eprintln!("Background mode started");
        } else {
            println!("Background mode started");
            let _ = std::io::stdout().flush();
        }

        use daemonize::{Daemonize, Stdio};
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let _ = std::fs::create_dir_all(cwd.join("logs"));
        let daemon = match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(cwd.join("logs").join("omd.log"))
        {
            Ok(log_file) => Daemonize::new().stderr(Stdio::from(log_file)),
            Err(_) => Daemonize::new(),
        }
        // Unique pid file per invocation: a shared fixed path makes concurrent
        // invocations fail the lock (ENOLCK), which silently killed the grandchild.
        .pid_file(cwd.join("logs").join(format!("omd-{}.pid", std::process::id())))
        .chown_pid_file(true)
        .working_directory(&cwd)
        .umask(0o027)
        // stdout is inherited so the daemon's stdout matches non-background output (AC-036-01);
        // stdin goes to /dev/null (built-in) and stderr to logs/omd.log.
        .stdout(Stdio::keep());

        match daemon.start() {
            // Parent process exits inside start(); the grandchild continues into async_main.
            Ok(_) => {}
            Err(e) => {
                eprintln!("Failed to daemonize: {}", e);
                std::process::exit(1);
            }
        }
    }

    let runtime = tokio::runtime::Runtime::new().expect("failed to build tokio runtime");
    runtime.block_on(async_main(args));
}

async fn async_main(args: Args) {

    match args.command {
        Some(Commands::ForwardSubagent { subagent_type, prompt, task_id, metadata }) => {
            let settings = Settings::load().expect("Failed to load settings");
            let endpoint = settings.model_endpoint().unwrap_or_else(|| "https://api.moda.ai/v1".to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, Arc::new(settings));
            agent.system_prompt_append = args.append_system_prompt;

            let metadata = metadata.map(|s| serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({})));
            let result = agent.forward_subagent(&subagent_type, &prompt, task_id, metadata).await;
            match result {
                Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        None => {
            if args.disable_slash_commands {
                if args.interactive {
                    eprintln!("Error: slash commands are disabled");
                    std::process::exit(2);
                }
            }
            if args.startup_download {
                if let Err(e) = download_startup_file().await {
                    eprintln!("Startup download failed: {}", e);
                    std::process::exit(1);
                }
            } else if let Some(text) = args.print {
                println!("{}", text);
                std::process::exit(0);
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

/// Interactive loop for handling slash commands.
async fn interactive_loop() {
    println!("Starting interactive session. Type /help for available commands.");

    let args = Args::parse();
    let settings = Settings::load().expect("Failed to load settings");
    let endpoint = settings.model_endpoint().unwrap_or_else(|| "https://api.moda.ai/v1".to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key));
    let mut agent = Agent::new(model, Arc::new(settings));
    agent.system_prompt_append = args.append_system_prompt;
    let agent = Arc::new(std::sync::Mutex::new(agent));

    // Initialize SlashCommandHandler
    let subagent_manager = agent.lock().unwrap().subagent_manager.clone();
    let slash_handler = SlashCommandHandler::new(
        agent.lock().unwrap().model.as_ref(),
        Settings::load().expect("Failed to load settings"),
        subagent_manager,
        agent.clone(),
    );

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            eprintln!("Error reading input");
            continue;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        // Check for slash command
        if input.starts_with('/') {
            match slash_handler.handle_command(input).await {
                Ok(output) => println!("{}", output),
                Err(e) => eprintln!("Error: {}", e),
            }
            // Exit on /exit or /quit
            if input == "/exit" || input == "/quit" {
                break;
            }
        } else {
            println!("Non-slash input: {}", input);
        }
    }
}
