use std::path::Path;

use crate::plugin_mcp::{installed, notify, Row, Status};
use super::broken_settings::{print_not_checked, NOT_CHECKED};
use super::config::{Listing, ListedServer, McpServerConfig, Scope};
use super::health::{check, check_server};
use super::server_message::render_health;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_config::mcp_source::McpSource;
use oh_my_moda_config::mcp_transport::McpTransport;
use oh_my_moda_config::printable::printable;

/// 已安裝外掛附的 MCP 伺服器輸出格式（`mcp get` 對外掛伺服器）。
async fn print_plugin_server(name: &str, row: &Row) {
    println!("MCP 伺服器：{}", name);
    println!("  檔案：外掛 '{}'", printable(&row.plugin));
    println!("  範圍：plugin");
    let transport = row.server.expanded().transport();
    println!("  傳輸：{transport}");
    match transport {
        McpTransport::Stdio => {
            if let Some(cmd) = &row.server.entry().command {
                println!("  命令：{}", without_defaults(cmd));
            }
            if !row.server.entry().args.is_empty() {
                let args: Vec<String> = row.server.entry().args.iter().map(|arg| without_defaults(arg)).collect();
                println!("  參數：{}", args.join(" "));
            }
        }
        _ => {
            if let Some(url) = &row.server.entry().url {
                println!("  URL：{}", without_defaults(url));
            }
        }
    }
    if row.status == Status::Start {
        let health = check_server(&name, &row.server).await;
        let (mark, _server_message) = render_health(&health);
        println!("  健康檢查：{mark}");
    } else {
        let reason = match &row.status {
            Status::Denied => "被政策拒絕".to_string(),
            Status::Disabled => "已停用".to_string(),
            Status::Duplicate(of) => format!("與 {of} 重複"),
            Status::Unavailable(reason) => reason.clone(),
            Status::Start => unreachable!(),
        };
        println!("  狀態：未啟動（{reason}）");
    }
}

/// 設定檔（.mcp.json / 專案設定）MCP 伺服器輸出格式（`mcp get` 對設定伺服器）。
async fn print_config_server(
    name: &str,
    scope: &Scope,
    server: &ListedServer,
    cwd: &Path,
    listing: &Listing,
) -> Result<()> {
    let cfg = &server.cfg;
    println!("MCP 伺服器：{}", name);
    println!("  檔案：{}", server.origin(*scope, cwd));
    println!("  範圍：{}", scope.as_str());
    let transport = server.expanded.transport();
    println!("  傳輸：{transport}");
    if *transport == McpTransport::Stdio {
        if let Some(cmd) = &cfg.command {
            println!("  命令：{}", without_defaults(cmd));
        }
        if !cfg.args.is_empty() {
            let args: Vec<String> = cfg.args.iter().map(|arg| without_defaults(arg)).collect();
            println!("  參數：{}", args.join(" "));
        }
    } else if let Some(url) = &cfg.url {
        println!("  URL：{}", without_defaults(url));
    }
    print_oauth_cfg(cfg);
    // FR-066-06：已核准伺服器執行健康檢查；NFR-066-03：逾時上限 5 秒，逾時顯示不可達而不阻塞命令。
    // REQ-122：JSON-RPC 錯誤時顯示「Server message」列，內容僅展示且不改變連線/核准狀態。
    if !listing.broken_files.is_empty() {
        println!("  健康檢查：{NOT_CHECKED}");
    } else if cfg.approved {
        let source = match scope {
            Scope::User => McpSource::User,
            Scope::Project => McpSource::Project,
            Scope::Local => McpSource::Local,
        };
        let health = check(&name, cfg, &server.origin(*scope, cwd), source).await;
        let (mark, server_message) = render_health(&health);
        println!("  健康檢查：{mark}");
        if let Some(msg) = server_message {
            println!("  Server message（來源：遠端伺服器）：{}", oh_my_moda_agent::terminal_text::for_stdout(&msg));
        }
    } else {
        println!("  健康檢查：未執行（未核准，fail-closed）");
    }
    Ok(())
}

/// OAuth 欄位與核准狀態列（`mcp get` 設定伺服器）。
fn print_oauth_cfg(cfg: &McpServerConfig) {
    if let Some(client_id) = &cfg.client_id {
        println!("  OAuth client id：{}", client_id);
    }
    if let Some(port) = cfg.callback_port {
        println!("  OAuth callback port：{}", port);
    }
    if !cfg.env.is_empty() {
        println!("  環境變數：{}", cfg.env.len());
    }
    if !cfg.headers.is_empty() {
        println!("  標頭：{}", cfg.headers.len());
    }
    if cfg.approved {
        println!("  核准：已核准");
    } else {
        println!("  核准：⏸ Pending approval（未核准，不得建立連線）");
    }
}

pub(crate) async fn run(name: String) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let listing = super::config::list_all(&cwd)?;
    print_not_checked(&listing.broken_files);
    // A3：在健康檢查之前先告知已安裝外掛的 MCP 伺服器。
    let plugin_rows = installed(&listing);
    notify(&plugin_rows);
    if let Some((scope, _, server)) = listing.servers.iter().find(|(_, n, _)| n == &name) {
        return print_config_server(&name, scope, server, &cwd, &listing).await;
    }
    if let Some(row) = plugin_rows.iter().find(|r| r.name == name) {
        print_plugin_server(&name, row).await;
        return Ok(());
    }
    bail!("找不到 MCP 伺服器 '{}'（請先用 'ommd mcp add' 新增，或確認名稱與 scope 是否正確）", name);
}

#[cfg(test)]
mod tests;
