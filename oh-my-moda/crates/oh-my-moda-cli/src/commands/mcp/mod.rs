use crate::*;
use oh_my_moda_config::mcp::McpConfig;
use std::sync::Mutex;

/// `env::current_dir()` 是行程全域，而 `ommd mcp` 子命令與 `add_json` 測試皆依賴它；
/// 兩個測試模組同處 bin 目標並行執行時會互相賽跑，以此靜態 Mutex 序列化。
pub(crate) static TEST_CWD_MUTEX: Mutex<()> = Mutex::new(());

mod add;
mod add_from_claude_desktop;
mod add_json;
pub(crate) mod broken_settings;
mod browser;
mod config;
mod get;
mod health;
mod list;
mod login;
mod logout;
mod oauth_discovery;
mod remove;
mod reset_project_choices;
mod server_message;
mod serve;
pub(crate) mod session_load;

pub(crate) use config::local_store::disabled_servers;
pub(crate) use config::local_store::state_path as ommd_state_path;

#[cfg(test)]
mod tests;

/// `ommd mcp` 子命令群組：MCP 伺服器的生命週期管理。
#[derive(Debug, clap::Subcommand)]
pub(crate) enum McpCommands {
    /// 新增 MCP 伺服器（stdio/sse/http transport）
    Add {
        /// 伺服器名稱
        #[arg(value_name = "NAME")]
        name: String,
        /// 命令或 URL（stdio 為命令，http/sse 為 URL）
        #[arg(value_name = "COMMAND_OR_URL")]
        command_or_url: String,
        /// 額外傳遞給 stdio 命令的參數
        #[arg(num_args = 0.., value_name = "ARGS")]
        args: Vec<String>,
        /// 傳輸方式：stdio|sse|http（預設 stdio）
        #[arg(long, value_name = "TRANSPORT", default_value = "stdio")]
        transport: String,
        /// 範圍：local|user|project（預設 local）
        #[arg(short = 's', long, value_name = "SCOPE", default_value = "local")]
        scope: String,
        /// 環境變數 KEY=value（可重複）
        #[arg(long, value_name = "KEY=VALUE", action = clap::ArgAction::Append)]
        env: Vec<String>,
        /// HTTP/SSE 標頭 "K: V"（可重複）
        #[arg(long, value_name = "HEADER", action = clap::ArgAction::Append)]
        header: Vec<String>,
        /// OAuth client id
        #[arg(long)]
        client_id: Option<String>,
        /// OAuth client secret（僅透過互動提示或 MCP_CLIENT_SECRET 取得，不寫入設定檔）
        #[arg(long)]
        client_secret: Option<String>,
        /// OAuth 回調連接埠
        #[arg(long, value_name = "PORT")]
        callback_port: Option<u16>,
        /// 註冊為 claude.ai connector（非本地設定）
        #[arg(long, action = clap::ArgAction::SetTrue)]
        web: bool,
    },
    /// 以 JSON 字串新增 MCP 伺服器（"-" 表示從 stdin 讀取）
    AddJson {
        /// 伺服器名稱
        #[arg(value_name = "NAME")]
        name: String,
        /// JSON 伺服器定義，或 "-" 從 stdin 讀取
        #[arg(value_name = "JSON")]
        json: String,
        /// 範圍：local|user|project（預設 local）
        #[arg(short = 's', long, value_name = "SCOPE", default_value = "local")]
        scope: String,
        /// OAuth client secret（僅透過互動提示或 MCP_CLIENT_SECRET 取得）
        #[arg(long)]
        client_secret: Option<String>,
    },
    /// 從 Claude Desktop 匯入 MCP 伺服器（僅 Mac 與 WSL）
    AddFromClaudeDesktop {
        /// 範圍：local|user|project（預設 local）
        #[arg(short = 's', long, value_name = "SCOPE", default_value = "local")]
        scope: String,
    },
    /// 列出所有 scope 的已配置 MCP 伺服器
    List,
    /// 顯示單一 MCP 伺服器詳情
    Get {
        /// 伺服器名稱
        #[arg(value_name = "NAME")]
        name: String,
    },
    /// 移除 MCP 伺服器（未指定 --scope 時從實際擁有 scope 移除）
    Remove {
        /// 伺服器名稱
        #[arg(value_name = "NAME")]
        name: String,
        /// 移除所在的範圍（local|user|project）
        #[arg(short = 's', long, value_name = "SCOPE")]
        scope: Option<String>,
    },
    /// 對 MCP 伺服器進行 OAuth 登入（HTTP/SSE/claude.ai connector）
    Login {
        /// 伺服器名稱
        #[arg(value_name = "NAME")]
        name: String,
        /// 不開啟瀏覽器，僅印出授權 URL
        #[arg(long, action = clap::ArgAction::SetTrue)]
        no_browser: bool,
    },
    /// 清除 MCP 伺服器儲存的 OAuth 憑證
    Logout {
        /// 伺服器名稱
        #[arg(value_name = "NAME")]
        name: String,
    },
    /// 清除此專案內所有 .mcp.json 伺服器的核准/拒絕狀態
    ResetProjectChoices,
    /// 將 ommd 以 MCP server 模式暴露
    Serve {
        /// 啟用偵錯模式
        #[arg(long, action = clap::ArgAction::SetTrue)]
        debug: bool,
        /// 覆寫 verbose 設定
        #[arg(long, action = clap::ArgAction::SetTrue)]
        verbose: bool,
    },
}

