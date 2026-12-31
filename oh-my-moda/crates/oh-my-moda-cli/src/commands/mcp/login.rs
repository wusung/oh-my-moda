use super::broken_settings::ensure_can_connect;
use super::config::{list_all, set_token, Listing};
use super::oauth_discovery::{discover, OAuthEndpoints};
use anyhow::{bail, Context, Result};
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_model::tls::{InvalidProxy, invalid_proxy};
use std::io::{IsTerminal, Write};

/// FR-066-09：對 HTTP/SSE/claude.ai connector 啟動 OAuth 流程。
/// D-053：授權端點以 OAuth metadata discovery 取得（失敗退回 `<server>/oauth/authorize`）；
/// --no-browser 只印授權 URL，未帶時嘗試開瀏覽器（失敗退回印 URL）。
pub(crate) async fn run(name: String, no_browser: bool) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let Listing { servers, broken_files } = list_all(&cwd)?;
    ensure_can_connect(&broken_files)?;
    let Some((_, _, server)) = servers.iter().find(|(_, n, _)| n == &name) else {
        bail!("找不到 MCP 伺服器 '{}'（請先用 'ommd mcp add' 新增）", name);
    };
    let cfg = &server.cfg;
    let transport = server.expanded.transport();
    if !transport.is_remote() {
        bail!(
            "MCP 伺服器 '{}' 的傳輸方式為 '{}'，login 僅支援 http/sse 伺服器（FR-066-09）",
            name,
            transport
        );
    }
    // 連線與授權 URL 用展開後的值；訊息只顯示設定的寫法（REQ-299 FR-299-08）。
    let url = server.expanded.url().unwrap_or("");
    let written = without_defaults(cfg.url.as_deref().unwrap_or(""));
    let base = url.trim_end_matches('/');
    let endpoints = match discover(url).await {
        Ok(e) => e,
        Err(e) if e.is::<InvalidProxy>() => return Err(e), // D-245：後續請求也會失敗
        Err(e) => {
            eprintln!("OAuth metadata discovery 失敗（{e}），改用 {}/oauth/authorize", written.trim_end_matches('/'));
            OAuthEndpoints {
                authorization_endpoint: format!("{base}/oauth/authorize"),
                token_endpoint: None,
            }
        }
    };
    let token_endpoint = endpoints
        .token_endpoint
        .clone()
        .unwrap_or_else(|| format!("{base}/oauth/token"));
    let authorize_url = format_oauth_authorize_url(
        &endpoints.authorization_endpoint,
        cfg.client_id.as_deref(),
        cfg.callback_port.unwrap_or(3456),
    );
    println!("=== MCP OAuth 授權（{}）===", name);
    println!("授權 URL：{}", authorize_url);
    if no_browser {
        println!("請在瀏覽器中開啟上述 URL 完成授權，然後將重新導向的完整 URL 貼回這裡。");
    } else if let Err(e) = super::browser::open(&authorize_url) {
        eprintln!("無法開啟瀏覽器（{e}），請手動開啟上述授權 URL。");
        println!("請在瀏覽器中開啟上述 URL 完成授權，然後將重新導向的完整 URL 貼回這裡。");
    } else {
        println!("已嘗試以瀏覽器開啟授權 URL；完成授權後將重新導向的完整 URL 貼回這裡。");
    }
    println!("（NFR-066-01：OAuth client secret 不會寫入設定檔或日誌。）");

    let redirect = read_redirect_url()?;
    let code = extract_authorization_code(&redirect)
        .context("redirect URL 中未找到授權碼（code 參數）")?;
    let token =
        exchange_token(&token_endpoint, cfg.client_id.as_deref(), cfg.callback_port, &code)
            .await
            .map_err(|e| anyhow::anyhow!(server.expanded.redactor().redact(&e.to_string())))?;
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
        oh_my_moda_out::ignore_broken_pipe(std::io::stdout().flush())?;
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

/// 以授權端點（discovery 結果或退回值）組授權 URL；端點已帶 query 時以 `&` 接續。
fn format_oauth_authorize_url(endpoint: &str, client_id: Option<&str>, callback_port: u16) -> String {
    let sep = if endpoint.contains('?') { '&' } else { '?' };
    let redirect_uri = format!("http://127.0.0.1:{callback_port}/callback");
    match client_id {
        Some(id) => format!(
            "{endpoint}{sep}client_id={id}&redirect_uri={redirect_uri}&response_type=code&state=ommd"
        ),
        None => format!(
            "{endpoint}{sep}redirect_uri={redirect_uri}&response_type=code&state=ommd"
        ),
    }
}

/// 向 token 端點（discovery 的 token_endpoint，或退回 `<server>/oauth/token`）換取 access token。
async fn exchange_token(
    token_endpoint: &str,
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
        .post(token_endpoint)
        .json(&serde_json::json!({
            "grant_type": "authorization_code",
            "code": code,
            "redirect_uri": redirect_uri,
            "client_id": client_id,
        }))
        .send()
        .await
        .map_err(|e| match invalid_proxy(&e) {
            Some(invalid) => anyhow::anyhow!("OAuth token 端點連線失敗：{invalid}"),
            None => anyhow::Error::new(e).context("OAuth token 端點連線失敗"),
        })?;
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
