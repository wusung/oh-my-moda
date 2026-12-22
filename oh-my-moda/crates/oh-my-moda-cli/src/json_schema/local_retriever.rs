// D-045: `--json-schema` 外部 `$ref` 只允許本機檔案（file://），遠端（http/https 等）一律拒絕、
// 不發出任何連線（對齊 Claude Code：ajv 預設不抓遠端 schema；也避免繞過 SA-261 的 TLS 政策）。

use jsonschema::{Retrieve, Uri};
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// 只讀本機檔案的 retriever；遇到遠端 URI 記下第一個被拒的 URL 供上層回報。
#[derive(Clone, Default)]
pub(super) struct LocalOnlyRetriever {
    rejected: Arc<Mutex<Option<String>>>,
}

impl LocalOnlyRetriever {
    /// 第一個被拒絕的遠端 `$ref` URL（若有）。
    pub(super) fn rejected_url(&self) -> Option<String> {
        self.rejected.lock().ok().and_then(|g| g.clone())
    }
}

impl Retrieve for LocalOnlyRetriever {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        if uri.scheme().as_str() == "file" {
            let text = std::fs::read(uri.path().as_str())?;
            return Ok(serde_json::from_slice(&text)?);
        }
        if let Ok(mut g) = self.rejected.lock() {
            g.get_or_insert_with(|| uri.as_str().to_string());
        }
        Err(format!("remote $ref not allowed: {}", uri.as_str()).into())
    }
}
