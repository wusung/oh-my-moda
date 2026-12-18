use crate::*;

/// 互動會話的 agent 建立與工具／外掛註冊（從 `interactive_loop` 拆出，控制單一函式長度）。
pub(crate) fn build_interactive_agent(
    args: &Args,
    plugin_zip: &Option<tempfile::NamedTempFile>,
    mcp_config: McpConfig,
    strict_mcp_config: bool,
    active_session: Option<Uuid>,
    is_teleport: bool,
    settings: Arc<Settings>,
    model_name: &str,
    current_dir: &str,
) -> Arc<std::sync::Mutex<Agent>> {
    // BOOT-2: non-slash input goes through the agent tool loop, backed by the
    // Anthropic Messages API model. --model selects the session's initial model.
    let initial_model = std::sync::Arc::new(build_model(&settings, Some(model_name)));
    let mut agent = Agent::new(initial_model, settings.clone()).with_bare(args.bare);
    // REQ-197-01：session 啟動時建立 scratchpad（session-id 與 ~/.moda/sessions/<id> 一致）。
    if let Some(id) = active_session { agent.init_scratchpad(&id); }
    // Register basic tools unless in restricted mode
    if !args.restricted {
        agent.register_tool(ReadTool::new());
        agent.register_tool(WriteTool::new());
        agent.register_tool(EditTool::new());
        agent.register_tool(BashTool::new());
        agent.register_tool(FsTool::new());
        agent.register_tool(GlobTool::new());
        agent.register_tool(GrepTool::new());
        agent.register_tool(WebFetchTool::new());
    }
    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config, strict_mcp_config, args.restricted));
    agent.prompt_suggestions = args.prompt_suggestions;
    display_welcome_screen(current_dir, model_name, agent.generate_suggestions(""));
    // Load custom agent types from --agents/--agents-file (REQ-006 / FR-002)
    // before `set_default_agent_type` validates --agent against registered types.
    if let Some(agents_input) = &args.agents {
        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
            eprintln!("Warning: failed to load agent types: {}", e);
        }
    }
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt.clone();
    // FR-044-02/03/04: load plugins into the session before entering the loop.
    // REQ-051 / FR-051-02: plugins are disabled in safe mode.
    if !args.safe_mode {
        if let Some(plugin_dir) = args.plugin_dir.as_deref() {
            match agent.load_plugin_dir(plugin_dir) {
                Ok(n) => eprintln!("Loaded {n} plugin(s) from {plugin_dir}"),
                Err(e) => {
                    eprintln!("Error: --plugin-dir {plugin_dir}: {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    // Register BashTool for /run command
    agent.register_tool(oh_my_moda_agent::tool::BashTool::new());
    // FR-045-02/03/04: load the plugin archive downloaded from --plugin-url.
    if !args.safe_mode {
        if let Some(zip) = plugin_zip {
            let path = zip.path().to_string_lossy().into_owned();
            let source = args.plugin_url.as_deref().unwrap_or(path.as_str());
            match agent.load_plugin_dir(&path) {
                Ok(n) => eprintln!("Loaded {n} plugin(s) from {source}"),
                Err(e) => {
                    eprintln!("Error: --plugin-url {source}: {e}");
                    std::process::exit(1);
                }
            }
            // Extracted files live in the agent-owned temp dir; drop the
            // downloaded archive now.
        }
    }
    // REQ-200: render tool calls/results and intermediate model text in the
    // interactive session only. --print / --output-format never enable this,
    // keeping their output byte-identical (FR-200-07).
    agent.render_tool_events = true;
    attach_history(&mut agent, active_session, is_teleport);
    Arc::new(std::sync::Mutex::new(agent))
}
