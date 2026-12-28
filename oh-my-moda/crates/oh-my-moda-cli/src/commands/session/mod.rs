use crate::*;

mod attach;
mod create;
mod kill;
mod list;
mod logs;
mod respawn;
mod respawn_one;
mod rm;
mod stop;

pub(crate) async fn run(session_cmd: SessionCommands, args: Args, _mcp_config: McpConfig) {
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let autocompact = args.autocompact.as_deref();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, autocompact, false);
    // Set permission mode to DontAsk to avoid prompts for session
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let mut settings = crate::tools::with_tool_rules(settings, &args.allowed_tools, &args.disallowed_tools); // REQ-013：--allowed-tools／--disallowed-tools
    crate::tools::apply_tool_selection(&mut settings, &args); // SA-017：工具清單只在此決定一次
    let settings = Arc::new(settings);
    let model = Arc::new(model_access::moda(&settings));
    let mut agent = Agent::new(model, settings.clone());
    crate::tools::remove_denied_tools(&mut agent); // REQ-013／REQ-016 FR-016-06：裸名 deny 的內建工具不送往模型
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt;
    agent.prompt_suggestions = args.prompt_suggestions;

    // Load custom agent types from --agents（REQ-035：safe mode 忽略；無效時 exit 1）。
    if !args.safe_mode {
        if let Some(agents_input) = &args.agents {
            match oh_my_moda_agent::subagent::definitions::load_agents(agents_input, args.agents_file, false) {
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Loaded(defs) => {
                    for def in defs {
                        agent.subagent_manager.register_agent_type(def);
                    }
                }
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Deprecated => {
                    eprintln!("{}", oh_my_moda_agent::subagent::definitions::DEPRECATION_NOTICE);
                }
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Failed(e) => {
                    eprintln!("{}", e.render());
                    std::process::exit(1);
                }
            }
        }
    }

    // Import session management functions
    use oh_my_moda_agent::session::{SessionManager, SessionCommands};
    use std::sync::Arc;

    // Create a session manager that shares the agent's subagent manager
    let session_manager = SessionManager::new(agent.subagent_manager.clone());

    match session_cmd {
        SessionCommands::List => {
            list::run(&session_manager);
        }
        SessionCommands::Attach { id } => {
            attach::run(id, &session_manager);
        }
        SessionCommands::Logs { id } => {
            logs::run(id, &session_manager);
        }
        SessionCommands::Stop { id } => {
            stop::run(id, &session_manager);
        }
        SessionCommands::Kill { id } => {
            kill::run(id, &session_manager);
        }
        SessionCommands::Rm { id } => {
            rm::run(id, &session_manager);
        }
        SessionCommands::Respawn { id } => {
            respawn::run(id, &session_manager);
        }
        SessionCommands::RespawnOne => {
            respawn_one::run(&session_manager);
        }
        SessionCommands::Create { name } => {
            create::run(
                name,
                args.agent.as_deref().unwrap_or("default"),
                &session_manager,
            );
        }
    }
}
