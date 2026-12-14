use crate::*;

pub(crate) fn run(directory: Option<String>, name: String, description: Option<String>, author: Option<String>, args: &Args, mcp_config: &McpConfig) {
    // New is just an alias for init - reuse the init logic
    println!("Creating new plugin project (alias for init)");
    if let Some(d) = &directory {
        println!("Directory: {}", d);
    }
    println!("Name: {}", name);
    if let Some(desc) = &description {
        println!("Description: {}", desc);
    }
    if let Some(auth) = &author {
        println!("Author: {}", auth);
    }

    // Delegate to the Init command logic
    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.allowed_tools.clone(), args.disallowed_tools.clone());
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let mut agent = Agent::new(Arc::new(ModaModel::new(
        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
        settings.model_api_key()
    )), settings.clone());

    // Register basic tools
    agent.register_tool(BashTool::new());
    agent.register_tool(ReadTool::new());
    agent.register_tool(WriteTool::new());
    agent.register_tool(EditTool::new());
    agent.register_tool(FsTool::new());
    agent.register_tool(GlobTool::new());
    agent.register_tool(GrepTool::new());
    agent.register_tool(WebFetchTool::new());
    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

    // Reuse the Init command implementation by creating Init variant and calling it
    // Since we can't easily call the variant directly, we'll duplicate the core logic
    // In a real implementation, we'd refactor this into a shared function
    let target_dir = match &directory {
        Some(dir) => std::path::Path::new(dir),
        None => std::path::Path::new("."),
    };

    let plugin_name = &name;
    let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
    let plugin_author = author.as_deref().unwrap_or("Unknown");

    println!("Initializing new plugin project");
    println!("  Directory: {}", target_dir.display());
    println!("  Name: {}", plugin_name);
    println!("  Description: {}", plugin_description);
    println!("  Author: {}", plugin_author);

    // Create the plugin directory structure
    let plugin_dir = target_dir.join(&plugin_name);
    let skill_md_path = plugin_dir.join("SKILL.md");

    // Create directories
    if let Err(e) = std::fs::create_dir_all(&plugin_dir) {
        eprintln!("Error creating plugin directory: {}", e);
        return;
    }

    // Create SKILL.md file
    let skill_md_content = format!(
        "---\nname: {}\ndescription: {}\nauthor: {}\n---\n\n# {}\n\nThis is a plugin for ommd.\n\n## Installation\n\nThis plugin can be installed with:\n\n```\nommd plugin install {}\n```\n\n## Usage\n\nDocumentation for using this plugin goes here.\n",
        plugin_name, plugin_description, plugin_author, plugin_name, plugin_name
    );

    if let Err(e) = std::fs::write(&skill_md_path, skill_md_content) {
        eprintln!("Error creating SKILL.md file: {}", e);
        return;
    }

    println!("✓ Created plugin directory: {}", plugin_dir.display());
    println!("✓ Created SKILL.md: {}", skill_md_path.display());
    println!("\nPlugin initialization complete!");
    println!("To use your plugin:");
    println!("  1. Navigate to the plugin directory: cd {}", plugin_dir.display());
    println!("  2. Install it with: ommd plugin install .");
}
