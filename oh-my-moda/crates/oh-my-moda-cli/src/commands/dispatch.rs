use crate::*;
use oh_my_moda_config::mcp::McpConfig;
use uuid::Uuid;

pub(crate) async fn run_command(args: Args, mcp_config: McpConfig, resolved_session: Option<Uuid>) {
    dispatch(args, mcp_config, resolved_session).await;
    // REQ-176：短命子命令（如 `session list`）結束前限時等待背景保留期 sweep 完成。
    oh_my_moda_cli::session::retention::finish_startup_sweep(std::time::Duration::from_secs(2));
}

async fn dispatch(mut args: Args, mcp_config: McpConfig, resolved_session: Option<Uuid>) {
    match args.command.take() {
        Some(Commands::Memory(memory_cmd)) => commands::memory::run(memory_cmd, args).await,
        Some(Commands::Plugin(plugin_cmd)) => commands::plugin::run(plugin_cmd, args, mcp_config).await,
        Some(Commands::AgentPrompt(agent_prompt_args)) => {
            commands::agent_prompt::run(agent_prompt_args, args, mcp_config).await;
        }
        Some(Commands::AutoMode(auto_mode_cmd)) => {
            commands::auto_mode::run(auto_mode_cmd, args).await;
        }
        Some(Commands::ForwardSubagent { subagent_type, prompt, task_id, metadata, parent_tool_use_id }) => {
            commands::forward_subagent::run(subagent_type, prompt, task_id, metadata, parent_tool_use_id, args).await;
        }
        Some(Commands::AcceptProgram { path }) => {
            commands::accept_program::run(path);
        }
        Some(Commands::Autocompact { value }) => commands::autocompact::run(value),
        Some(Commands::Subagent(subagent_cmd)) => {
            commands::subagent::run(subagent_cmd, args, mcp_config).await;
        }
        Some(Commands::Session(session_cmd)) => {
            commands::session::run(session_cmd, args, mcp_config).await;
        },
        Some(Commands::Background(bg_cmd)) => {
            commands::background::run(bg_cmd);
        },
        Some(Commands::Agents) => {
            commands::agents::run();
        },
        Some(Commands::Attach { id }) => {
            commands::attach::run(id);
        },
        Some(Commands::Logs { id }) => {
            commands::logs::run(id);
        },
        Some(Commands::Stop { id }) => {
            commands::stop::run(id);
        },
        Some(Commands::Todo(todo_cmd)) => commands::todo::run(todo_cmd),
        Some(Commands::Ultrareview(ua)) => commands::ultrareview::run(ua, args).await,
        Some(Commands::Kill { id }) => {
            commands::kill::run(id);
        },
        Some(Commands::Rm { id }) => {
            commands::rm::run(id);
        },
        Some(Commands::Respawn { all, id }) => {
            commands::respawn::run(id, all);
        },
        Some(Commands::Checkpoint(checkpoint_args)) => {
            commands::checkpoint::run(checkpoint_args);
        },
        Some(Commands::Context { mode }) => commands::context::run(mode).await,
        Some(Commands::Auth(auth_cmd)) => commands::auth::run(auth_cmd).await,
        Some(Commands::SetupToken) => commands::setup_token::run().await,
        Some(Commands::Mcp(mcp_cmd)) => {
            commands::mcp::run(mcp_cmd, args, mcp_config).await
        }
        None => {
            // D-187：預設會話開始才登記（子命令與前置驗證失敗都不寫檔）；失敗只警告。
            if let Err(e) = oh_my_moda_agent::active_registry::register_startup() {
                eprintln!("warning: ommd 登記失敗（清理腳本無法看到此行程的工作目錄）：{e}");
            }
            commands::default::run(args, mcp_config, resolved_session).await;
        }
        Some(Commands::Instance(instance_cmd)) => {
            commands::instance::run(instance_cmd);
        }
        Some(Commands::Import { source, dry_run, yes }) => {
            commands::import::run(source, dry_run, yes);
        }
        Some(Commands::Insights(args)) => commands::insights::run(args),
        Some(Commands::Install(install_args)) => {
            commands::install::run(install_args).await;
        }
        Some(Commands::Keybindings) => commands::keybindings::run(),
        Some(Commands::Doctor) => commands::doctor::run().await,
        Some(Commands::Hooks) => commands::hooks::run(),
        Some(Commands::Purge(purge_args)) => {
            commands::purge::run(purge_args);
        }
        Some(Commands::Recap) => commands::recap::run(args.session_id),
        Some(Commands::Sandbox(sandbox_args)) => {
            commands::sandbox::run(sandbox_args);
        }
        Some(Commands::StatusLine(statusline_args)) => commands::statusline::run(statusline_args),
        Some(Commands::Vim(vim_args)) => {
            commands::vim::run(vim_args);
        }
        Some(Commands::Usage(usage_args)) => {
            commands::usage::run(usage_args, args.session_id.clone()).await;
        }
        Some(Commands::UsageCredits) => {
            commands::usage::run_usage_credits(args.print);
        }
        Some(Commands::Update) => commands::update::run().await,
    }
}
