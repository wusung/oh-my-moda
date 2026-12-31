//! OpenAI 的 token、撤銷與 JWKS 端點（REQ-324）。
//!
//! 網址固定，不讀環境變數或設定。錯誤訊息只放狀態碼與錯誤代碼，不放回覆內容（可能含 token）。

use super::accounts::Tokens;
use oh_my_moda_model::tls;
use reqwest::RequestBuilder;
use serde_json::Value;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(30);
/// 回覆沒有寫有效期限時採用；官方說明 access token 的有效期是一小時。
const DEFAULT_EXPIRES_IN: i64 = 3600;
const MAX_CODE_LEN: usize = 64;

/// 端點網址與重試間隔。
#[derive(Clone, Debug)]
pub struct Endpoints {
    pub(super) token: String,
    pub(super) revoke: String,
    pub(super) jwks: String,
    pub(super) retry_delay: Duration,
}

impl Endpoints {
    pub fn official() -> Self {
        Self {
            token: "https://auth.openai.com/api/accounts/oauth/token".to_string(),
            revoke: "https://auth.openai.com/api/accounts/oauth/revoke".to_string(),
            jwks: "https://auth.openai.com/.well-known/jwks.json".to_string(),
            retry_delay: Duration::from_millis(500),
        }
    }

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

/// 端點回覆；內容不是 JSON 時為 `Null`。可能含 token，因此不實作 `Debug`。
pub(super) struct Reply {
    pub status: u16,
    pub body: Value,
}

/// 送出表單。`Err` 是連線失敗的說明。
pub(super) async fn post_form(url: &str, form: &[(&str, &str)]) -> Result<Reply, String> {
    send(client()?.post(url).form(form)).await
}

pub(super) async fn get(url: &str) -> Result<Reply, String> {
    send(client()?.get(url)).await
}

/// 不跟隨轉址：表單含授權碼與 token，不可送到其他主機。
fn client() -> Result<reqwest::Client, String> {
    let builder = tls::client_builder().redirect(reqwest::redirect::Policy::none()).timeout(TIMEOUT);
    builder.build().map_err(|e| tls::describe_error(&e))
}

async fn send(request: RequestBuilder) -> Result<Reply, String> {
    let response = request.send().await.map_err(|e| tls::describe_error(&e))?;
    let status = response.status().as_u16();
    // 內容沒收完是連線問題，不可當成「回覆不是 JSON」。
    let bytes = response.bytes().await.map_err(|e| tls::describe_error(&e))?;
    Ok(Reply { status, body: serde_json::from_slice(&bytes).unwrap_or(Value::Null) })
}

impl Reply {
    /// 錯誤代碼；過長或含其他字元時不採用，因為會顯示在畫面上。
    pub(super) fn error_code(&self) -> Option<String> {
        let error = self.body.get("error")?;
        let code = error.as_str().or_else(|| error.get("code")?.as_str())?;
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-');
        ((1..=MAX_CODE_LEN).contains(&code.len()) && code.chars().all(plain)).then(|| code.to_string())
    }

    /// 回覆中的 token。`previous` 是更新前的 token：沒有回傳的欄位沿用它；
    /// 首次換取時為 `None`，三個 token 缺一不可。
    pub(super) fn tokens(&self, previous: Option<&Tokens>, now: i64) -> Option<Tokens> {
        let text = |key: &str| self.body.get(key).and_then(Value::as_str).filter(|v| !v.is_empty()).map(str::to_string);
        let expires_in = self.body.get("expires_in").and_then(Value::as_i64).filter(|v| *v > 0);
        let expires_at = now.saturating_add(expires_in.unwrap_or(DEFAULT_EXPIRES_IN));
        Some(Tokens {
            access_token: text("access_token")?,
            refresh_token: text("refresh_token").or_else(|| previous.map(|p| p.refresh_token.clone()))?,
            // 更新的回覆沒有 nonce，不能完整驗證，一律沿用登入時驗證過的。
            id_token: previous.map_or_else(|| text("id_token"), |p| Some(p.id_token.clone()))?,
            scopes: match (text("scope"), previous) {
                (Some(scope), _) => scope.split_whitespace().map(str::to_string).collect(),
                (None, Some(previous)) => previous.scopes.clone(),
                (None, None) => Vec::new(),
            },
            expires_at,
            // 不可晚於到期時間，否則時鐘不準時永遠不能更新。
            earliest_refresh_at: self.body.get("earliest_refresh_at").and_then(unix_time).map(|t| t.min(expires_at)),
        })
    }
}

/// 官方沒有寫明格式：接受 Unix 秒與 RFC 3339。
fn unix_time(value: &Value) -> Option<i64> {
    match value {
        Value::Number(seconds) => seconds.as_i64(),
        Value::String(text) => Some(chrono::DateTime::parse_from_rfc3339(text).ok()?.timestamp()),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
