use crate::tool::Tool;
use async_trait::async_trait;
use oh_my_moda_config::permission_rules::{evaluate_rules, RuleDecision};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::tls::{client_builder, request_error};
use reqwest::redirect::Policy;
use reqwest::Url;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use std::time::Duration;

#[cfg(test)]
mod tests;

/// 預設 body 上限（10 MB），超過則截斷並標註（FR-193-02）。
const DEFAULT_BODY_LIMIT: u64 = 10 * 1024 * 1024;
/// 重新導向上限（FR-193-02）。
const MAX_REDIRECTS: usize = 5;
/// 預設逾時 30 秒（FR-193-05，保留現行）。
const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// `User-Agent` 請求標頭（FR-193-03，對標 Claude Code 以 `Claude-User` 開頭）。
const USER_AGENT: &str = concat!("Claude-User/", env!("CARGO_PKG_VERSION"));

/// 抓取結果（FR-193-07）。
struct FetchResult {
    url: String,
    final_url: String,
    status: u16,
    content_type: Option<String>,
    bytes: u64,
    text: String,
}

/// 抓取逐步結果：成功回傳內容，或因換主機而中斷並回傳 redirect URL（SA-355 c-2a）。
enum FetchStep {
    Done(FetchResult),
    Redirect(String),
}

/// `WebFetch` 工具：直接模式讀頁（FR-193-01(b)）。
///
/// 不做 subagent（FR-193-06 後續 PR），由主模型直接 fetch 並回傳答案。
pub struct WebFetchTool {
    settings: Option<Arc<Settings>>,
    body_limit: u64,
    timeout_secs: u64,
}

impl Default for WebFetchTool {
    fn default() -> Self {
        Self::new()
    }
}

impl WebFetchTool {
    pub fn new() -> Self {
        Self {
            settings: None,
            body_limit: DEFAULT_BODY_LIMIT,
            timeout_secs: DEFAULT_TIMEOUT_SECS,
        }
    }

    pub fn with_settings(settings: Arc<Settings>) -> Self {
        Self {
            settings: Some(settings),
            body_limit: DEFAULT_BODY_LIMIT,
            timeout_secs: DEFAULT_TIMEOUT_SECS,
        }
    }

    /// CLAUDE_CODE_DISABLE_WEB_FETCH=1 完全停用（FR-193-04，AC-193-03）。
    fn is_disabled() -> bool {
        std::env::var("CLAUDE_CODE_DISABLE_WEB_FETCH").is_ok_and(|v| v == "1")
    }

