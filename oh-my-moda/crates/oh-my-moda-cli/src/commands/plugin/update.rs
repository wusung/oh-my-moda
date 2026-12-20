use crate::*;

mod git;

pub(crate) async fn run(plugin: Option<String>, force: bool, args: &Args, mcp_config: &McpConfig) {
    // Actual plugin update logic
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

    if let Some(plugin_name) = plugin {
        println!("Updating plugin: {}", plugin_name);
        if force {
            println!("Force update enabled");
        }
        if git::update_named(&plugin_name).await {
            return;
        }

        // Find the plugin in loaded plugins
        let mut found = false;
        for loaded_plugin_set in &agent.loaded_plugins {
            // Check if any skill in this loaded plugin set matches the plugin name
            let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                skill.name == plugin_name ||
                skill.dir.file_name().map_or(false, |name| name == plugin_name.as_str()) ||
                skill.dir.display().to_string().contains(&plugin_name)
            });

            if is_match {
                found = true;
                println!("Found plugin '{}' in loaded plugins", plugin_name);
                println!("In a full implementation, this would:");
                println!("  1. Check for updates to the plugin from its source");
                println!("  2. Download the latest version if available");
                println!("  3. Reinstall/upgrade the plugin");
                break;
            }
        }

        if !found {
            println!("Warning: Plugin '{}' not found in loaded plugins", plugin_name);
            println!("Use 'ommd plugin install {}' to install it first", plugin_name);
        }
    } else {
        println!("Updating all plugins");
        if force {
            println!("Force update enabled");
        }
        git::update_all().await;
        println!("In a full implementation, this would:");
        println!("  1. Check all loaded plugins for updates");
        println!("  2. Download latest versions for those with updates available");
        println!("  3. Reinstall/upgrade each plugin");

        if agent.loaded_plugins.is_empty() {
            println!("No plugins loaded to update");
        } else {
            println!("Found {} loaded plugin(s) to check for updates", agent.loaded_plugins.len());
        }
    }
}
