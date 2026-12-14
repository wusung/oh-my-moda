use anyhow::Result;

/// FR-066-12：將 ommd 以 MCP server 模式暴露，供其他 MCP client 連線。
/// `mcp serve` 的權限模型為開放問題（REQ-066 開放問題），此處僅印出啟動訊息，
/// 不開啟任何網路接聽，避免在未裁決前啟動實際服務。
pub(crate) fn run(_debug: bool, _verbose: bool) -> Result<()> {
    println!("ommd MCP server 模式（serve）：實作待定（REQ-066 開放問題：mcp serve 權限模型由 lead 裁決）。");
    println!("提示：--debug / --verbose 旗標已解析，目前尚未啟動實際 MCP 接聽埠。");
    Ok(())
}