/// 會改寫 MCP 設定的子命令；受限模式拒絕（REQ-050）。
fn exit_if_write_refused(mcp_cmd: &McpCommands) {
    let name = match mcp_cmd {
        McpCommands::Add { .. } => "mcp add",
        McpCommands::AddJson { .. } => "mcp add-json",
        McpCommands::AddFromClaudeDesktop { .. } => "mcp add-from-claude-desktop",
        McpCommands::Remove { .. } => "mcp remove",
        McpCommands::ResetProjectChoices => "mcp reset-project-choices",
        _ => return,
    };
    crate::setup::restricted_mode::exit_if_write_refused(name);
}

/// `ommd mcp` 子命令群組的分發入口。
pub(crate) async fn run(mcp_cmd: McpCommands, _args: Args, _mcp_config: McpConfig) {
    exit_if_write_refused(&mcp_cmd);
    let connects = matches!(mcp_cmd, McpCommands::List { .. } | McpCommands::Get { .. } | McpCommands::Login { .. });
    if connects && oh_my_moda_config::restricted::active() {
        println!("受限模式（--restricted）不讀 MCP 設定，也不啟動 --mcp-config 以外的伺服器。");
        return;
    }
    let result = match mcp_cmd {
        McpCommands::Add {
            name,
            command_or_url,
            args,
            transport,
            scope,
            env,
            header,
            client_id,
            client_secret,
            callback_port,
            web,
        } => add::run(
            name,
            command_or_url,
            args,
            transport,
            scope,
            env,
            header,
            client_id,
            client_secret,
            callback_port,
            web,
        )
        .await,
        McpCommands::AddJson {
            name,
            json,
            scope,
            client_secret,
        } => add_json::run(name, json, scope, client_secret),
        McpCommands::AddFromClaudeDesktop { scope } => {
            add_from_claude_desktop::run(scope)
        }
        McpCommands::List => list::run().await,
        McpCommands::Get { name } => get::run(name).await,
        McpCommands::Remove { name, scope } => remove::run(name, scope),
        McpCommands::Login { name, no_browser } => login::run(name, no_browser).await,
        McpCommands::Logout { name } => logout::run(name),
        McpCommands::ResetProjectChoices => reset_project_choices::run(),
        McpCommands::Serve { debug, verbose } => serve::run(debug, verbose).await,
    };
    if let Err(e) = result {
        eprintln!("ommd mcp: {e}");
        std::process::exit(1);
    }
}
