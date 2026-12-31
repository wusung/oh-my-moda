use crate::*;

pub(crate) async fn run(subagent_type: String, prompt: String, task_id: Option<String>, metadata: Option<String>, parent_tool_use_id: Option<String>, args: Args) {
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let autocompact = args.autocompact.as_deref();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, autocompact, args.bare);
    // Set permission mode to DontAsk to avoid prompts for forward-subagent
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let mut settings = crate::tools::with_tool_rules(settings, &args.allowed_tools, &args.disallowed_tools); // REQ-013：--allowed-tools／--disallowed-tools
    crate::tools::apply_tool_selection(&mut settings, &args); // SA-017：工具清單只在此決定一次
    let settings = Arc::new(settings);
    endpoint_trust::exit_if_blocked(&settings);
    // SA-039：與 `-p` 主路徑相同走 build_model（Anthropic Messages，D-037），
    // 原 ModaModel 打 /chat/completions，子代理在 Anthropic 端點上無法執行。
    let model = build_model(&settings, args.model.as_deref());
    let mut agent = Agent::new(model, settings.clone()).with_bare(args.bare);
    crate::tools::remove_denied_tools(&mut agent); // REQ-013／REQ-016 FR-016-06：裸名 deny 的內建工具不送往模型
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
