use super::config::{config_path_for_scope, load_config, Scope};
use anyhow::{bail, Result};

pub(crate) fn run(name: String) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let servers = list_all_servers(&cwd)?;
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
    Ok(())
}

/// 列出 local 與 user 範圍的全部伺服器（與 list 相同來源，供 get 查詢使用）。
fn list_all_servers(cwd: &std::path::Path) -> anyhow::Result<Vec<(Scope, String, super::config::McpServerConfig)>> {
    super::config::list_all(cwd)
}
