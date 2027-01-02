//! D-060 Redo：從模型清單（`GET {endpoint}/v1/models`）取各模型的輸出上限與 context。
//!
//! - 程序內每個 models 端點只抓一次並快取（anthropic 與 moda 共用；不帶 `--model` 也抓）。
//! - 逾時 5 秒；連線失敗、非 2xx、格式不符都當作「清單沒有上限」。
//! - 欄位優先序：輸出上限 `max_output_tokens` > `max_tokens`；context `context_window` > `max_input_tokens`。
//! - 既有 `AnthropicModel::list_models() -> Vec<String>` 不變，本模組另走一條路。

use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::OnceCell;

/// 抓模型清單的逾時（含連線、標頭與 body）。
pub const FETCH_TIMEOUT: Duration = Duration::from_secs(5);

/// 模型清單上某個模型的上限；`None` 表示清單沒有該欄位（或沒有該模型）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModelLimits {
    pub max_output_tokens: Option<u32>,
    pub context_window: Option<u32>,
}

/// models 端點：base 已以 `/v1` 結尾時接 `/models`，否則接 `/v1/models`。
pub fn models_url(endpoint: &str) -> String {
    let base = endpoint.trim_end_matches('/');
    if base.ends_with("/v1") {
        format!("{}/models", base)
    } else {
        format!("{}/v1/models", base)
    }
}

/// 從模型清單 JSON（`{"data":[{"id":..}, ..]}`）取 `model` 的上限；找不到時全部為 `None`。
pub fn parse_limits(list: &Value, model: &str) -> ModelLimits {
    let entry = list
        .get("data")
        .and_then(Value::as_array)
        .and_then(|items| {
            items
                .iter()
                .find(|m| m.get("id").and_then(Value::as_str) == Some(model))
        });
    match entry {
        Some(entry) => ModelLimits {
            max_output_tokens: first_positive(entry, &["max_output_tokens", "max_tokens"]),
            context_window: first_positive(entry, &["context_window", "max_input_tokens"]),
        },
        None => ModelLimits::default(),
    }
}

/// 依序取第一個 ≥1 的整數欄位（超過 u32 範圍時夾到 `u32::MAX`）。
fn first_positive(entry: &Value, keys: &[&str]) -> Option<u32> {
    keys.iter().find_map(|key| {
        let n = entry.get(*key)?.as_u64().filter(|&n| n >= 1)?;
        Some(u32::try_from(n).unwrap_or(u32::MAX))
    })
}

type ListCell = Arc<OnceCell<Option<Value>>>;

fn cache() -> &'static Mutex<HashMap<String, ListCell>> {
    static CACHE: OnceLock<Mutex<HashMap<String, ListCell>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// 取 `model` 在 `endpoint` 模型清單上的上限；同一 models 端點在程序內只抓一次。
pub async fn limits_for(
    client: &Client,
    endpoint: &str,
    api_key: Option<&str>,
    model: &str,
) -> ModelLimits {
    let url = models_url(endpoint);
    let cell = cache()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(url.clone())
        .or_default()
        .clone();
    let list = cell
        .get_or_init(|| async {
            tokio::time::timeout(FETCH_TIMEOUT, fetch_list(client, &url, api_key))
                .await
                .ok()
                .flatten()
        })
        .await;
    list.as_ref()
        .map(|list| parse_limits(list, model))
        .unwrap_or_default()
}

/// 同步讀取已快取的模型上限；不發任何網路請求，未快取（或端點未抓過）時全部為 `None`。
/// 供同步路徑（statusLine snapshot）使用，保持非阻塞；快取由 [`limits_for`] 非同步填入。
pub fn cached_limits(endpoint: &str, model: &str) -> ModelLimits {
    let url = models_url(endpoint);
    let guard = cache().lock().unwrap_or_else(|e| e.into_inner());
    let list = guard
        .get(&url)
        .and_then(|cell| cell.get())
        .and_then(|cached| cached.as_ref());
    list.map(|list| parse_limits(list, model)).unwrap_or_default()
}

/// 抓一次模型清單；同時帶 anthropic（`x-api-key`）與 OpenAI 相容（Bearer）認證標頭。
/// `client` 須來自 [`crate::tls::model_client_builder`]（D-115：不跟隨跨主機重新導向）。
async fn fetch_list(client: &Client, url: &str, api_key: Option<&str>) -> Option<Value> {
    let mut request = client.get(url).header("anthropic-version", "2023-06-01");
    if let Some(key) = api_key {
        request = request.header("x-api-key", key).bearer_auth(key);
    }
    let response = crate::custom_headers::apply(request).ok()?.send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    serde_json::from_slice(&crate::bounded::body(response).await.ok()?.ok()?).ok()
}

#[cfg(test)]
mod tests;
