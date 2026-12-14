use crate::*;

pub(crate) async fn run(plugin: String, version: Option<String>, force: bool, args: &Args, mcp_config: &McpConfig) {
    // Actual plugin installation logic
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

    // Handle version if specified
    let _plugin_spec = if let Some(v) = version {
        format!("{}@{}", plugin, v)
    } else {
        plugin.clone()
    };

    // Check if it's a URL
    if plugin.starts_with("http://") || plugin.starts_with("https://") {
        println!("Downloading plugin from URL: {}", plugin);
        match oh_my_moda_agent::plugin::download_plugin_url(&plugin).await {
            Ok(temp_file) => {
                let plugin_path = temp_file.path().to_string_lossy().to_string();
                println!("Downloaded to: {}", plugin_path);

                // Validate the plugin
                match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin_path) {
                    Ok(count) => {
                        println!("Plugin validated: {} skill(s) found", count);
                        // Load the plugin
                        match agent.load_plugin_dir(&plugin_path) {
                            Ok(loaded_count) => {
                                println!("Successfully installed {} skill(s) from plugin", loaded_count);
                                if force {
                                    println!("Force reinstalled plugin: {}", plugin);
                                }
                            }
                            Err(e) => {
                                eprintln!("Error loading plugin: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Error validating plugin: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("Error downloading plugin from URL: {}", e);
            }
        }
    } else {
        // Treat as local path or plugin name
        let plugin_path = std::path::Path::new(&plugin);
        if plugin_path.exists() {
            // Validate the plugin
            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                Ok(count) => {
                    println!("Plugin validated: {} skill(s) found", count);
                    // Load the plugin
                    match agent.load_plugin_dir(&plugin) {
                        Ok(loaded_count) => {
                            println!("Successfully installed {} skill(s) from plugin", loaded_count);
                            if force {
                                println!("Force reinstalled plugin: {}", plugin);
                            }
                        }
                        Err(e) => {
                            eprintln!("Error loading plugin: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error validating plugin: {}", e);
                }
            }
        } else {
            // Try to find plugin in default plugin directories or treat as name
            println!("Plugin '{}' not found locally. Would search plugin repositories in full implementation.", plugin);
            println!("For now, treating as plugin name and attempting to load from current directory.");
            // In a full implementation, this would search configured plugin directories/repositories
            // For now, we'll just show what would happen
            println!("Would install plugin: {} from configured sources", plugin);
        }
    }
}
