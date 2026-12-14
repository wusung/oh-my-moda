use super::config::{list_all};
use anyhow::Result;

pub(crate) fn run() -> Result<()> {
    let cwd = std::env::current_dir()?;
    let servers = list_all(&cwd)?;
    if servers.is_empty() {
        println!("尚未配置任何 MCP 伺服器。");
        return Ok(());
    }
    println!("{:<28} {:<8} {:<10} {:<10} {}", "名稱", "範圍", "傳輸", "核准", "命令/URL");
    println!("{}", "-".repeat(80));
    for (scope, name, cfg) in &servers {
        let approved_mark = if cfg.approved { "✓" } else { "⏸ Pending approval" };
        let target = if cfg.transport == "stdio" {
            cfg.command.as_deref().unwrap_or("-")
        } else {
            cfg.url.as_deref().unwrap_or("-")
        };
        println!(
            "{:<28} {:<8} {:<10} {:<18} {}",
            name,
            scope.as_str(),
            cfg.transport,
            approved_mark,
            target
        );
        if !cfg.approved {
            println!("{:<28} {:<8} {:<10} {:<10} {}", "", "", "", "", "（未核准：不得建立任何網路連線，fail-closed）");
        }
    }
    Ok(())
}
