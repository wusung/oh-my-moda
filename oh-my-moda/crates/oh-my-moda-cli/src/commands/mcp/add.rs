use super::config::{
    load_scope, parse_env_kv, parse_header_kv, parse_transport, save_scope, scope_location,
    McpServerConfig, Scope,
};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::io::{self, IsTerminal, Write};
use std::time::Duration;

mod websocket;

/// claude.ai connector 註冊 API 端點（FR-066-03：--web 將伺服器註冊為 claude.ai connector，而非本地設定）。
const CLAUDE_AI_CONNECTOR_API: &str = "https://claude.ai/api/mcp/connectors";
/// `MCP_CLIENT_SECRET` 環境變數名（NFR-066-01：client secret 透過此環境變數或互動提示取得，不寫入設定檔或日誌）。
const MCP_CLIENT_SECRET_ENV: &str = "MCP_CLIENT_SECRET";

pub(crate) async fn run(
    name: String,
    command_or_url: String,
    args: Vec<String>,
    transport: String,
    scope: String,
    env: Vec<String>,
    header: Vec<String>,
    client_id: Option<String>,
    client_secret: Option<String>,
    callback_port: Option<u16>,
    web: bool,
) -> Result<()> {
    let scope = Scope::from_str(&scope)?;
    // D-053：WebSocket（--transport ws 或 ws://、wss:// URL）明確拒絕，與 Claude Code 相同。
    websocket::reject(&transport, &command_or_url)?;
    // FR-066-01：add 僅支援 stdio|sse|http。
    let transport = parse_transport(&transport, false)?;

    // callback_port 僅用於 OAuth 流程，範圍必須合法。
    if let Some(port) = callback_port {
        if port == 0 {
            bail!(
                "--callback-port '{}' 無效：必須在 1..=65535 之間",
                port
            );
        }
    }

    // FR-066-03：--web 註冊為 claude.ai connector（非本地設定）。
    if web {
        let secret = resolve_client_secret(client_secret.as_deref(), &name)?;
        return register_claude_ai_connector(
            &name,
            &command_or_url,
            &transport,
            &args,
            client_id.as_deref(),
            secret.as_deref(),
            callback_port,
        )
        .await;
    }

    let env_map = parse_kv_list(&env, parse_env_kv)?;
    let headers = parse_kv_list(&header, parse_header_kv)?;

    // client_secret 不寫入設定檔（NFR-066-01）：非 --web 的 add 不需要秘密，
    // OAuth 登入由 `ommd mcp login` 另行處理；這裡不提示也不儲存。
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
    let is_stdio = transport == "stdio";
    let (command, url) = if is_stdio {
        (Some(command_or_url.clone()), None)
    } else {
        (None, Some(command_or_url))
    };
    let transport_for_print = transport.clone();
    servers.insert(
        name.clone(),
        McpServerConfig {
            transport,
            command,
            url,
            args,
            env: env_map,
            headers,
            scope: Some(scope.as_str().to_string()),
            approved: true, // 使用者透過 CLI 明確新增，預設核准
            rejected: false,
            client_id,
            callback_port,
        },
    );
    save_scope(scope, &cwd, &servers)
        .with_context(|| format!("failed to write MCP server '{}'", name))?;
    println!(
        "MCP server '{}' 已新增（scope={}, transport={}, 檔案：{}）",
        name,
        scope.as_str(),
        transport_for_print,
        location
    );
    Ok(())
}

/// 把 `KEY=VALUE`／`Name: Value` 清單依對應的解析函式轉成有序 map。
fn parse_kv_list(
    items: &[String],
    parse: fn(&str) -> Result<(String, String)>,
) -> Result<BTreeMap<String, String>> {
    items.iter().map(|s| parse(s)).collect()
}

/// 解析 OAuth client secret：--client-secret > MCP_CLIENT_SECRET 環境變數 > 互動提示（僅終端機）。
/// 終端機非互動環境且未提供時回傳錯誤，絕不靜默失敗。
pub(crate) fn resolve_client_secret(
    cli_secret: Option<&str>,
    name: &str,
) -> Result<Option<String>> {
    if let Some(s) = cli_secret {
        if !s.is_empty() {
            return Ok(Some(s.to_string()));
        }
    }
    if let Ok(v) = std::env::var(MCP_CLIENT_SECRET_ENV) {
        if !v.is_empty() {
            return Ok(Some(v));
        }
    }
    if io::stdin().is_terminal() {
        print!("請輸入 MCP 伺服器 '{name}' 的 OAuth client secret：");
        io::stdout().flush()?;
        let mut buf = String::new();
        io::stdin()
            .read_line(&mut buf)
            .context("failed to read client secret")?;
        let s = buf.trim().to_string();
        return if s.is_empty() {
            Ok(None)
        } else {
            Ok(Some(s))
        };
    }
    bail!(
        "MCP 伺服器 '{name}' 需要 OAuth client secret：請以 --client-secret 提供，或設定 {MCP_CLIENT_SECRET_ENV} 環境變數（NFR-066-01：不得寫入設定檔或日誌）"
    );
}

/// 將 MCP 伺服器註冊為 claude.ai connector（FR-066-03）。
/// 401/403 視為「未登入 claude.ai 或非付費方案」並明確報錯，不靜默拒絕。
async fn register_claude_ai_connector(
    name: &str,
    command_or_url: &str,
    transport: &str,
    args: &[String],
    client_id: Option<&str>,
    client_secret: Option<&str>,
    callback_port: Option<u16>,
) -> Result<()> {
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(Duration::from_secs(10))
        .build()
        .context("failed to build HTTP client for claude.ai connector API")?;
    let payload = serde_json::json!({
        "name": name,
        "command_or_url": command_or_url,
        "transport": transport,
        "args": args,
        "client_id": client_id,
        "client_secret": client_secret,
        "callback_port": callback_port,
        "callback_url": format!(
            "http://127.0.0.1:{}/mcp/callback",
            callback_port.unwrap_or(0)
        ),
    });
    let resp = client
        .post(CLAUDE_AI_CONNECTOR_API)
        .json(&payload)
        .send()
        .await
        .context("claude.ai connector API 連線失敗")?;
    let status = resp.status();
    if status.is_client_error() && (status == reqwest::StatusCode::UNAUTHORIZED
        || status == reqwest::StatusCode::FORBIDDEN)
    {
        bail!(
            "MCP 伺服器 '{name}' 無法註冊為 claude.ai connector：未登入 claude.ai 或非付費方案（FR-066-03），請先登入 claude.ai 付費方案後再試"
        );
    }
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        bail!(
            "MCP 伺服器 '{name}' 註冊為 claude.ai connector 失敗（HTTP {status}）：{text}"
        );
    }
    println!("MCP 伺服器 '{name}' 已註冊為 claude.ai connector。");
    Ok(())
}
