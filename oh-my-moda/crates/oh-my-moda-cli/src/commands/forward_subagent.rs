use crate::*;

pub(crate) async fn run(subagent_type: String, prompt: String, task_id: Option<String>, metadata: Option<String>, parent_tool_use_id: Option<String>, args: Args) {
    eprintln!("CLI: calling forward_subagent with subagent_type: {}, prompt: {}", subagent_type, prompt);
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let autocompact = args.autocompact.as_deref();
    let tools = args.tools.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, autocompact);
    // Set permission mode to DontAsk to avoid prompts for forward-subagent
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key).with_default_model(settings.resolved_model()));
    let mut agent = Agent::new(model, settings.clone());
    // Register tools based on effective tools configuration
    let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
    for tool_name in effective_tools {
        let tool_name = tool_name.to_lowercase();
        if tool_name == "bash" {
            agent.register_tool(BashTool::new());
        } else if tool_name == "read" {
            agent.register_tool(ReadTool::new());
        } else if tool_name == "write" {
            agent.register_tool(WriteTool::new());
        } else if tool_name == "edit" {
            agent.register_tool(EditTool::new());
        } else if tool_name == "fs" {
            agent.register_tool(FsTool::new());
        } else if tool_name == "glob" {
            agent.register_tool(GlobTool::new());
        } else if tool_name == "grep" {
            agent.register_tool(GrepTool::new());
        } else if tool_name == "webfetch" {
            agent.register_tool(WebFetchTool::new());
        } else {
            // Unknown tool - ignore (validation happened earlier)
        }
    }
    agent.set_default_agent_type(args.agent.clone());
    agent.set_forward_subagent_text(args.forward_subagent_text);
    agent.system_prompt_append = args.append_system_prompt;
    agent.prompt_suggestions = args.prompt_suggestions;

    let metadata = metadata.map(|s| serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({})));
    let result = agent.forward_subagent(&subagent_type, &prompt, task_id, metadata, parent_tool_use_id).await;
    match result {
        Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
        Err(e) => eprintln!("Error: {}", e),
    }
}
