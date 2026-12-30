use crate::*;

mod create;
mod list;
mod status;
mod terminate;
mod send;

pub(crate) async fn run(subagent_cmd: SubagentCommands, args: Args, _mcp_config: McpConfig) {
    let agent_dirs = crate::session_agent::agent_file_dirs(&args); // 在 args 的欄位被移走之前取得
    let settings = Arc::new(load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), false));
    let model = model_access::model_for(
        &*settings,
        &settings.resolved_model().unwrap_or_default(),
        |name| Arc::new(model_access::moda_with_model(&*settings, name)),
    );
    let mut agent = Agent::new(model, settings.clone());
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
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Deprecated(defs) => {
                    for def in defs {
                        agent.subagent_manager.register_agent_type(def);
                    }
                    eprintln!("{}", oh_my_moda_agent::subagent::definitions::DEPRECATION_NOTICE);
                }
                oh_my_moda_agent::subagent::definitions::AgentsLoad::Failed(e) => {
                    eprintln!("{}", e.render());
                    std::process::exit(1);
                }
            }
        }
    }
    crate::session_agent::register_agent_files(&agent, agent_dirs);

    match subagent_cmd {
        SubagentCommands::Create { agent: agent_type, isolation, agents, agents_file } => {
            create::run(agent_type, isolation, agents, agents_file, args.safe_mode, &agent);
        }
        SubagentCommands::List => {
            list::run(&agent);
        }
        SubagentCommands::Status { uuid } => {
            status::run(uuid, &agent);
        }
        SubagentCommands::Terminate { uuid } => {
            terminate::run(uuid, &agent);
        }
        SubagentCommands::Send { uuid, message } => {
            send::run(uuid, message, &agent);
        }
    }
}
