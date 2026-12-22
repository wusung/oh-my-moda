use super::config::{load_scope, parse_transport, save_scope, scope_location, McpServerConfig, Scope};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Read;

/// add-json 接受的伺服器定義（相容 Claude Code mcpServers 條目，擴充 transport/scope/approved）。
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
    #[serde(default, rename = "scope")]
    scope: Option<String>,
    #[serde(default)]
    approved: Option<bool>,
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
    // REQ-066-04 / AC-066-04：JSON 未帶 type 時預設 stdio（命令式伺服器），與
    // claude mcp add-json 行為一致；command/url 再依 transport 驗證。
    let kind: &str = if parsed.kind.is_empty() { "stdio" } else { parsed.kind.as_str() };
    let transport = resolve_transport(kind)?;

    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let location = scope_location(scope, &cwd);
    let mut servers = load_scope(scope, &cwd)?;
    if servers.contains_key(&name) {
        bail!(
            "MCP server '{}' 已存在於 {}（scope={})，請先用 'ommd mcp remove {}' 移除或改用其他名稱",
            name,
            location,
            scope.as_str(),
            name
        );
    }
    let transport_for_print = transport.clone();
    servers.insert(
        name.clone(),
        McpServerConfig {
            transport,
            command: parsed.command,
            args: parsed.args,
            url: parsed.url,
            env: parsed.env,
            headers: parsed.headers,
            scope: parsed.scope.or_else(|| Some(scope.as_str().to_string())),
            approved: parsed.approved.unwrap_or(true),
            rejected: false,
            client_id: None,
            callback_port: None,
        },
    );
    save_scope(scope, &cwd, &servers)
        .with_context(|| format!("failed to write MCP server '{}'", name))?;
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
fn resolve_transport(kind: &str) -> Result<String> {
    let kind_lower = kind.to_ascii_lowercase();
    match kind_lower.as_str() {
        "streamable-http" => Ok("http".to_string()),
        "ws" => bail!("ommd 尚未支援 WebSocket 傳輸（D-087）"),
        "websocket" => bail!(
            "invalid transport '{}': expected one of stdio, sse, http, ws",
            kind
        ),
        _ => parse_transport(kind, false),
    }
}

#[cfg(test)]
mod tests;
