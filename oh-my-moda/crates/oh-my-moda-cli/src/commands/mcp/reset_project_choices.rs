use super::config::{config_path_for_scope, load_config, Scope};
use super::session_load::local_choices;
use anyhow::{Context, Result};

/// FR-066-11：清除此專案內所有 .mcp.json 伺服器的核准/拒絕狀態。
/// D-053：只處理 project scope（`./.mcp.json`）；local scope（~/.ommd.json）不受影響。
/// D-086：選擇存在 `<cwd>/.claude/settings.local.json` 的 `enabledMcpjsonServers`／
/// `disabledMcpjsonServers`；只移除 `.mcp.json` 列出的名稱，不改 `.mcp.json`。
pub(crate) fn run() -> Result<()> {
    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let path = config_path_for_scope(Scope::Project, &cwd);
    let names: Vec<String> = load_config(&path)?.into_keys().collect();
    if names.is_empty() {
        println!("此專案（{}）中沒有 .mcp.json 伺服器，無需重設。", path.display());
        return Ok(());
    }
    let settings = local_choices::settings_local_path(&cwd);
    local_choices::clear(&cwd, &names)
        .with_context(|| format!("failed to update {}", settings.display()))?;
    println!("已重設此專案內 {} 個 .mcp.json 伺服器的核准/拒絕狀態（{}）。", names.len(), settings.display());
    Ok(())
}
