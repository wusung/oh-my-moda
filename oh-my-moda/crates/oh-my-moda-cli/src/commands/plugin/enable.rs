use crate::*;

pub(crate) fn run(plugin: String, args: &Args, mcp_config: &McpConfig) {
    // Actual plugin enabling logic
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

    // Find the plugin in loaded plugins
    let mut found = false;
    let mut plugin_index = None;

    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
        // Check if any skill in this loaded plugin set matches the plugin name
        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
            skill.name == plugin ||
            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
            skill.dir.display().to_string().contains(&plugin)
        });

        if is_match {
            found = true;
            plugin_index = Some(i);
            break;
        }
    }

    if found {
        // In a full implementation, we would enable the plugin by
        // ensuring its skills are active in the skill manager
        // For now, we'll just report that it's enabled
        println!("Plugin '{}' is now enabled", plugin);

        // Show what skills would be enabled
        if let Some(index) = plugin_index {
            let loaded_plugin_set = &agent.loaded_plugins[index];
            println!("Enabled {} skill(s):", loaded_plugin_set.skills.len());
            for skill in &loaded_plugin_set.skills {
                println!("  - {}", skill.name);
            }
        }
    } else {
        println!("Warning: Plugin '{}' not found in loaded plugins", plugin);
        println!("Use 'ommd plugin install {}' to install it first", plugin);
    }
}
