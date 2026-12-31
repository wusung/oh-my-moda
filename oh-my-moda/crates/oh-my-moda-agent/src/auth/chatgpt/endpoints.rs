//! ChatGPT 權杖端點與 HTTP 用戶端（REQ-324 FR-324-15、FR-324-16）。
//!
//! 端點網址為常數（官方固定，不讀環境變數或設定）。錯誤訊息只放狀態碼與
//! 解析出的錯誤代碼，不放回覆內容（可能含 token）。

use oh_my_moda_model::tls;
use reqwest::redirect;
use serde_json::Value;
use std::fmt;
use std::time::Duration;

/// 官方權杖端點（固定）。
pub const TOKEN_URL: &str = "https://auth.openai.com/api/accounts/oauth/token";
/// 官方撤銷端點（固定）。
pub const REVOKE_URL: &str = "https://auth.openai.com/api/accounts/oauth/revoke";
/// 官方 JWKS 端點（固定）。
pub const JWKS_URL: &str = "https://auth.openai.com/.well-known/jwks.json";

/// 端點網址與 HTTP 用戶端設定。
#[derive(Clone, Debug)]
pub struct Endpoints {
    pub token: String,
    pub revoke: String,
    pub jwks: String,
    pub retry_delay: Duration,
}

impl Endpoints {
    /// 正式環境網址，retry_delay 500ms。
    pub fn official() -> Self {
        Self {
            token: TOKEN_URL.to_string(),
            revoke: REVOKE_URL.to_string(),
            jwks: JWKS_URL.to_string(),
            retry_delay: Duration::from_millis(500),
        }
    }

    /// 測試用：`{base}/token`、`{base}/revoke`、`{base}/jwks`，retry_delay 10ms。
    #[cfg(test)]
    pub(super) fn at(base: &str) -> Self {
        Self {
            token: format!("{base}/token"),
            revoke: format!("{base}/revoke"),
            jwks: format!("{base}/jwks"),
            retry_delay: Duration::from_millis(10),
        }
    }
}

/// 端點回覆：HTTP 狀態與 JSON 內容（不是 JSON 時為 Null）。
#[derive(Clone)]
pub(super) struct Reply {
    pub status: u16,
    pub body: Value,
}

/// POST 表單（`application/x-www-form-urlencoded`），不跟隨重新導向。
pub(super) async fn post_form(url: &str, form: &[(&str, &str)]) -> Result<Reply, String> {
    let client = tls::client_builder()
        .redirect(redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| tls::describe_error(&e))?;
    let res = client
        .post(url)
        .form(form)
        .send()
        .await
        .map_err(|e| tls::describe_error(&e))?;
    let status = res.status().as_u16();
    let body = res.json::<Value>().await.unwrap_or(Value::Null);
    Ok(Reply { status, body })
}

/// GET，不跟隨重新導向。
pub(super) async fn get(url: &str) -> Result<Reply, String> {
    let client = tls::client_builder()
        .redirect(redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| tls::describe_error(&e))?;
    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| tls::describe_error(&e))?;
    let status = res.status().as_u16();
    let body = res.json::<Value>().await.unwrap_or(Value::Null);
    Ok(Reply { status, body })
}

const MAX_CODE_LEN: usize = 64;

impl Reply {
    /// 讀 `body["error"]`（字串）或 `body["error"]["code"]`（字串）。只接受
    /// 1～64 個 `A-Za-z0-9_.-` 字元，其他一律回 `None`。
    pub(super) fn error_code(&self) -> Option<String> {
        let raw = self.body.get("error").and_then(|v| {
            if v.is_string() {
                v.as_str().map(|s| s.to_string())
            } else {
                v.get("code").and_then(Value::as_str).map(|s| s.to_string())
            }
        });
        let Some(s) = raw.filter(|s| !s.is_empty() && s.len() <= MAX_CODE_LEN) else {
            return None;
        };
        if s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')) {
            Some(s)
        } else {
            None
        }
    }
}

impl fmt::Debug for Reply {
    // 內容可能含 token，不實作 Debug。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reply").field("status", &self.status).field("body", &"<secret>").finish()
    }
}
