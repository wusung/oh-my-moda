use super::config::{add_server, scope_location, McpServerConfig, Scope};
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
    // D-210：只有 `url`、沒有 `type`（或 `type` 空白）且沒有 `command` 時拒絕，不寫入設定。
    if parsed.kind.trim().is_empty() && parsed.command.is_none() && parsed.url.is_some() {
        bail!(
            r#"MCP server '{name}': Invalid configuration: it has a "url" but no "type". Add "type": "http" (or "sse" / "ws")."#
        );
    }
    // 沒有 type 而有 command 時為 stdio（AC-066-04）。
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

/// 解析 add-json 的 `type` 欄位（REQ-066、D-087），與 Claude Code 相同：接受 stdio、sse、http、ws，
/// `streamable-http` 為 http 別名；其他值（含 `websocket`）拒絕並列出可用值。
/// 錯誤訊息一律含伺服器名稱（NFR-066-04）。
fn resolve_transport(name: &str, kind: &str) -> Result<String> {
    let transport = McpTransport::resolve(kind, false);
    if matches!(transport, McpTransport::Unsupported(_)) {
        bail!(
            "MCP server '{name}': Invalid configuration: unknown \"type\" ('{kind}'). Use \"stdio\", \"sse\", \"http\" (or \"streamable-http\") or \"ws\"."
        );
    }
    Ok(transport.as_str().to_string())
}

#[cfg(test)]
mod tests;
