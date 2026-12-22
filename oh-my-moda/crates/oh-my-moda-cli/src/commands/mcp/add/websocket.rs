//! D-053：`mcp add` 拒絕 WebSocket。支援的傳輸類型與 Claude Code 相同：stdio、sse、http。

use anyhow::{bail, Result};

/// `--transport ws|wss|websocket`，或目標為 `ws://`／`wss://` URL 時回傳錯誤。
pub(super) fn reject(transport: &str, command_or_url: &str) -> Result<()> {
    let t = transport.trim().to_ascii_lowercase();
    let target = command_or_url.trim().to_ascii_lowercase();
    let ws_transport = matches!(t.as_str(), "ws" | "wss" | "websocket");
    let ws_url = target.starts_with("ws://") || target.starts_with("wss://");
    if ws_transport || ws_url {
        bail!(
            "不支援 WebSocket 傳輸（transport='{}', target='{}'）：ommd mcp add 支援的傳輸類型為 stdio、sse、http（與 Claude Code 相同）",
            transport,
            command_or_url
        );
    }
    Ok(())
}
