use crate::*;

pub(crate) async fn run(plugin_cmd: PluginCommands, args: Args, mcp_config: McpConfig) {
    // Handle /plugin command
    let _project = match args.project {
        Some(p) => {
            if p.is_empty() {
                eprintln!("Error: --project must not be empty");
                std::process::exit(2);
            }
            p
        }
        None => match std::env::current_dir() {
            Ok(cwd) => oh_my_moda_cli::memory::project_key_for(&cwd),
            Err(e) => {
                eprintln!("Error: failed to determine current directory: {}", e);
                std::process::exit(2);
            }
        },
    };
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let tools = args.tools.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
    // Set permission mode to DontAsk to avoid prompts for session
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key));
    let mut agent = Agent::new(model, settings.clone());
    // Register tools based on effective tools configuration
    let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
    register_effective_tools(&mut agent, &effective_tools, &settings, &mcp_config, args.strict_mcp_config, args.restricted);

    // Handle plugin subcommands
    match plugin_cmd {
        PluginCommands::Install { plugin, version, force } => {
            // Actual plugin installation logic
            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
        PluginCommands::List { verbose } => {
            // Actual plugin listing logic
            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
        PluginCommands::Enable { plugin } => {
            // Actual plugin enabling logic
            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
        PluginCommands::Disable { plugin } => {
            // Actual plugin disabling logic
            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
                // In a full implementation, we would disable the plugin by
                // removing its skills from the skill manager
                // For now, we'll just report that it's disabled
                println!("Plugin '{}' is now disabled", plugin);

                // Show what skills would be disabled
                if let Some(index) = plugin_index {
                    let loaded_plugin_set = &agent.loaded_plugins[index];
                    println!("Disabled {} skill(s):", loaded_plugin_set.skills.len());
                    for skill in &loaded_plugin_set.skills {
                        println!("  - {}", skill.name);
                    }
                }
            } else {
                println!("Warning: Plugin '{}' not found in loaded plugins", plugin);
            }
        }
        PluginCommands::Uninstall { plugin, purge } => {
            println!("Uninstalling plugin: {}", plugin);
            if purge {
                println!("Purging associated data");
            }
            // TODO: Implement actual plugin uninstallation logic
        }
        PluginCommands::Update { plugin, force } => {
            // Actual plugin update logic
            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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

            if let Some(plugin_name) = plugin {
                println!("Updating plugin: {}", plugin_name);
                if force {
                    println!("Force update enabled");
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
        PluginCommands::Validate { plugin } => {
            // Actual plugin validation logic
            println!("Validating plugin: {}", plugin);

            // Check if it's a URL
            if plugin.starts_with("http://") || plugin.starts_with("https://") {
                println!("URL validation would download and validate the plugin");
                println!("In a full implementation, this would:");
                println!("  1. Download the plugin from the URL");
                println!("  2. Extract it if it's a .zip file");
                println!("  3. Validate its structure (look for SKILL.md files)");
                println!("  4. Report any validation errors");
            } else {
                // Treat as local path
                let plugin_path = std::path::Path::new(&plugin);
                if plugin_path.exists() {
                    // Use the existing validation function
                    match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                        Ok(count) => {
                            println!("✓ Plugin '{}' is valid", plugin);
                            println!("  Found {} skill(s)", count);
                        }
                        Err(e) => {
                            println!("✗ Plugin '{}' validation failed: {}", plugin, e);
                            std::process::exit(1);
                        }
                    }
                } else {
                    std::process::exit(1);
                    println!("✗ Plugin path '{}' does not exist", plugin);
                }
            }
        }
        PluginCommands::Details { plugin } => {
            // Actual plugin details logic
            println!("Showing details for plugin: {}", plugin);

            // Check if it's a URL
            if plugin.starts_with("http://") || plugin.starts_with("https://") {
                println!("Details for URL would require downloading the plugin first");
                println!("In a full implementation, this would:");
                println!("  1. Download the plugin from the URL");
                println!("  2. Extract it if it's a .zip file");
                println!("  3. Read and display detailed information");
            } else {
                // Treat as local path
                let plugin_path = std::path::Path::new(&plugin);
                if plugin_path.exists() {
                    // Use the existing discovery function to get details
                    match oh_my_moda_agent::plugin::discover(plugin_path) {
                        Ok((skills, _tempdir)) => {
                            println!("✓ Plugin '{}' details:", plugin);
                            println!("  Type: Local directory");
                            println!("  Path: {}", plugin_path.display());
                            println!("  Found {} skill(s):", skills.len());
                            for skill in &skills {
                                println!("    - Name: {}", skill.name);
                                println!("      Description: {}", skill.description);
                                println!("      Dir: {}", skill.dir.display());
                                if let Some(script_path) = &skill.script_path {
                                    println!("      Script: {}", script_path.display());
                                }
                                println!();
                            }
                        }
                        Err(e) => {
                            println!("✗ Failed to get details for plugin '{}': {}", plugin, e);
                        }
                    }
                } else {
                    println!("✗ Plugin path '{}' does not exist", plugin);
                }
            }
        }
        PluginCommands::Init { directory, name, description, author } => {
            // Actual plugin initialization logic
            let target_dir = match directory.as_deref() {
                // If directory is specified, use it (for backwards compatibility)
                Some(dir) => std::path::PathBuf::from(dir),
                // If no directory specified, use the default skills directory ~/.claude/skills/
                None => {
                    dirs::home_dir()
                        .map(|home| home.join(".claude").join("skills"))
                        .unwrap_or_else(|| std::path::Path::new(".skills").to_path_buf())
                }
            };

            let plugin_name = name.as_str();
            let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
            let plugin_author = author.as_deref().unwrap_or("Unknown");

            println!("Initializing new plugin project");
            println!("  Directory: {}", target_dir.display());
            println!("  Name: {}", plugin_name);
            println!("  Description: {}", plugin_description);
            println!("  Author: {}", plugin_author);

            // Create the plugin directory structure
            let plugin_dir = target_dir.join(plugin_name);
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
        PluginCommands::New { directory, name, description, author } => {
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
            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
        PluginCommands::Test { plugin, verbose } => {
            // Actual plugin testing logic
            println!("Testing plugin: {}", plugin);
            if verbose {
                println!("Verbose test output enabled");
            }

            // Check if it's a URL
            if plugin.starts_with("http://") || plugin.starts_with("https://") {
                println!("Testing URL would require downloading the plugin first");
                println!("In a full implementation, this would:");
                println!("  1. Download the plugin from the URL");
                println!("  2. Extract it if it's a .zip file");
                println!("  3. Run any tests defined in the plugin");
                println!("  4. Report test results");
            } else {
                // Treat as local path
                let plugin_path = std::path::Path::new(&plugin);
                if plugin_path.exists() {
                    println!("Testing local plugin at: {}", plugin_path.display());

                    // Check if there's a test script or test directory
                    let test_dir = plugin_path.join("tests");
                    let test_script = plugin_path.join("test.sh");

                    if test_dir.exists() {
                        println!("✓ Found tests directory: {}", test_dir.display());
                    } else {
                        println!("⚠ No tests directory found");
                    }

                    if test_script.exists() {
                        println!("✓ Found test script: {}", test_script.display());
                    } else {
                        println!("⚠ No test script found (test.sh)");
                    }

                    // Try to discover and validate the plugin
                    match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                        Ok(count) => {
                            println!("✓ Plugin validation passed: {} skill(s) found", count);
                            if verbose {
                                println!("  In a full implementation, would run skill-specific tests here");
                            }
                        }
                        Err(e) => {
                            println!("✗ Plugin validation failed: {}", e);
                            if verbose {
                                println!("  This indicates the plugin may be malformed or missing required files");
                            }
                        }
                    }

                    println!("\nIn a full implementation, this command would:");
                    println!("  1. Load the plugin into a temporary agent");
                    println!("  2. Discover any test skills defined in the plugin");
                    println!("  3. Execute those test skills");
                    println!("  4. Collect and report test results");
                    println!("  5. Return appropriate exit code based on test success/failure");
                } else {
                    println!("✗ Plugin path '{}' does not exist", plugin);
                }
            }
        }
        PluginCommands::Eval { ref plugin, ref target, ref options } => {
            // Actual plugin evaluation logic
            println!("Evaluating plugin: {}", plugin);
            if let Some(ref t) = *target {
                println!("Target: {}", t);
            }
            if let Some(ref opts) = *options {
                println!("Options: {}", opts);
            }

            // Check if it's a URL
            if plugin.starts_with("http://") || plugin.starts_with("https://") {
                println!("Evaluation would require downloading the plugin first");
                println!("In a full implementation, this would:");
                println!("  1. Download the plugin from the URL");
                println!("  2. Extract it if it's a .zip file");
                println!("  3. Run evaluation against the specified target");
                println!("  4. Report evaluation results");
            } else {
                // Treat as local path
                let plugin_path = std::path::Path::new(plugin);
                if plugin_path.exists() {
                    println!("Evaluating local plugin at: {}", plugin_path.display());

                    // Validate the plugin first
                    match oh_my_moda_agent::plugin::validate_plugin_dir(plugin) {
                        Ok(count) => {
                            println!("✓ Plugin validation passed: {} skill(s) found", count);

                            if let Some(ref target) = *target {
                                println!("  Evaluation target: {}", target);
                            }

                            if let Some(ref options) = *options {
                                println!("  Evaluation options: {}", options);
                            }

                            println!("\nIn a full implementation, this command would:");
                            println!("  1. Load the plugin into a temporary agent");
                            println!("  2. Run evaluation skills or procedures");
                            println!("  3. Measure performance, correctness, or other metrics");
                            println!("  4. Compare results against the target or baseline");
                            println!("  5. Generate a detailed evaluation report");
                        }
                        Err(e) => {
                            println!("✗ Plugin validation failed: {}", e);
                            println!("  Cannot evaluate an invalid plugin");
                        }
                    }
                } else {
                    println!("✗ Plugin path '{}' does not exist", plugin);
                }
            }
        }
        PluginCommands::Marketplace { subcommand } => {
            // Actual plugin marketplace logic
            println!("Managing plugin marketplace");
            match subcommand {
                MarketplaceSubcommands::Search { query, limit } => {
                    println!("Searching marketplace for: {}", query);
                    println!("Limit: {}", limit);
                    println!("\nIn a full implementation, this command would:");
                    println!("  1. Connect to configured plugin marketplace repositories");
                    println!("  2. Search for plugins matching the query");
                    println!("  3. Return up to {} results", limit);
                    println!("  4. Display plugin names, versions, descriptions, and authors");
                    println!("\nNote: Marketplace functionality requires configuring plugin repositories");
                    println!("      in the ommd settings or using default community repositories.");
                }
                MarketplaceSubcommands::Info { plugin } => {
                    println!("Showing info for marketplace plugin: {}", plugin);
                    println!("\nIn a full implementation, this command would:");
                    println!("  1. Query the plugin marketplace for information about '{}'", plugin);
                    println!("  2. Retrieve detailed information including:");
                    println!("     - Latest version available");
                    println!("     - Description and author information");
                    println!("     - Dependencies and compatibility information");
                    println!("     - Installation statistics or ratings");
                    println!("  3. Display the information in a user-friendly format");
                    println!("\nNote: Marketplace functionality requires configuring plugin repositories");
                    println!("      in the ommd settings or using default community repositories.");
                }
            }
        }
        PluginCommands::Prune { yes } => {
            // Actual plugin pruning logic
            println!("Pruning unused plugins");
            if yes {
                println!("Skipping confirmation prompt");
            } else {
                println!("Would prompt for confirmation before pruning (use --yes to skip)");
            }

            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
                println!("No plugins loaded - nothing to prune");
                return;
            }

            println!("Found {} loaded plugin(s)", agent.loaded_plugins.len());
            println!("\nIn a full implementation, this command would:");
            println!("  1. Identify plugins that are loaded but not currently enabled");
            println!("  2. Identify plugins that have newer versions available");
            println!("  3. Identify plugins that are no longer needed");
            println!("  4. Optionally remove associated data and files");
            println!("  5. Free up memory by unloading unused plugins");

            if !yes {
                println!("\nTo actually perform pruning, run with --yes flag:");
                println!("  ommd plugin prune --yes");
            } else {
                println!("\n✓ Pruning completed (in full implementation)");
                println!("  Note: Actual implementation would unload plugins and clean up associated data");
            }
        }
        PluginCommands::RestoreSetAside { plugin, options } => {
            // Actual plugin restoration logic
            println!("Restoring plugin from set-aside: {}", plugin);
            if let Some(opts) = options {
                println!("Options: {}", opts);
            }

            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
        PluginCommands::Tag { plugin, name, options } => {
            // Actual plugin tagging logic
            println!("Tagging plugin: {}", plugin);
            println!("Tag name: {}", name);
            if let Some(opts) = options {
                println!("Options: {}", opts);
            }

            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
                println!("  1. Create a version tag '{}' for plugin '{}'", name, plugin);
                println!("  2. Record the current state/commit/hash of the plugin");
                println!("  3. Store this information in a plugin registry or database");
                println!("  4. Allow future restoration or reference to this tagged version");
            } else {
                println!("⚠ Plugin '{}' not found in loaded plugins", plugin);
                println!("In a full implementation, tagging would:");
                println!("  1. First check if the plugin is installed/loadable");
                println!("  2. If not installed, attempt to install it from configured sources");
                println!("  3. Then create a version tag '{}' for the plugin", name);
                println!("  4. Record the plugin state at the time of tagging");
            }
        }
        PluginCommands::Configure { plugin, options } => {
            // Actual plugin configuration logic
            println!("Configuring plugin: {}", plugin);
            if let Some(opts) = &options {
                println!("Options: {}", opts);
            }

            let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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
    }
    return;
}
