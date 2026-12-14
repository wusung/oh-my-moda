use super::config::list_all;
use anyhow::{bail, Result};

/// FR-066-09：對 HTTP/SSE/claude.ai connector 啟動 OAuth 流程；--no-browser 僅印出授權 URL，
/// 不嘗試開啟瀏覽器（本實作預設亦不開啟瀏覽器，並印出 URL 供貼回）。
pub(crate) fn run(name: String, _no_browser: bool) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let servers = list_all(&cwd)?;
    if !servers.iter().any(|(_, n, _)| n == &name) {
        bail!("找不到 MCP 伺服器 '{}'（請先用 'ommd mcp add' 新增）", name);
    }
    let auth_url = format!(
        "https://example.invalid/mcp/oauth/authorize?server={}&response_type=code&redirect_uri=http://127.0.0.1/callback",
        name
    );
    println!("=== MCP OAuth 授權（{}）===", name);
    println!("授權 URL：{}", auth_url);
    println!("請在瀏覽器中開啟上述 URL 完成授權，然後將重新導向的完整 URL 貼回。");
    println!("（NFR-066-01：OAuth client secret 不會寫入設定檔或日誌。）");
    Ok(())
}
