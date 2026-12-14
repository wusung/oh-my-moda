use super::config::config_path_for_scope;
use super::health::{check, HealthStatus};
use anyhow::{bail, Result};

pub(crate) async fn run(name: String) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let servers = super::config::list_all(&cwd)?;
    let found = servers.iter().find(|(_, n, _)| n == &name);
    let Some((scope, _, cfg)) = found else {
        bail!("找不到 MCP 伺服器 '{}'（請先用 'ommd mcp add' 新增，或確認名稱與 scope 是否正確）", name);
    };
    let path = config_path_for_scope(*scope, &cwd);
    println!("MCP 伺服器：{}", name);
    println!("  檔案：{}", path.display());
    println!("  範圍：{}", scope.as_str());
    println!("  傳輸：{}", cfg.transport);
    if cfg.transport == "stdio" {
        if let Some(cmd) = &cfg.command {
            println!("  命令：{}", cmd);
        }
        if !cfg.args.is_empty() {
            println!("  參數：{}", cfg.args.join(" "));
        }
    } else if let Some(url) = &cfg.url {
        println!("  URL：{}", url);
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
    if cfg.approved {
        let health = check(cfg).await;
        let mark = match health {
            HealthStatus::Ok => "可達".to_string(),
            HealthStatus::Unreachable(reason) => format!("不可達（{reason}）"),
        };
        println!("  健康檢查：{mark}");
    } else {
        println!("  健康檢查：未執行（未核准，fail-closed）");
    }
    Ok(())
}