    /// 輸入驗證：僅 http/https、無 userinfo、有主機（FR-193-02，AC-193-04）。
    fn validate_url(url: &str) -> Result<Url, anyhow::Error> {
        let parsed = Url::parse(url).map_err(|_| anyhow::anyhow!("invalid URL: {url}"))?;
        let scheme = parsed.scheme();
        if scheme != "http" && scheme != "https" {
            return Err(anyhow::anyhow!("only http and https URLs are allowed, got {scheme}"));
        }
        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(anyhow::anyhow!("userinfo not allowed in URL: {url}"));
        }
        parsed.host_str().ok_or_else(|| anyhow::anyhow!("URL has no host: {url}"))?;
        Ok(parsed)
    }

    /// 權限規則檢查（deny 優先，發出請求之前，FR-193-04）。
    /// 僅嚴格拒絕命中 deny 的 domain；allow/ask 由外層權限閘門在 invoke 之前決定。
    fn check_domain_deny(settings: &Settings, url: &str) -> Result<(), anyhow::Error> {
        let decision = evaluate_rules(
            &settings.permissions.allow,
            &settings.permissions.ask,
            &settings.permissions.deny,
            "WebFetch",
            Some(url),
        );
        if let RuleDecision::Deny(rule) = decision {
            return Err(anyhow::anyhow!("WebFetch denied by rule: {rule}"));
        }
        Ok(())
    }

    /// 發出單次 GET 並處理重新導向（每個 redirect URL 重新驗證 scheme 與 domain 規則，安全條件）。
    /// 同一主機內最多跟隨 `MAX_REDIRECTS` 次；換主機時回傳 `FetchStep::Redirect`，由呼叫端決定後續（SA-355 c-2a）。
    async fn fetch(&self, client: &reqwest::Client, url: &str) -> Result<FetchStep, anyhow::Error> {
        let mut current = url.to_string();

        for _ in 0..=MAX_REDIRECTS {
            // 每個 redirect URL 重新驗證 scheme 與 host（安全條件）。
            let parsed = Self::validate_url(&current)?;

            // redirect 到的每一個 URL 重新比對 domain deny 規則（安全條件）。
            if let Some(settings) = &self.settings {
                Self::check_domain_deny(settings, &current)?;
            }

            let response = client
                .get(&current)
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .send()
                .await
                .map_err(request_error)?;

            let status = response.status().as_u16();
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());
            let final_url = response.url().to_string();

            if response.status().is_redirection() {
                let location = response
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|v| v.to_str().ok())
                    .ok_or_else(|| anyhow::anyhow!("redirect without a usable Location header"))?;
                let next_url = parsed.join(location)?;
                let next_host = next_url.host_str().unwrap_or("");
                let current_host = parsed.host_str().unwrap_or("");
                if next_host != current_host {
                    // 換主機：不跟隨，回傳 redirect URL 讓模型重新呼叫（並再次經過權限判斷）。
                    return Ok(FetchStep::Redirect(next_url.to_string()));
                }
                current = next_url.to_string();
                continue;
            }

            if !response.status().is_success() {
                return Err(anyhow::anyhow!(
                    "HTTP request failed with status: {status} (final URL: {final_url})"
                ));
            }

            let bytes_limit = self.body_limit as usize;
            let body = response.bytes().await?;
            let bytes = body.len() as u64;
            let truncated = bytes > self.body_limit;
            let body = if truncated {
                body[..bytes_limit].to_vec()
            } else {
                body.to_vec()
            };

            let text = Self::convert_content(&content_type, &body)?;

            return Ok(FetchStep::Done(FetchResult {
                url: url.to_string(),
                final_url,
                status,
                content_type,
                bytes,
                text: if truncated {
                    format!("{text}... [body truncated at {bytes_limit} bytes]")
                } else {
                    text
                },
            }));
        }

        Err(anyhow::anyhow!("too many redirects (limit {MAX_REDIRECTS})"))
    }

    /// 內容協商與 HTML→文字（FR-193-03）。
    /// `text/markdown` 直接採用；`text/html` 轉純文字；二進位內容回錯誤。
    fn convert_content(content_type: &Option<String>, body: &[u8]) -> Result<String, anyhow::Error> {
        let mime = content_type
            .as_deref()
            .unwrap_or("application/octet-stream")
            .split(';')
            .next()
            .unwrap_or("")
            .trim();

        match mime {
            "text/markdown" => Ok(String::from_utf8_lossy(body).to_string()),
            "text/html" | "application/xhtml+xml" => Ok(html_to_text(body)),
            m if m.starts_with("image/") || m.starts_with("audio/") || m.starts_with("video/") => {
                Err(anyhow::anyhow!("binary content not supported: {m}"))
            }
            _ => String::from_utf8(body.to_vec()).map_err(|_| {
                anyhow::anyhow!("binary or unsupported content type: {mime}")
            }),
        }
    }

    /// 將 `prompt` 與頁面文字組合為答案（直接模式，FR-193-01(b)）。
    /// subagent 不可用時由主模型直接讀頁，此處回傳頁面文字作為答案。
    fn make_answer(prompt: &str, text: &str) -> String {
        if prompt.is_empty() {
            text.to_string()
        } else {
            format!("Prompt: {prompt}\n\n{text}")
        }
    }
}

#[async_trait]
impl Tool for WebFetchTool {
    fn name(&self) -> String {
        "webfetch".to_string()
    }

