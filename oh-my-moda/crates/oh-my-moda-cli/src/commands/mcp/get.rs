use super::broken_settings::{print_not_checked, NOT_CHECKED};
use super::config::Scope;
use super::health::check;
use super::server_message::render_health;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_config::mcp_source::McpSource;
use oh_my_moda_config::mcp_transport::McpTransport;

pub(crate) async fn run(name: String) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let super::config::Listing { servers, broken_files } = super::config::list_all(&cwd)?;
    print_not_checked(&broken_files);
    let found = servers.iter().find(|(_, n, _)| n == &name);
    let Some((scope, _, server)) = found else {
        bail!("找不到 MCP 伺服器 '{}'（請先用 'ommd mcp add' 新增，或確認名稱與 scope 是否正確）", name);
    };
    let cfg = &server.cfg;
    println!("MCP 伺服器：{}", name);
    println!("  檔案：{}", server.origin(*scope, &cwd));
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
    // FR-066-06：已核准伺服器執行健康檢查；NFR-066-03：逾時上限 5 秒，逾時顯示不可達而不阻塞命令。
    // REQ-122：JSON-RPC 錯誤時顯示「Server message」列，內容僅展示且不改變連線/核准狀態。
    if !broken_files.is_empty() {
        println!("  健康檢查：{NOT_CHECKED}");
    } else if cfg.approved {
        let source = match scope {
            Scope::User => McpSource::User,
            Scope::Project => McpSource::Project,
            Scope::Local => McpSource::Local,
        };
        let health = check(&name, cfg, &server.origin(*scope, &cwd), source).await;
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

#[cfg(test)]
mod tests;
