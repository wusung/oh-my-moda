use super::config::{list_all, set_token};
use anyhow::{bail, Context, Result};
use std::io::{IsTerminal, Write};

/// FR-066-09：對 HTTP/SSE/claude.ai connector 啟動 OAuth 流程；--no-browser 僅印出授權 URL，
/// 不嘗試開啟瀏覽器（本實作預設亦不開啟瀏覽器，並印出 URL 供貼回 redirect URL）。
pub(crate) async fn run(name: String, _no_browser: bool) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let servers = list_all(&cwd)?;
    let Some((_, _, cfg)) = servers.iter().find(|(_, n, _)| n == &name) else {
        bail!("找不到 MCP 伺服器 '{}'（請先用 'ommd mcp add' 新增）", name);
    };
    if cfg.transport != "http" && cfg.transport != "sse" {
        bail!(
            "MCP 伺服器 '{}' 的傳輸方式為 '{}'，login 僅支援 http/sse 伺服器（FR-066-09）",
            name,
            cfg.transport
        );
    }
    let url = cfg.url.as_deref().unwrap_or("");
    let authorize_url = format_oauth_authorize_url(
        url,
        cfg.client_id.as_deref(),
        cfg.callback_port.unwrap_or(3456),
    );
    println!("=== MCP OAuth 授權（{}）===", name);
    println!("授權 URL：{}", authorize_url);
    println!("請在瀏覽器中開啟上述 URL 完成授權，然後將重新導向的完整 URL 貼回這裡。");
    println!("（NFR-066-01：OAuth client secret 不會寫入設定檔或日誌。）");

    let redirect = read_redirect_url()?;
    let code = extract_authorization_code(&redirect)
        .context("redirect URL 中未找到授權碼（code 參數）")?;
    let token = exchange_token(url, cfg.client_id.as_deref(), cfg.callback_port, &code).await?;
    set_token(&name, &token)
        .with_context(|| format!("failed to save OAuth token for '{}'", name))?;
    println!(
        "MCP 伺服器 '{}' 的 OAuth 授權已完成（access token 已以 0600 權限儲存，client secret 未寫入設定檔）。",
        name
    );
    Ok(())
}

/// 讀取使用者貼回的重新導向 URL（終端機時印提示；非終端機可直接管線輸入，EOF/空行視為未貼回）。
fn read_redirect_url() -> Result<String> {
    if std::io::stdin().is_terminal() {
        print!("請貼回重新導向的完整 URL：");
        std::io::stdout().flush()?;
    }
    let mut buf = String::new();
    std::io::stdin()
        .read_line(&mut buf)
        .context("failed to read redirect URL")?;
    let url = buf.trim().to_string();
    if url.is_empty() {
        bail!("未貼回重新導向 URL，OAuth 流程中止");
    }
    Ok(url)
}

/// 從 `http://127.0.0.1/callback?code=xxx&state=...` 解析授權碼。
fn extract_authorization_code(redirect: &str) -> Result<String> {
    let query = redirect.split_once('?').map(|(_, q)| q).unwrap_or("");
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == "code" && !v.is_empty() {
                return Ok(v.to_string());
            }
        }
    }
    bail!("redirect URL 中未找到 code 參數");
}

fn format_oauth_authorize_url(server_url: &str, client_id: Option<&str>, callback_port: u16) -> String {
    let base = server_url.trim_end_matches('/');
    let redirect_uri = format!("http://127.0.0.1:{callback_port}/callback");
    match client_id {
        Some(id) => format!(
            "{base}/oauth/authorize?client_id={id}&redirect_uri={redirect_uri}&response_type=code&state=ommd"
        ),
        None => format!(
            "{base}/oauth/authorize?redirect_uri={redirect_uri}&response_type=code&state=ommd"
        ),
    }
}

/// 向伺服器 token 端點換取 access token。
async fn exchange_token(
    server_url: &str,
    client_id: Option<&str>,
    callback_port: Option<u16>,
    code: &str,
) -> Result<String> {
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .context("failed to build HTTP client")?;
    let redirect_uri = format!(
        "http://127.0.0.1:{}/callback",
        callback_port.unwrap_or(3456)
    );
    let resp = client
        .post(format!("{}/oauth/token", server_url.trim_end_matches('/')))
        .json(&serde_json::json!({
            "grant_type": "authorization_code",
            "code": code,
            "redirect_uri": redirect_uri,
            "client_id": client_id,
        }))
        .send()
        .await
        .context("OAuth token 端點連線失敗")?;
    let status = resp.status();
    let body: serde_json::Value = resp.json().await.unwrap_or_default();
    let error_desc: Option<String> = body
        .get("error_description")
        .or(body.get("error"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    if !status.is_success() {
        bail!(
            "OAuth 換取 token 失敗（HTTP {status}）：{}",
            error_desc.unwrap_or_else(|| body.to_string())
        );
    }
    let token = body
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("OAuth 回應中未包含 access_token"))?;
    Ok(token.to_string())
}