    fn description(&self) -> String {
        "Fetch a URL and return the page text. Input: {url, prompt}. Supports http/https only, follows up to 5 redirects, truncates body at 10 MB, converts HTML to text. WebFetch(domain:…) rules are enforced before the request is sent.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "The URL to fetch content from (http or https only)"
                },
                "prompt": {
                    "type": "string",
                    "description": "Question to answer about the page (ignored in direct mode; page text is returned)"
                }
            },
            "required": ["url"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        if Self::is_disabled() {
            return Err(anyhow::anyhow!(
                "WebFetch is disabled by CLAUDE_CODE_DISABLE_WEB_FETCH=1"
            ));
        }

        let url = args.get("url").and_then(|v| v.as_str()).ok_or_else(|| {
            anyhow::anyhow!("missing or invalid 'url' argument")
        })?;
        let prompt = args.get("prompt").and_then(|v| v.as_str()).unwrap_or("");

        Self::validate_url(url)?;

        // 權限規則檢查（deny 優先，發出請求之前，FR-193-04）。
        if let Some(settings) = &self.settings {
            Self::check_domain_deny(settings, url)?;
        }

        let client = client_builder()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(self.timeout_secs))
            .build()?;

        match self.fetch(&client, url).await? {
            FetchStep::Done(result) => {
                // 日誌不得含 query 字串與憑證（安全條件）：僅紀錄主機與路徑。
                let log_url = Url::parse(&result.final_url)
                    .ok()
                    .and_then(|u| u.host_str().map(|h| format!("{h}{}", u.path())))
                    .unwrap_or_else(|| result.final_url.clone());
                tracing::debug!(
                    target: "ommd::tool::webfetch",
                    url = %log_url,
                    status = result.status,
                    bytes = result.bytes,
                    "webfetch direct fetch completed"
                );

                Ok(json!({
                    "url": result.url,
                    "final_url": result.final_url,
                    "status": result.status,
                    "bytes": result.bytes,
                    "content_type": result.content_type,
                    "via": "direct",
                    "text": result.text,
                    "answer": Self::make_answer(prompt, &result.text),
                }))
            }
            FetchStep::Redirect(next_url) => Ok(json!({
                "redirect": next_url,
                "message": "The URL redirected to a different host, which was not fetched. Call webfetch again with the redirect URL if it is needed.",
            })),
        }
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

/// 純文字 HTML→文字轉換（不新增依賴，NFR-193-03）。
/// 移除 `<script>`/`<style>` 區塊與所有標籤，壓縮空白。
fn html_to_text(body: &[u8]) -> String {
    let html = String::from_utf8_lossy(body);
    let s = remove_tag_block(&html, "script");
    let s = remove_tag_block(&s, "style");

    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        if c == '<' {
            in_tag = true;
        } else if c == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(c);
        }
    }

    out.split_whitespace().collect::<Vec<&str>>().join(" ").trim().to_string()
}

/// 移除 `<tag ...>...</tag>` 區塊（不區分大小寫）。
fn remove_tag_block(html: &str, tag: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let html_bytes = html.as_bytes();
    let mut out = String::new();
    let mut search_from = 0;

    while search_from < html.len() {
        let rest = &lower[search_from..];
        match rest.find(&open) {
            Some(pos) => {
                let abs = search_from + pos;
                // 確認 `<tag` 後面是標籤邊界（空白、> 或 /），避免誤匹配 `<scripted>`
                let after_idx = abs + open.len();
                let boundary = after_idx >= html.len()
                    || html_bytes[after_idx] == b'>'
                    || html_bytes[after_idx] == b' '
                    || html_bytes[after_idx] == b'/'
                    || html_bytes[after_idx] == b'\t'
                    || html_bytes[after_idx] == b'\n';
                if boundary {
                    out.push_str(&html[search_from..abs]);
                    if let Some(end_pos) = lower[abs..].find(&close) {
                        search_from = abs + end_pos + close.len();
                    } else {
                        search_from = html.len();
                    }
                    continue;
                }
            }
            None => {}
        }
        out.push_str(&html[search_from..]);
        break;
    }
    out
}
