//! D-245（REQ-327 FR-327-09）：代理網址無法解析時，會送出請求的命令在啟動時結束。
//!
//! 這裡只負責及早報錯；真正的把關在 `oh_my_moda_model::tls`，漏掉的命令在請求時仍會失敗，不會繞過代理。

use super::endpoint_trust::is_local_print;
use crate::args::{Args, Commands, PluginCommands};
use crate::commands::auth::AuthCommands;
use crate::commands::auto_mode::AutoModeCommands;
use crate::commands::background::BackgroundCommands;
use crate::commands::mcp::McpCommands;
use crate::commands::usage::plan;
use oh_my_moda_config::settings::proxy_env;
use oh_my_moda_model::tls::{STARTUP_PROXY_VARS, invalid_startup_proxy, is_invalid_proxy_url};

/// 在信任對話框、建立 worktree 與背景化之前呼叫；`--settings` 須已處理。
pub(crate) fn exit_if_invalid(args: &Args) {
    if !sends_requests(args) {
        return;
    }
    if let Some(error) = invalid_startup_proxy().map(|e| e.to_string()).or_else(invalid_in_settings) {
        eprintln!("ommd: {error}");
        std::process::exit(1);
    }
}

/// 訊息不含變數的值，因為可能有帳號密碼。
fn invalid_in_settings() -> Option<String> {
    let (name, _, path) = proxy_env::configured(&STARTUP_PROXY_VARS).into_iter().find(|(_, value, _)| is_invalid_proxy_url(value))?;
    Some(format!(
        "{name} in the env section of {} is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)",
        path.display()
    ))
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
    if args.print && is_local_print(args.prompt.join(" ").trim(), &args.output_format) {
        return plan::configured_endpoint().is_some();
    }
    args.from_pr.is_none() && !args.ide && !args.vscode_insiders
}

/// 沒有 `_` 分支：新增子命令時必須在這裡分類。
fn command_sends_requests(command: &Commands) -> bool {
    match command {
        Commands::AgentPrompt(a) => !a.json,
        Commands::Auth(AuthCommands::Login { method, .. }) => method.as_deref() == Some("device"),
        Commands::Auth(AuthCommands::Logout { .. } | AuthCommands::Status { .. }) => false,
        Commands::AutoMode(c) => matches!(c, AutoModeCommands::Critique(_)),
        Commands::Background(c) => matches!(c, BackgroundCommands::Respawn { .. }),
        Commands::Mcp(c) => mcp_sends_requests(c),
        // 其餘 plugin 子命令只處理本機檔案；`git` 來源的安裝與更新同樣使用代理變數。
        Commands::Plugin(c) => matches!(c, PluginCommands::Install { .. } | PluginCommands::Update { .. }),
        // 只有設定了用量端點才會查詢。
        Commands::Usage(_) => plan::configured_endpoint().is_some(),
        // `doctor` 會連線測試模型端點；`respawn` 會先停止舊的行程，所以在這裡就要結束。
        Commands::Doctor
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
        | Commands::Session(_)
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
