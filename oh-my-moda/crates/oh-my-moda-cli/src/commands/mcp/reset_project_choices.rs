use super::config::{config_path_for_scope, load_config, save_config, Scope};
use anyhow::{Context, Result};

/// FR-066-11：清除此專案內所有 .mcp.json 伺服器的核准/拒絕狀態。
/// D-053：只處理 project scope（`./.mcp.json`）；local scope（~/.ommd.json）不受影響。
pub(crate) fn run() -> Result<()> {
    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let path = config_path_for_scope(Scope::Project, &cwd);
    let mut servers = load_config(&path)?;
    if servers.is_empty() {
        println!("此專案（{}）中沒有 .mcp.json 伺服器，無需重設。", path.display());
        return Ok(());
    }
    for cfg in servers.values_mut() {
        cfg.approved = false;
        cfg.rejected = false;
    }
    save_config(&path, &servers)
        .with_context(|| format!("failed to update MCP config {}", path.display()))?;
    println!("已重設此專案內 {} 個 .mcp.json 伺服器的核准/拒絕狀態（{}）。", servers.len(), path.display());
    Ok(())
}
