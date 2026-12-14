use crate::*;

pub(crate) fn run(verbose: bool, args: &Args, mcp_config: &McpConfig) {
    // Actual plugin listing logic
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

    if agent.loaded_plugins.is_empty() {
        println!("No plugins installed");
        return;
    }

    println!("Installed plugins:");
    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
        if verbose {
            println!("  [{}]:", i + 1);
            for skill in &loaded_plugin_set.skills {
                println!("    - Name: {}", skill.name);
                println!("      Description: {}", skill.description);
                println!("      Dir: {}", skill.dir.display());
                if let Some(script) = &skill.script_path {
                    println!("      Script: {}", script.display());
                }
                println!();
            }
        } else {
            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                .map(|s| s.name.clone())
                .collect();
            println!("  [{}]: {}", i + 1, skill_names.join(", "));
        }
    }
}
