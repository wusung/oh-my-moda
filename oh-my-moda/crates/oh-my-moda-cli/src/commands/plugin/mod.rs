use crate::*;
use oh_my_moda_agent::tool::mcp::McpRefusals;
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
mod marketplace;
mod prune;
pub(crate) mod hook_notice;
pub(crate) mod state;
mod unsupported;

/// 不需要載入設定、外掛或 MCP 伺服器的子命令：處理完回 `None`，其他原樣交回。
fn run_without_loading(plugin_cmd: PluginCommands) -> Option<PluginCommands> {
    const VALIDATE: Option<&str> = Some("要檢查外掛內容，請執行 ommd plugin validate <路徑>");
    match plugin_cmd {
        PluginCommands::Configure { .. } => unsupported::exit("configure", None),
        PluginCommands::Eval { .. } => unsupported::exit("eval", VALIDATE),
        PluginCommands::Prune { .. } => prune::run(),
        PluginCommands::RestoreSetAside { .. } => unsupported::exit("restore-set-aside", None),
        PluginCommands::Tag { .. } => unsupported::exit("tag", None),
        PluginCommands::Test { .. } => unsupported::exit("test", VALIDATE),
        other => return Some(other),
    }
    None
}

/// 建立 plugin 命令的 Agent：設定權限模式、建立模型並註冊工具（含 MCP 個別工具）。
async fn build_plugin_agent(
    mut settings: Settings,
    mcp_config: &McpConfig,
    mcp_refusals: &McpRefusals,
    args: &Args,
) -> Agent {
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let mut settings = crate::tools::with_tool_rules(settings, &args.allowed_tools, &args.disallowed_tools); // REQ-013：--allowed-tools／--disallowed-tools
    crate::tools::apply_tool_selection(&mut settings, args); // SA-017：工具清單只在此決定一次
    let settings = Arc::new(settings);
    let model = model_access::moda_session(&*settings);
    let mut agent = Agent::new(model, settings.clone());
    crate::tools::remove_denied_tools(&mut agent); // REQ-013／REQ-016 FR-016-06：裸名 deny 的內建工具不送往模型
    crate::tools::register_mcp_tools(&mut agent, &*settings, &mcp_config, mcp_refusals, args.strict_mcp_config, args.restricted, oh_my_moda_agent::tool::StartMode::Foreground { permission_tool: None }).await;
    agent
}

/// 會改寫外掛登錄的子命令；受限模式拒絕（REQ-050）。
fn exit_if_write_refused(plugin_cmd: &PluginCommands) {
    let name = match plugin_cmd {
        PluginCommands::Install { .. } => "plugin install",
        PluginCommands::Uninstall { .. } => "plugin uninstall",
        PluginCommands::Enable { .. } => "plugin enable",
        PluginCommands::Disable { .. } => "plugin disable",
        PluginCommands::Update { .. } => "plugin update",
        _ => return,
    };
    crate::setup::restricted_mode::exit_if_write_refused(name);
}

pub(crate) async fn run(plugin_cmd: PluginCommands, mut args: Args, mcp_config: McpConfig, mcp_refusals: McpRefusals) {
    exit_if_write_refused(&plugin_cmd);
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
    let Some(plugin_cmd) = run_without_loading(plugin_cmd) else { return };
    // Extract needed args fields before calling load_settings to avoid moving parts of args
    let permission_prompts = args.permission_prompts;
    let safe_mode = args.safe_mode;
    let fallback_model = args.fallback_model.as_deref();
    let autocompact = args.autocompact.as_deref();
    let mut settings = load_settings(permission_prompts, safe_mode, fallback_model, autocompact, false);
    if let Ok(reg) = load_registry() {
        let (redirected, warnings) =
            apply_plugin_redirects(&reg, &settings.plugin_redirects, &|dir| dir.is_dir());
        for warning in warnings {
            eprintln!("Warning: {warning}");
        }
        if redirected != reg {
            let _ = save_registry(&redirected);
        }
    }
    if let PluginCommands::Update { plugin, force } = plugin_cmd {
        return update::run(plugin, force).await; // 只看安裝紀錄，不需要 Agent（D-263）
    }
    let mut agent = build_plugin_agent(settings, &mcp_config, &mcp_refusals, &args).await;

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
        PluginCommands::Validate { path, strict } => {
            validate::run(path, strict);
        }
        PluginCommands::Details { plugin } => {
            details::run(plugin);
        }
        PluginCommands::Init(init_args) => {
            init::run(init_args);
        }
        PluginCommands::New(init_args) => {
            new::run(init_args);
        }
        PluginCommands::Marketplace { subcommand } => {
            marketplace::run(subcommand);
        }
        PluginCommands::Configure { .. }
        | PluginCommands::Eval { .. }
        | PluginCommands::Prune { .. }
        | PluginCommands::RestoreSetAside { .. }
        | PluginCommands::Tag { .. }
        | PluginCommands::Test { .. }
        | PluginCommands::Update { .. } => unreachable!("已在建立 Agent 之前處理"),
    }
    return;
}
