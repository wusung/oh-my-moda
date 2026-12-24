use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;

/// A tool for downloading content from a URL.
pub struct WebFetchTool;

impl WebFetchTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for WebFetchTool {
    fn name(&self) -> String {
        "webfetch".to_string()
    }

    fn description(&self) -> String {
        "Download content from a URL. Prefer over bash curl/wget for web requests.".to_string()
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

        let client = oh_my_moda_model::tls::client();
        let response = client.get(url)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            .map_err(oh_my_moda_model::tls::request_error)?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("HTTP request failed with status: {}", response.status()));
        }

        let content = response.text().await?;
        Ok(json!({ "content": content }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}