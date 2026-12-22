use crate::*;
use self::state::{apply_plugin_redirects, load_registry, save_registry};

mod install;
mod list;
mod enable;
mod disable;
mod uninstall;
mod update;
mod validate;
mod details;
mod init;
mod new;
mod test;
mod eval;
mod marketplace;
mod prune;
mod restore_set_aside;
pub(crate) mod state;
mod tag;
mod configure;

/// 建立 plugin 命令的 Agent：設定權限模式、建立模型並註冊工具（含 MCP 個別工具）。
async fn build_plugin_agent(
    mut settings: Settings,
    mcp_config: &McpConfig,
    tools: Option<&Vec<String>>,
    strict_mcp_config: bool,
    restricted: bool,
) -> Agent {
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
    let api_key = settings.model_api_key();
    let model = Arc::new(ModaModel::new(endpoint, api_key).with_default_model(settings.resolved_model()));
    let mut agent = Agent::new(model, settings.clone());
    let effective_tools = get_effective_tools_tools(tools, &settings);
    let agent_plan_mode = agent.plan_mode.clone();
    register_effective_tools(&mut agent, &effective_tools, &settings, agent_plan_mode, &mcp_config, strict_mcp_config, restricted);
    crate::tools::register_mcp_tools(&mut agent, &*settings, &mcp_config, strict_mcp_config, restricted).await;
    agent
}

pub(crate) async fn run(plugin_cmd: PluginCommands, mut args: Args, mcp_config: McpConfig) {
    // Handle /plugin command
    let _project = match args.project.take() {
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
    let autocompact = args.autocompact.as_deref();
    let tools = args.tools.clone();

    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, autocompact);
    if let Ok(reg) = load_registry() {
        let redirected = apply_plugin_redirects(&reg, &settings.plugin_redirects);
        if redirected != reg {
            let _ = save_registry(&redirected);
        }
    }
    let mut agent = build_plugin_agent(settings, &mcp_config, tools.as_ref(), args.strict_mcp_config, args.restricted).await;

    // Handle plugin subcommands
    match plugin_cmd {
        PluginCommands::Install { plugin, version, force, json } => {
            install::run(plugin, version, force, json, &args, &mcp_config).await;
        }
        PluginCommands::List { verbose } => {
            list::run(verbose, &args, &mcp_config);
        }
        PluginCommands::Enable { plugin } => {
            enable::run(plugin, &args, &mcp_config);
        }
        PluginCommands::Disable { plugin } => {
            disable::run(plugin, &args, &mcp_config);
        }
        PluginCommands::Uninstall { plugin, purge } => {
            uninstall::run(plugin, purge);
        }
        PluginCommands::Update { plugin, force } => {
            update::run(plugin, force, &args, &mcp_config).await;
        }
        PluginCommands::Validate { path, strict } => {
            validate::run(path, strict);
        }
        PluginCommands::Details { plugin } => {
            details::run(plugin);
        }
        PluginCommands::Init { directory, name, description, author } => {
            init::run(name, directory, description, author);
        }
        PluginCommands::New { directory, name, description, author } => {
            new::run(name, directory, description, author);
        }
        PluginCommands::Test { plugin, verbose } => {
            test::run(plugin, verbose);
        }
        PluginCommands::Eval { ref plugin, ref target, ref options } => {
            eval::run(plugin, target, options);
        }
        PluginCommands::Marketplace { subcommand } => {
            marketplace::run(subcommand);
        }
        PluginCommands::Prune { yes } => {
            prune::run(yes, &args, &mcp_config);
        }
        PluginCommands::RestoreSetAside { plugin, options } => {
            restore_set_aside::run(plugin, options, &args, &mcp_config);
        }
        PluginCommands::Tag { plugin, name, options } => {
            tag::run(plugin, name, options, &args, &mcp_config);
        }
        PluginCommands::Configure { plugin, options } => {
            configure::run(plugin, options, &args, &mcp_config);
        }
    }
    return;
}
