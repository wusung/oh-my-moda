use clap::{Parser, CommandFactory};
use oh_my_omda_agent::agent::Agent;
use oh_my_omda_agent::loop_::AgenticLoop;
use oh_my_omda_agent::slash_commands::SlashCommandHandler;
use oh_my_omda_agent::subagent::{AgentType, IsolationMode};
use oh_my_omda_agent::tool::{BashTool, FsTool, ReadTool, WriteTool, EditTool, GlobTool, GrepTool, WebFetchTool, McpTool};
use oh_my_omda_config::settings::{PermissionMode, Settings};
use oh_my_omda_model::moda::ModaModel;
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::Arc;
use tokio;

/// Represents an agent type definition as expected from JSON.
#[derive(Debug, Deserialize, Serialize)]
struct JsonAgentType {
    pub name: String,
    pub description: String,
    pub prompt: String,
    pub tools: Option<Vec<String>>,
    pub default_isolation: Option<String>, // Will be converted to IsolationMode
}

/// Load agent type definitions from a JSON string or file.
///
/// The JSON can be either:
/// - A single object representing one agent type
/// - An array of objects representing multiple agent types
/// - A file path pointing to a JSON file containing either of the above
fn load_agent_types_from_json(input: &str) -> Result<HashMap<String, AgentType>, Box<dyn std::error::Error>> {
    // First, check if the input is a file path
    let content = if fs::metadata(input).is_ok() {
        fs::read_to_string(input)?
    } else {
        input.to_string()
    };

    // Parse the JSON
    let json_value: serde_json::Value = serde_json::from_str(&content)?;

    let mut agent_types = HashMap::new();

    // Handle single object or array
    if json_value.is_object() {
        // Single agent type
        let agent_type = json_to_agent_type(&json_value)?;
        agent_types.insert(agent_type.name.clone(), agent_type);
    } else if json_value.is_array() {
        // Array of agent types
        for item in json_value.as_array().unwrap() {
            let agent_type = json_to_agent_type(item)?;
            agent_types.insert(agent_type.name.clone(), agent_type);
        }
    } else {
        return Err("JSON must be an object or array of objects".into());
    }

    Ok(agent_types)
}

