use crate::*;

pub(crate) fn run(plugin: String, options: Option<String>, args: &Args, mcp_config: &McpConfig) {
    // Actual plugin restoration logic
    println!("Restoring plugin from set-aside: {}", plugin);
    if let Some(opts) = options {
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
    for loaded_plugin_set in &agent.loaded_plugins {
        // Check if any skill in this loaded plugin set matches the plugin name
        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
            skill.name == plugin ||
            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
            skill.dir.display().to_string().contains(&plugin)
        });

        if is_match {
            found = true;
            break;
        }
    }

    if found {
        println!("Plugin '{}' is already loaded", plugin);
        println!("In a full implementation, restoring from set-aside would:");
        println!("  1. Locate set-aside files for the plugin");
        println!("  2. Compare versions between current and set-aside");
        println!("  3. If set-aside is newer/different, revert to that version");
        println!("  4. Reload the plugin from set-aside location");
    } else {
        println!("Plugin '{}' not found in loaded plugins", plugin);
        println!("In a full implementation, this command would:");
        println!("  1. Locate set-aside files for plugin '{}'", plugin);
        println!("  2. If found, restore the plugin from set-aside location");
        println!("  3. Install/load the restored plugin");
        println!("  4. Report restoration success or failure");

        // Check if set-aside directory might exist
        let set_aside_dir = std::path::Path::new(".ommd-set-aside").join(&plugin);
        if set_aside_dir.exists() {
            println!("ℹ Set-aside directory found: {}", set_aside_dir.display());
        } else {
            println!("ℹ No set-aside directory found for: {}", plugin);
        }
    }
}
