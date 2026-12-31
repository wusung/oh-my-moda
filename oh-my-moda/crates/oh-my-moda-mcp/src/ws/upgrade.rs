//! WebSocket 的 HTTP 升級請求。經由 reqwest 送出，TLS、代理與轉址政策與 HTTP 傳輸相同。

use crate::http::error::Sanitizer;
use crate::http::headers;
use crate::server_error::McpServerError;
use anyhow::{anyhow, bail, Result};
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_model::tls::{describe_error, mcp_client_builder, mcp_redirect_refused};
use reqwest::header::{
    HeaderMap, HeaderValue, CONNECTION, SEC_WEBSOCKET_ACCEPT, SEC_WEBSOCKET_KEY, SEC_WEBSOCKET_PROTOCOL, SEC_WEBSOCKET_VERSION, UPGRADE,
};
use reqwest::{StatusCode, Url};
use tokio_tungstenite::tungstenite::handshake::{client::generate_key, derive_accept_key};
use tokio_tungstenite::tungstenite::protocol::Role;
use tokio_tungstenite::WebSocketStream;

/// MCP 的 WebSocket 子協定。
const SUBPROTOCOL: &str = "mcp";

pub(super) type Socket = WebSocketStream<reqwest::Upgraded>;

/// 送出升級請求並核對回應。不設逾時，由呼叫者限制。
pub(super) async fn open(name: &str, config: &McpServer, clean: &Sanitizer) -> Result<Socket> {
    let expanded = config.expanded();
    let Some(url) = http_url(expanded.url().unwrap_or_default()) else {
        let shown = clean.clean(&without_defaults(config.entry().url.as_deref().unwrap_or_default()));
        bail!("MCP server '{name}' has url '{shown}', which is not a ws or wss address; it was not contacted");
    };
    let mut headers = headers::build(expanded.headers()).map_err(|e| anyhow!("MCP server '{name}': {e}"))?;
    let key = generate_key();
    // `insert` 蓋過設定中的同名標頭。
    headers.insert(CONNECTION, HeaderValue::from_static("Upgrade"));
    headers.insert(UPGRADE, HeaderValue::from_static("websocket"));
    headers.insert(SEC_WEBSOCKET_VERSION, HeaderValue::from_static("13"));
    headers.insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(SUBPROTOCOL));
    headers.insert(SEC_WEBSOCKET_KEY, HeaderValue::from_str(&key)?);
    let client = mcp_client_builder()
        .http1_only()
        .build()
        .map_err(|e| anyhow!("MCP server '{name}': could not create the HTTP client: {}", describe_error(&e)))?;
    let failed = |err: reqwest::Error| {
        let reason = match mcp_redirect_refused(&err) {
            Some(refused) => refused.to_string(),
            None => describe_error(&err.without_url()),
        };
        anyhow!("MCP server '{name}' WebSocket connection failed: {}", clean.clean(&reason))
    };
    let response = client.get(url).headers(headers).send().await.map_err(failed)?;
    let status = response.status();
    if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) {
        return Err(anyhow::Error::new(McpServerError::Unauthorized {
            server: name.to_string(),
            status: status.as_u16(),
            configured_auth: expanded.headers().keys().any(|k| k.eq_ignore_ascii_case("authorization")),
            code: None,
            message: None,
        }));
    }
    if status != StatusCode::SWITCHING_PROTOCOLS {
        bail!("MCP server '{name}' refused the WebSocket connection (HTTP {})", status.as_u16());
    }
    check_answer(response.headers(), &key).map_err(|e| anyhow!("MCP server '{name}' answered the WebSocket upgrade incorrectly: {e}"))?;
    let socket = response.upgrade().await.map_err(failed)?;
    Ok(WebSocketStream::from_raw_socket(socket, Role::Client, None).await)
}

/// `ws`→`http`、`wss`→`https`；其他網址回 `None`。
fn http_url(url: &str) -> Option<Url> {
    let parsed = Url::parse(url).ok()?;
    let scheme = match parsed.scheme() {
        "ws" => "http",
        "wss" => "https",
        _ => return None,
    };
    // `ws`／`wss` 與 `http`／`https` 同屬有預設埠的網址，換掉開頭後其餘不變。
    let rest = &parsed.as_str()[parsed.scheme().len()..];
    Url::parse(&format!("{scheme}{rest}")).ok()
}

/// 核對 `Sec-WebSocket-Accept`；子協定可以不回，回了就必須是 `mcp`。
fn check_answer(headers: &HeaderMap, key: &str) -> std::result::Result<(), &'static str> {
    if headers.get(SEC_WEBSOCKET_ACCEPT).map(HeaderValue::as_bytes) != Some(derive_accept_key(key.as_bytes()).as_bytes()) {
        return Err("wrong Sec-WebSocket-Accept");
    }
    match headers.get(SEC_WEBSOCKET_PROTOCOL) {
        Some(value) if value.as_bytes() != SUBPROTOCOL.as_bytes() => Err("wrong Sec-WebSocket-Protocol"),
        _ => Ok(()),
    }
}