/// Convert a JSON value to an AgentType struct.
fn json_to_agent_type(json: &serde_json::Value) -> Result<AgentType, Box<dyn std::error::Error>> {
    let name = json["name"]
        .as_str()
        .ok_or("Missing or invalid 'name' field")?
        .to_string();
    let description = json["description"]
        .as_str()
        .ok_or("Missing or invalid 'description' field")?
        .to_string();
    let prompt = json["prompt"]
        .as_str()
        .ok_or("Missing or invalid 'prompt' field")?
        .to_string();
    let tools = json["tools"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_else(Vec::new);
    let default_isolation = match json["default_isolation"].as_str() {
        Some("worktree") => Some(IsolationMode::Worktree),
        Some("remote") => Some(IsolationMode::Remote),
        Some("none") | None => Some(IsolationMode::None),
        _ => None,
    };

    Ok(AgentType {
        name,
        description,
        prompt,
        tools,
        default_isolation,
    })
}

/// Register tools based on an optional filter of allowed tool names.
/// If allowed_tools is None, all standard tools are registered.
/// If allowed_tools is Some(set), only tools in the set are registered.
fn register_tools_by_filter(
    agent: &mut Agent,
    allowed_tools: Option<&HashSet<String>>,
    settings: &Settings,
) {
    // Define all available tools with their constructors
    let all_tools: Vec<(String, Box<dyn Fn() -> Arc<dyn Tool>>)> = vec![
        ("fs".to_string(), Box::new(|| Arc::new(FsTool::new()))),
        ("bash".to_string(), Box::new(|| Arc::new(BashTool::new()))),
        ("read".to_string(), Box::new(|| Arc::new(ReadTool::new()))),
        ("write".to_string(), Box::new(|| Arc::new(WriteTool::new()))),
        ("edit".to_string(), Box::new(|| Arc::new(EditTool::new()))),
        ("glob".to_string(), Box::new(|| Arc::new(GlobTool::new()))),
        ("grep".to_string(), Box::new(|| Arc::new(GrepTool::new()))),
        ("webfetch".to_string(), Box::new(|| Arc::new(WebFetchTool::new()))),
        ("mcp".to_string(), Box::new(|| Arc::new(McpTool::new(settings.clone())))),
    ];

    // Clear existing tools (if any) and register based on filter
    agent.tools.clear();
    for (name, constructor) in all_tools {
        if let Some(allowed) = allowed_tools {
            if allowed.contains(&name) {
                agent.tools.insert(name, constructor());
            }
        } else {
            // No filter, register all tools
            agent.tools.insert(name, constructor());
        }
    }
}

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

    /// Set permission mode
    #[arg(long)]
    permission_mode: Option<PermissionMode>,

    /// Query current permission mode
    #[arg(long)]
    query_permission_mode: bool,

    /// Path to MCP configuration file
    #[arg(long)]
    mcp_config: Option<String>,

    /// Specify agent type for the main agent (built-in or custom)
    #[arg(long)]
    agent: Option<String>,

    /// Load custom agent definitions from JSON string or file
    #[arg(long)]
    agents: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.config {
        println!("Configuration placeholder");
        return;
    }

    if args.query_permission_mode {
        // Load settings and show current permission mode
        let settings = Settings::load().unwrap_or_default();
        println!("Current permission mode: {}", settings.permissions.mode);
        return;
    }

    if args.run {
        // Load settings
        let mut settings = Settings::load().unwrap_or_default();

        // Override permission mode if specified via command line
        if let Some(mode) = args.permission_mode {
            settings.permissions.mode = mode;
        }

        // Load MCP configuration if specified
        if let Some(config_path) = &args.mcp_config {
            if let Ok(mcp_settings) = Settings::from_file(config_path) {
                settings.mcp_servers = mcp_settings.mcp_servers;
            }
        }

        // Get model configuration
        let endpoint = settings.model_endpoint().unwrap_or_else(|| "https://api.moda.ai/v1".to_string());
        let api_key = settings.model_api_key().expect("MODA_API_KEY not set in settings or environment");

        // Create the model
        let model = ModaModel::new(endpoint, Some(api_key));

        // Load custom agent definitions from --agents if provided
        let mut custom_agent_types = HashMap::new();
        if let Some(agents_arg) = &args.agents {
            match load_agent_types_from_json(agents_arg) {
                Ok(types) => {
                    custom_agent_types = types;
                }
                Err(e) => {
                    eprintln!("Error loading agent definitions: {}", e);
                    // Continue without custom types
                }
            }
        }

        // Create the agent (this will register built-in agent types)
        let mut agent = Agent::new(Arc::new(model), Arc::new(settings.clone()));

        // Register custom agent types (overriding built-in if same name)
        for (name, agent_type) in custom_agent_types {
            agent.subagent_manager.register_agent_type(agent_type);
        }

        // Determine which agent type to use for the main agent
        let main_agent_type_name = args.agent.as_deref().unwrap_or("default");
        let main_agent_type = agent
            .subagent_manager
            .agent_types
            .get(main_agent_type_name)
            .cloned()
            .unwrap_or_else(|| {
                // Fallback to default if not found
                AgentType {
                    name: "default".to_string(),
                    description: "General purpose agent".to_string(),
                    prompt: "You are a helpful AI assistant.".to_string(),
                    tools: vec![],
                    default_isolation: Some(IsolationMode::None),
                }
            });

        // Filter tools based on the agent type's tool list (if specified)
        // If the tools list is empty, we register all tools (as before)
        let allowed_tools: Option<HashSet<String>> = if main_agent_type.tools.is_empty() {
            None
        } else {
            Some(main_agent_type.tools.iter().cloned().collect())
        };

        // Register tools based on allowed_tools
        register_tools_by_filter(
            &mut agent,
            allowed_tools.as_ref(),
            &settings,
        );

        // Set up system prompt from agent type (we'll prepend it to user input)
        let system_prompt = main_agent_type.prompt;

        println!("omd - Agent connected to moda model");
        println!(   "Agent type: {}", main_agent_type_name);
        println!("Type /help for available commands, or Ctrl+C to exit.");
        println!();

        // Interactive REPL loop
        loop {
            // Read user input
            let mut input = String::new();
            println!();
            print!("> ");
            std::io::Write::flush(&mut std::io::stdout()).unwrap();

            if std::io::stdin().read_line(&mut input).is_err() {
                // Handle Ctrl+C or EOF
                println!("\nGoodbye!");
                break;
            }

            let input = input.trim_end_matches('\n').trim_end_matches('\r').to_string();

            // Handle empty input
            if input.is_empty() {
                continue;
            }

            // Check for exit commands
            if input == "/exit" || input == "/quit" {
                println!("Goodbye!");
                break;
            }

            // Prepend system prompt if available
            let processed_input = if !system_prompt.is_empty() {
                format!("{}\n\n{}", system_prompt, input)
            } else {
                input
            };

            // Handle slash commands
            if processed_input.trim().starts_with('/') {
                // Create slash command handler with the agent's components
                let slash_handler = SlashCommandHandler::new(
                    agent.model.clone(),
                    agent.settings.clone(),
                    agent.subagent_manager.clone(),
                    Arc::new(Mutex::new(agent)),
                );
                match slash_handler.handle_command(&processed_input).await {
                    Ok(result) => {
                        println!("{}", result);
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                    }
                }
                continue;
            }

            // Process the input through the agentic loop
            match agent.run(processed_input).await {
                Ok(result) => {
                    println!("{}", result);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }
        return;
    }

    // If no arguments, print help
    let _ = Args::command().print_help();
}