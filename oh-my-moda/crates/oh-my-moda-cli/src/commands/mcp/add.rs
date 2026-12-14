use super::config::{config_path_for_scope, load_config, parse_env_kv, parse_header_kv, parse_transport, save_config, Scope, McpServerConfig};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;

pub(crate) fn run(
    name: String,
    command_or_url: String,
    args: Vec<String>,
    transport: String,
    scope: String,
    env: Vec<String>,
    header: Vec<String>,
    _client_id: Option<String>,
    _client_secret: Option<String>,
    _callback_port: Option<u16>,
    web: bool,
) -> Result<()> {
    let scope = Scope::from_str(&scope)?;
    // FR-066-01：add 僅支援 stdio|sse|http。
    let transport = parse_transport(&transport, false)?;

    // FR-066-03：--web（claude.ai connector）定位為開放問題，暫不支援，明確報錯。
    if web {
        bail!(
            "--web（claude.ai connector）定位尚未裁決（REQ-066 開放問題），暫不支援註冊為 claude.ai connector"
        );
    }

    let mut env_map = BTreeMap::new();
    for e in &env {
        let (k, v) = parse_env_kv(e)?;
        env_map.insert(k, v);
    }
    let mut headers = BTreeMap::new();
    for h in &header {
        let (k, v) = parse_header_kv(h)?;
        headers.insert(k, v);
    }

    // NFR-066-01：client_secret 不得寫入設定檔或日誌，僅在登入時透過互動或環境變數取得。
    let _ = (_client_id, _callback_port);

    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let path = config_path_for_scope(scope, &cwd);
    let mut servers = load_config(&path)?;
    if servers.contains_key(&name) {
        bail!(
            "MCP server '{}' 已存在於 {}（scope={})，請先用 'ommd mcp remove {}' 移除或改用其他名稱",
            name,
            path.display(),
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
        },
    );
    save_config(&path, &servers)
        .with_context(|| format!("failed to write MCP server '{}'", name))?;
    println!(
        "MCP server '{}' 已新增（scope={}, transport={}, 檔案：{}）",
        name,
        scope.as_str(),
        transport_for_print,
        path.display()
    );
    Ok(())
}
