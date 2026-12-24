use super::config::{add_server, parse_transport, scope_location, McpServerConfig, Scope};
use anyhow::{bail, Context, Result};
use oh_my_moda_config::mcp_transport::McpTransport;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Read;

/// add-json 接受的伺服器定義（相容 Claude Code mcpServers 條目；其他欄位忽略，不寫入）。
#[derive(Debug, Deserialize)]
struct AddJsonServer {
    #[serde(default, rename = "type")]
    kind: String,
    #[serde(default)]
    command: Option<String>,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
}

pub(crate) fn run(name: String, json: String, scope: String, client_secret: Option<String>) -> Result<()> {
    // client_secret 不寫入設定檔（NFR-066-01）：add-json 不強制 OAuth 秘密；
    // 僅在以 --client_secret 顯式提供時驗證可取得（CLI > MCP_CLIENT_SECRET > 互動提示）。
    // OAuth 登入由 `ommd mcp login` 另行處理。
    if client_secret.is_some() {
        let _ = super::add::resolve_client_secret(client_secret.as_deref(), &name)?;
    }
    let scope = Scope::from_str(&scope)?;

    let definition: String = if json == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .context("failed to read JSON from stdin")?;
        buf
    } else {
        json
    };

    let parsed: AddJsonServer =
        serde_json::from_str(&definition).context("invalid MCP server JSON")?;
    // JSON 未帶 type 時：有 command 為 stdio（AC-066-04），否則為遠端（D-207）。
    let transport = resolve_transport(&name, McpTransport::resolve(&parsed.kind, parsed.command.is_some()).as_str())?;

    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let location = scope_location(scope, &cwd);
    let transport_for_print = transport.clone();
    let server = McpServerConfig {
        transport,
        command: parsed.command,
        args: parsed.args,
        url: parsed.url,
        env: parsed.env,
        headers: parsed.headers,
        ..Default::default()
    };
    add_server(scope, &cwd, &name, server)?;
    println!(
        "MCP server '{}' 已透過 add-json 註冊（scope={}, transport={}, 檔案：{}）",
        name,
        scope.as_str(),
        transport_for_print,
        location
    );
    Ok(())
}

/// 解析 add-json 的 `type` 欄位（2026-12-20 REQ-066 重裁）：僅收 stdio／sse／http，
/// 其中 `streamable-http` 為 http 別名（與 Claude Code 一致）；`websocket` 以 CC 同義訊息拒絕
///（列出 stdio、sse、http、ws）；`ws` 暫時拒絕並標註 D-087（ommd 尚未實作 WebSocket 傳輸）。
/// 錯誤訊息一律含伺服器名稱（NFR-066-04）。
fn resolve_transport(name: &str, kind: &str) -> Result<String> {
    let transport = McpTransport::resolve(kind, false);
    match transport.as_str().to_ascii_lowercase().as_str() {
        "ws" => bail!(
            "MCP server '{name}': ommd 尚未支援 WebSocket（ws）傳輸（D-087），拒絕註冊"
        ),
        "websocket" => bail!(
            "MCP server '{name}': Invalid configuration: unknown \"type\" ('{kind}'). Use \"stdio\", \"sse\", \"http\" (or \"streamable-http\") or \"ws\"."
        ),
        _ => parse_transport(transport.as_str(), false)
            .map_err(|e| anyhow::anyhow!("MCP server '{name}': {e}")),
    }
}

#[cfg(test)]
mod tests;
