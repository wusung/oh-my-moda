//! D-053：MCP OAuth metadata discovery。
//! 1. RFC 9728：GET `<origin>/.well-known/oauth-protected-resource<path>`（再試不帶 path），
//!    取 `authorization_servers[0]`；取不到時以伺服器 origin 當授權伺服器（MCP 2025-03-26 相容）。
//! 2. RFC 8414：GET `<as origin>/.well-known/oauth-authorization-server<as path>`（再試不帶 path），
//!    取 `authorization_endpoint`（與 `token_endpoint`）。
//! 任一步取不到 `authorization_endpoint` 時回傳 Err，由呼叫端退回 `<server>/oauth/authorize`。

use anyhow::{anyhow, Context, Result};
use oh_my_moda_model::tls::{InvalidProxy, invalid_proxy};
use reqwest::Url;
use serde_json::Value;
use std::time::Duration;

/// discovery 每個請求的逾時。
const DISCOVERY_TIMEOUT_SECS: u64 = 5;

/// 探索到的 OAuth 端點。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OAuthEndpoints {
    pub authorization_endpoint: String,
    pub token_endpoint: Option<String>,
}

/// 依 RFC 9728 → RFC 8414 探索授權端點。
pub(crate) async fn discover(server_url: &str) -> Result<OAuthEndpoints> {
    // 錯誤訊息不含網址：`server_url` 是展開後的值，可能含金鑰。
    let server = Url::parse(server_url).map_err(|e| anyhow!("無效的伺服器 URL：{e}"))?;
    let client = oh_my_moda_model::tls::client_builder()
        .timeout(Duration::from_secs(DISCOVERY_TIMEOUT_SECS))
        .build()
        .context("failed to build HTTP client")?;
    let resource = fetch_first(&client, &well_known_urls(&server, "oauth-protected-resource")).await?;
    let auth_server = resource
        .as_ref()
        .and_then(|v| v.get("authorization_servers"))
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .map(Url::parse)
        .transpose()
        .context("authorization_servers[0] 不是有效 URL")?
        .unwrap_or_else(|| origin_of(&server));
    let metadata = fetch_first(&client, &well_known_urls(&auth_server, "oauth-authorization-server"))
        .await?
        .ok_or_else(|| anyhow!("授權伺服器沒有提供 RFC 8414 metadata"))?;
    let authorization_endpoint = metadata
        .get("authorization_endpoint")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("授權伺服器 metadata 缺少 authorization_endpoint"))?
        .to_string();
    let token_endpoint = metadata
        .get("token_endpoint")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    Ok(OAuthEndpoints { authorization_endpoint, token_endpoint })
}

/// `<origin>/.well-known/<suffix><path>`（path 非空時）與 `<origin>/.well-known/<suffix>`。
pub(crate) fn well_known_urls(base: &Url, suffix: &str) -> Vec<Url> {
    let path = base.path().trim_end_matches('/');
    let mut paths = Vec::new();
    if !path.is_empty() {
        paths.push(format!("/.well-known/{suffix}{path}"));
    }
    paths.push(format!("/.well-known/{suffix}"));
    paths
        .into_iter()
        .map(|p| {
            let mut u = origin_of(base);
            u.set_path(&p);
            u
        })
        .collect()
}

fn origin_of(url: &Url) -> Url {
    let mut u = url.clone();
    u.set_path("/");
    u.set_query(None);
    u.set_fragment(None);
    u
}

/// 依序 GET，回傳第一個 2xx 且本體為 JSON 物件的結果。代理網址無效時回傳 Err（D-245）。
async fn fetch_first(client: &reqwest::Client, urls: &[Url]) -> Result<Option<Value>, InvalidProxy> {
    for url in urls {
        let resp = match client.get(url.clone()).header("Accept", "application/json").send().await {
            Ok(resp) => resp,
            Err(e) => match invalid_proxy(&e) {
                Some(invalid) => return Err(invalid),
                None => continue,
            },
        };
        if !resp.status().is_success() {
            continue;
        }
        if let Ok(v) = resp.json::<Value>().await {
            if v.is_object() {
                return Ok(Some(v));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
