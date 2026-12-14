use super::config::list_all;
use super::health::{check, HealthStatus};
use anyhow::Result;

pub(crate) async fn run() -> Result<()> {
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
            println!(
                "{:<28} {:<8} {:<10} {:<10} {}",
                "", "", "", "", "（未核准：不得建立任何網路連線，fail-closed）"
            );
            continue;
        }
        // FR-066-06：已核准伺服器必須執行健康檢查；NFR-066-03：逾時上限 5 秒，逾時顯示不可達而不阻塞整個命令。
        let health = check(cfg).await;
        let mark = match health {
            HealthStatus::Ok => "可達".to_string(),
            HealthStatus::Unreachable(reason) => format!("不可達（{reason}）"),
        };
        println!("{:<28} 健康檢查：{}", "", mark);
    }
    Ok(())
}
