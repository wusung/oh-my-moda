use crate::*;
use oh_my_moda_agent::subagent::files;

mod create;
mod list;
mod status;
mod terminate;
mod send;

pub(crate) async fn run(subagent_cmd: SubagentCommands, args: Args, _mcp_config: McpConfig) {
    let bare = args.bare;
    let safe_mode = args.safe_mode;
    let setting_sources = args.setting_sources.clone();
    let add_dirs = args.add_dir.clone();
    let settings = Arc::new(load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), false));
    let model = Arc::new(model_access::moda(&settings));
    let mut agent = Agent::new(model, settings.clone());
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt;
    agent.prompt_suggestions = args.prompt_suggestions;

    // Load custom agent types from --agents（REQ-035：safe mode 忽略；無效時 exit 1）。
    if !safe_mode {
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
    // REQ-332：代理定義檔（`.claude/agents/*.md`）在 `--agents` 之後登記；--bare、--safe-mode 不載入。
    if !bare && !safe_mode {
        let sources = setting_sources.as_deref().unwrap_or("user,project,local");
        let has = |name: &str| sources.split(',').any(|s| s.trim() == name);
        let dirs = oh_my_moda_agent::subagent::files::AgentDirs {
            managed: Some(std::path::PathBuf::from(oh_my_moda_agent::subagent::files::MANAGED_AGENTS_DIR)),
            home: dirs::home_dir(),
            cwd: std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
            add_dirs: add_dirs,
            include_project: has("project"),
            include_user: has("user"),
        };
        for warning in files::register_into(&agent.subagent_manager, &dirs) {
            eprintln!("{warning}");
        }
    }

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
