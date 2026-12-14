use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use reqwest::Client;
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
    fn name(&self) -> &'static str {
        "webfetch"
    }

    fn description(&self) -> &'static str {
        "Download content from a URL. Prefer over bash curl/wget for web requests."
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

        let client = Client::new();
        let response = client.get(url)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await?;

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