use crate::plugin_mcp::{installed, notify, Row, Status};
use super::broken_settings::{print_not_checked, NOT_CHECKED};
use super::config::{list_all, Listing, OLD_FILE_LABEL, Scope};
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_config::mcp_source::McpSource;
use oh_my_moda_config::mcp_transport::McpTransport;
use oh_my_moda_config::printable::printable;
use super::health::{check, check_server};
use super::server_message::render_health;
use anyhow::Result;

pub(crate) async fn run() -> Result<()> {
    let cwd = std::env::current_dir()?;
    let listing = list_all(&cwd)?;
    print_not_checked(&listing.broken_files);
    // A3：在健康檢查之前先告知已安裝外掛的 MCP 伺服器。
    let plugin_rows = installed(&listing);
    notify(&plugin_rows);
    let servers_empty = listing.servers.is_empty() && plugin_rows.is_empty();
    if servers_empty {
        println!("尚未配置任何 MCP 伺服器。");
        return Ok(());
    }
    println!("{:<28} {:<8} {:<10} {:<10} {:<10}", "名稱", "範圍", "傳輸", "核准", "命令/URL");
    println!("{}", "-".repeat(80));
    for (scope, name, server) in &listing.servers {
        let cfg = &server.cfg;
        let approved_mark = if cfg.approved { "✓" } else { "⏸ Pending approval" };
        let transport = server.expanded.transport();
        let target = if *transport == McpTransport::Stdio {
            cfg.command.as_deref().unwrap_or("-")
        } else {
            cfg.url.as_deref().unwrap_or("-")
        };
        println!(
            "{:<28} {:<8} {:<10} {:<18} {}",
            name,
            scope.as_str(),
            transport,
            approved_mark,
            without_defaults(target)
        );
        if cfg.from_old_file {
            println!("{:<28} 來源：{}", "", OLD_FILE_LABEL);
        }
        if !listing.broken_files.is_empty() {
            println!("{:<28} 健康檢查：{}", "", NOT_CHECKED);
            continue;
        }
        if !cfg.approved {
            println!(
                "{:<28} {:<8} {:<10} {:<10} {}",
                "", "", "", "", "（未核准：不得建立任何網路連線，fail-closed）"
            );
            continue;
        }
        // FR-066-06：已核准伺服器必須執行健康檢查；NFR-066-03：逾時上限 5 秒，逾時顯示不可達而不阻塞整個命令。
        // REQ-122：JSON-RPC 錯誤時「Server message」列僅在單一伺服器頁面（get）顯示；list 僅標示健檢結果。
        let source = match scope {
            Scope::User => McpSource::User,
            Scope::Project => McpSource::Project,
            Scope::Local => McpSource::Local,
        };
        let health = check(name, cfg, &server.origin(*scope, &cwd), source).await;
        let (mark, _server_message) = render_health(&health);
        println!("{:<28} 健康檢查：{}", "", mark);
    }
    // 已安裝外掛附的 MCP 伺服器。
    for row in &plugin_rows {
        let cfg = row.server.entry();
        let target = match row.server.expanded().transport() {
            McpTransport::Stdio => cfg.command.as_deref().unwrap_or("-"),
            _ => cfg.url.as_deref().unwrap_or("-"),
        };
        let approved_mark = if row.status == Status::Start { "✓" } else { "⏸" };
        println!(
            "{:<28} {:<8} {:<10} {:<10} {}",
            printable(&row.name),
            "plugin",
            row.server.expanded().transport(),
            approved_mark,
            without_defaults(target),
        );
        println!("{:<28} 來源：外掛 '{}'", "", printable(&row.plugin));
        if row.status == Status::Start {
            let health = check_server(&row.name, &row.server).await;
            let (mark, _server_message) = render_health(&health);
            println!("{:<28} 健康檢查：{}", "", mark);
        } else {
            let reason = match &row.status {
                Status::Denied => "被政策拒絕".to_string(),
                Status::Disabled => "已停用".to_string(),
                Status::Duplicate(of) => format!("與 {of} 重複"),
                Status::Unavailable(reason) => reason.clone(),
                Status::Start => unreachable!(),
            };
            println!("{:<28} 未啟動：{}", "", reason);
        }
    }
    for (scope, name, server) in &listing.servers {
        if let Some(warning) = server.expanded.missing_warning(name, &server.origin(*scope, &cwd)) {
            println!("警告：{warning}");
        }
    }
    Ok(())
}
