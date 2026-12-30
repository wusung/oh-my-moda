//! Chat Completions 協定的模型清單（REQ-323 FR-323-11、FR-323-40）。
//!
//! `GET {base_url}/models`，只去掉結尾的 `/`，不補 `/v1`。

use reqwest::Client;
use serde_json::Value;

use super::headers::ExtraHeaders;

/// 模型清單網址：只去掉結尾的 `/`，不補 `/v1`。
pub(crate) fn models_url(base_url: &str) -> String {
    format!("{}/models", base_url.trim_end_matches('/'))
}

/// 取得供應商的模型清單，回傳原始 JSON（呼叫端自行解析 `data[*].id`）。
pub async fn list_models(
    client: &Client,
    base_url: &str,
    headers: &ExtraHeaders,
    version: &str,
) -> Result<Value, anyhow::Error> {
    let url = models_url(base_url);
    let request = client.get(&url);
    let request = headers.apply(request, version);
    let response = request
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("failed to send model list request to {url}: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        let snippet: String = body.chars().take(200).collect();
        return Err(anyhow::anyhow!(
            "model endpoint returned HTTP {} for /models: {snippet}",
            status.as_u16()
        ));
    }
    response
        .json::<Value>()
        .await
        .map_err(|e| anyhow::anyhow!("failed to parse model list from {url}: {e}"))
}

#[cfg(test)]
mod tests;
