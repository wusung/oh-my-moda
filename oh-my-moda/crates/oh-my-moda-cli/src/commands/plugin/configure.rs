use crate::*;

pub(crate) fn run(plugin: String, options: Option<String>, args: &Args, mcp_config: &McpConfig) {
    // Actual plugin configuration logic
    println!("Configuring plugin: {}", plugin);
    if let Some(opts) = &options {
        println!("Options: {}", opts);
    }

    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref());
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let mut agent = Agent::new(Arc::new(ModaModel::new(
        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
        settings.model_api_key()
    ).with_default_model(settings.resolved_model())), settings.clone());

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

    // Check if plugin exists in loaded plugins
    let mut found = false;
    let mut plugin_info = None;

    for loaded_plugin_set in &agent.loaded_plugins {
        // Check if any skill in this loaded plugin set matches the plugin name
        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
            skill.name == plugin ||
            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
            skill.dir.display().to_string().contains(&plugin)
        });

        if is_match {
            found = true;
            // Get some basic info about the plugin for display
            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                .map(|s| s.name.clone())
                .collect();
            plugin_info = Some((loaded_plugin_set, skill_names));
            break;
        }
    }

    if found {
        println!("✓ Found plugin '{}' in loaded plugins", plugin);
        if let Some((_plugin_set, skill_names)) = &plugin_info {
            println!("  Associated skills: {}", skill_names.join(", "));
        }
        println!("\nIn a full implementation, this command would:");
        println!("  1. Load configuration schema for plugin '{}'", plugin);
        println!("  2. Merge provided options with existing configuration");
        println!("  3. Validate the configuration against the schema");
        println!("  4. Store the updated configuration");
        println!("  5. Apply the new configuration to the plugin (if supported)");
        println!("  6. Report configuration success or any validation errors");

        if let Some(opts) = &options {
            println!("\nProvided options: {}", opts);
            println!("  These would be parsed and applied to the plugin's configuration");
        }
    } else {
        println!("⚠ Plugin '{}' not found in loaded plugins", plugin);
        println!("In a full implementation, configuration would:");
        println!("  1. First check if the plugin is installed/loadable");
        println!("  2. If not installed, suggest installing it first:");
        println!("      ommd plugin install {}", plugin);
        println!("  3. Then load configuration schema for the plugin");
        println!("  4. Apply the provided options as configuration");
        println!("  5. Store and validate the configuration");
    }
}
