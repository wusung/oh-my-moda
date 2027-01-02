//! D-245（REQ-327 FR-327-09）：代理網址無法解析時，會送出請求的命令在啟動時結束。
//!
//! 這裡只負責及早報錯；真正的把關在 `oh_my_moda_model::tls`，漏掉的命令在請求時仍會失敗，不會繞過代理。

use crate::args::launch_paths::inline;
use crate::args::{Args, Commands, PluginCommands};
use crate::commands::auth::AuthCommands;
use crate::commands::auto_mode::AutoModeCommands;
use crate::commands::background::BackgroundCommands;
use crate::commands::mcp::McpCommands;
use crate::commands::session::SessionCommands;
use crate::commands::usage::plan;
use oh_my_moda_config::settings_env::{self, Custom, Preview};
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use oh_my_moda_model::tls::invalid_startup_proxy;
use std::ffi::OsString;
use std::path::Path;

/// 在信任對話框、建立 worktree 與背景化之前呼叫；`--settings` 須已處理。
pub(crate) fn exit_if_invalid(args: &Args) {
    if !sends_requests(args) {
        return;
    }
    if let Some(error) = problem(|name| std::env::var_os(name), settings_env::source) {
        eprintln!("ommd: {error}");
        std::process::exit(1);
    }
    // 代理選擇通過後，印出啟動提示（只有會送請求的命令才提示）。
    for notice in super::network_notice::notices(|name| std::env::var_os(name)) {
        eprintln!("{notice}");
    }
}

/// `respawn` 在終止舊行程之前呼叫：以工作階段自己的 `--settings`、`--setting-sources` 檢查。
/// `base` 是紀錄的啟動目錄。
pub(crate) fn check_recorded(args: &Args, base: &Path) -> Result<(), String> {
    if !sends_requests(args) {
        return Ok(());
    }
    let custom = args.settings.as_deref().map(|value| match inline(value) {
        Some(json) => Custom::Json(json),
        None => Custom::File(base.join(value)),
    });
    let env = Preview::new(custom, args.setting_sources.as_deref(), args.restricted);
    problem(|name| env.var(name), |name| env.source(name)).map_or(Ok(()), Err)
}

/// 值來自設定檔時寫出檔案。訊息不含變數的值，因為可能有帳號密碼。
fn problem<'a>(env: impl Fn(&str) -> Option<OsString>, source: impl Fn(&str) -> Option<&'a Path>) -> Option<String> {
    let name = invalid_startup_proxy(env)?;
    let place = source(name).map(|file| format!(" in the env section of {}", file.display())).unwrap_or_default();
    Some(format!("{name}{place} is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)"))
}

fn sends_requests(args: &Args) -> bool {
    // 這些旗標在分派子命令之前就會送出請求。
    if args.list_models || args.model.is_some() || args.device_code_flow || args.remote_control.is_some() {
        return true;
    }
    if let Some(command) = &args.command {
        return command_sends_requests(command);
    }
    // 連到另一台 ommd 的自有協定，不使用代理變數。
    if args.remote_control_client.is_some() {
        return false;
    }
    if args.startup_download || args.plugin_url.is_some() || !args.file.is_empty() {
        return true;
    }
    if args.print && !args.disable_slash_commands && args.output_format != "stream-json" {
        let prompt = args.prompt.join(" ");
        if registry::answers_locally(&prompt) {
            return plan::configured_endpoint().is_some(); // 用量指令可能查詢方案端點
        }
        if registry::from_prompt(&prompt).is_some_and(|c| c.print == PrintKind::Unavailable) {
            return false;
        }
    }
    !args.ide && !args.vscode_insiders
}

/// 沒有 `_` 分支：新增子命令時必須在這裡分類。
fn command_sends_requests(command: &Commands) -> bool {
    match command {
        Commands::AgentPrompt(a) => !a.json,
        Commands::Auth(AuthCommands::Login { method, .. }) => method.as_deref() == Some("device"),
        Commands::Auth(AuthCommands::Logout { .. } | AuthCommands::Status { .. }) => false,
        Commands::AutoMode(c) => matches!(c, AutoModeCommands::Critique(_)),
        Commands::Background(c) => matches!(c, BackgroundCommands::Respawn { .. }),
        Commands::Session(c) => matches!(c, SessionCommands::Respawn { .. }),
        Commands::Mcp(c) => mcp_sends_requests(c),
        // 其餘 plugin 子命令只處理本機檔案；`git` 來源的安裝與更新同樣使用代理變數。
        Commands::Plugin(c) => matches!(c, PluginCommands::Install { .. } | PluginCommands::Update { .. }),
        // 只有設定了用量端點才會查詢。
        Commands::Usage(_) => plan::configured_endpoint().is_some(),
        // `doctor` 會連線測試模型端點；`respawn` 會先停止舊的行程，所以在這裡就要結束。
        Commands::Doctor { .. }
        | Commands::ForwardSubagent { .. }
        | Commands::Install(_)
        | Commands::Respawn { .. }
        | Commands::SetupToken
        | Commands::Ultrareview(_)
        | Commands::Update => true,
        // `attach` 先顯示本機記錄，再啟動另一個 ommd，由它自己檢查。
        Commands::Attach { .. }
        | Commands::AcceptProgram { .. }
        | Commands::Agents
        | Commands::Autocompact { .. }
        | Commands::Checkpoint(_)
        | Commands::Context { .. }
        | Commands::Hooks
        | Commands::Import { .. }
        | Commands::Insights(_)
        | Commands::Instance(_)
        | Commands::Keybindings
        | Commands::Kill { .. }
        | Commands::Logs { .. }
        | Commands::Memory(_)
        | Commands::Purge(_)
        | Commands::Recap
        | Commands::Rm { .. }
        | Commands::Sandbox(_)
        | Commands::StatusLine(_)
        | Commands::Stop { .. }
        | Commands::Subagent(_)
        | Commands::Todo(_)
        | Commands::UsageCredits
        | Commands::Vim(_) => false,
    }
}

fn mcp_sends_requests(command: &McpCommands) -> bool {
    match command {
        McpCommands::Add { web, .. } => *web,
        McpCommands::Get { .. } | McpCommands::List | McpCommands::Login { .. } => true,
        McpCommands::AddFromClaudeDesktop { .. }
        | McpCommands::AddJson { .. }
        | McpCommands::Logout { .. }
        | McpCommands::Remove { .. }
        | McpCommands::ResetProjectChoices
        | McpCommands::Serve { .. } => false,
    }
}
