use crate::tool::Tool;
use async_trait::async_trait;
use oh_my_moda_config::permission_rules::web_fetch::host_of;
use reqwest::header::LOCATION;
use reqwest::redirect::Policy;
use reqwest::Url;
use serde_json::{json, Value};
use std::any::Any;

#[cfg(test)]
mod tests;

/// 同一主機內最多跟隨的重新導向次數。
const MAX_SAME_HOST_REDIRECTS: usize = 10;

/// A tool for downloading content from a URL.
pub struct WebFetchTool;

impl WebFetchTool {
    pub fn new() -> Self {
        Self
    }
}

/// 重新導向的處理（SA-355 c-2a）：只跟隨同一主機；換主機時不連線，回傳目標網址，
/// 由模型以該網址重新呼叫，讓它再經過權限判斷（否則存下的主機規則會連到任何地方）。
enum Step {
    Done(String),
    Redirect(String),
}

async fn fetch_once(client: &reqwest::Client, url: &str) -> Result<Step, anyhow::Error> {
    let response = client
        .get(url)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(oh_my_moda_model::tls::request_error)?;
    if response.status().is_redirection() {
        let location = response
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| anyhow::anyhow!("redirect without a usable Location header"))?;
        let next = Url::parse(url)?.join(location)?;
        return Ok(Step::Redirect(next.to_string()));
    }
    if !response.status().is_success() {
        return Err(anyhow::anyhow!("HTTP request failed with status: {}", response.status()));
    }
    Ok(Step::Done(response.text().await?))
}

#[async_trait]
impl Tool for WebFetchTool {
    fn name(&self) -> String {
        "webfetch".to_string()
    }

    fn description(&self) -> String {
        "Download content from a URL. Prefer over bash curl/wget for web requests. Pages that need a login will fail; use gh for GitHub content. A redirect to another host is returned to you instead of being followed.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "The URL to fetch content from"
                }
            },
            "required": ["url"]
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        let url = args.get("url")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'url' argument"))?;
        let client = oh_my_moda_model::tls::client_builder().redirect(Policy::none()).build()?;
        let mut current = url.to_string();
        for _ in 0..=MAX_SAME_HOST_REDIRECTS {
            match fetch_once(&client, &current).await? {
                Step::Done(content) => return Ok(json!({ "content": content })),
                Step::Redirect(next) => {
                    if host_of(&next) != host_of(&current) {
                        return Ok(json!({
                            "redirect": next,
                            "message": "The URL redirected to a different host, which was not fetched. Call webfetch again with the redirect URL if it is needed."
                        }));
                    }
                    current = next;
                }
            }
        }
        Err(anyhow::anyhow!("too many redirects on the same host"))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
