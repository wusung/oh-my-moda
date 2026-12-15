use super::config::{get_token, remove_token};
use anyhow::Result;

/// FR-066-10：清除該伺服器儲存的 OAuth 憑證；logout 後的 list/get 不得再使用舊憑證。
pub(crate) fn run(name: String) -> Result<()> {
    let had = get_token(&name)?.is_some();
    remove_token(&name)?;
    if had {
        println!("MCP server '{}' 的 OAuth 憑證已清除。", name);
    } else {
        println!("MCP server '{}' 沒有儲存的 OAuth 憑證。", name);
    }
    Ok(())
}
