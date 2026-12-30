//! Chat Completions 協定的模型清單（REQ-323 FR-323-11、FR-323-40）。
//!
//! `GET {base_url}/models`，只去掉結尾的 `/`，不補 `/v1`。
//! 錯誤訊息含供應商 id、主機、狀態碼；401 另列金鑰來源；不含金鑰與標頭值。

use anyhow::Context as _;
use crate::anthropic::KeyResolver;
use crate::client_timeouts::ClientTimeouts;
use crate::error::{HttpStatusError, endpoint_host};
use serde_json::Value;

use super::config::ChatConfig;

/// 模型清單網址：只去掉結尾的 `/`，不補 `/v1`。
pub(crate) fn models_url(base_url: &str) -> String {
    format!("{}/models", base_url.trim_end_matches('/'))
}

/// 取得供應商的模型清單，回傳原始 JSON（呼叫端自行解析 `data[*].id`）。
///
/// `key`：沒有解析器或回 `Ok(None)` 時不帶 `Authorization`；`Ok(Some(k))` 時
/// 帶 `Authorization: Bearer <k>`；`Err` 時回錯且不送請求。
pub async fn list_models(
    client: &reqwest::Client,
    config: &ChatConfig,
    key: Option<&KeyResolver>,
) -> Result<Value, anyhow::Error> {
    let url = models_url(&config.base_url);
    let host = endpoint_host(&config.base_url);
    let timeouts = ClientTimeouts::from_env();

    let mut request = client.get(&url);
    request = config.headers.apply(request, &config.version);
    match key {
        None => {}
        Some(resolver) => match resolver()? {
            Some(k) => request = request.bearer_auth(k),
            None => {}
        },
    }

    let response = timeouts.send(&host, request).await?;
    let status = response.status();
    if !status.is_success() {
        let code = status.as_u16();
        let err = HttpStatusError::from_response(host, response, &timeouts).await;
        let snippet = err.snippet.clone();
        let key_source_msg = match &config.key_source {
            Some(src) => format!("(key source: {src})"),
            None => "(no key configured)".to_string(),
        };
        let message = if code == 401 {
            format!(
                "provider {} model endpoint {} returned HTTP 401: {snippet} {key_source_msg}",
                config.provider_id, err.host
            )
        } else {
            format!(
                "provider {} model endpoint {} returned HTTP {code}: {snippet}",
                config.provider_id, err.host
            )
        };
        // 保留 HttpStatusError 型別於鏈中，讓 http_status_of 取得到狀態碼。
        return Err(
            Result::<Value, HttpStatusError>::Err(err)
                .context(message)
                .unwrap_err(),
        );
    }

    // 只印主機，不印整個網址；保留可重試的錯誤型別。
    timeouts.read_json(&host, response).await
}

#[cfg(test)]
mod tests;
