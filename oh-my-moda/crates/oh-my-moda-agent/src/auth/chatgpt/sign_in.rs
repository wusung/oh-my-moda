//! 授權碼換取 token、驗證身分、保存帳號（REQ-324 FR-324-09、FR-324-10）。
//!
//! 任何一步失敗就結束，已保存的內容逐位元不變（NoPlan 例外：只附加
//! tokens: None 的帳號，不動使用中的帳號）。

use crate::auth::chatgpt::accounts::{Account, Store, Tokens};
use crate::auth::chatgpt::authorize::Grant;
use crate::auth::chatgpt::id_token::{verify, Expected, IdTokenError};
use crate::auth::chatgpt::{PLAN_SCOPE, RESOURCE};
use crate::auth::chatgpt::endpoints::{get, post_form, Endpoints};
use serde_json::Value;
use std::fmt;

/// 換取 token 需要的資料。
pub struct Exchange<'a> {
    pub grant: &'a Grant,
    pub verifier: &'a str,
    pub redirect_uri: &'a str,
    pub nonce: &'a str,
    /// 再次登入時所選帳號的 subject；首次或新增帳號為 None。
    pub subject: Option<&'a str>,
}

pub enum SignInError {
    Unreachable(String),
    Rejected { status: u16, code: Option<String> },
    InvalidResponse,
    IdToken(IdTokenError),
    DifferentAccount,
    NoPlan,
    Storage(String),
}

/// 成功時保存帳號、設為使用中並回傳。
pub async fn complete(
    store: &Store,
    endpoints: &Endpoints,
    exchange: &Exchange<'_>,
    now: i64,
) -> Result<Account, SignInError> {
    // 1. POST token 端點，解析權杖與參數。
    let (access_token, refresh_token, id_token, scopes, expires_at, earliest_refresh_at) =
        exchange_token(endpoints, exchange, now).await?;

    // 2. GET JWKS，狀態不是 200 → Rejected。
    let jwks_reply = get(&endpoints.jwks).await.map_err(|e| SignInError::Unreachable(e))?;
    if jwks_reply.status != 200 {
        return Err(SignInError::Rejected { status: jwks_reply.status, code: jwks_reply.error_code() });
    }

    // 3. 以 verify 檢查 ID token，失敗 → IdToken。
    let identity = verify(
        &id_token,
        &jwks_reply.body,
        &Expected { client_id: &exchange.grant.client_id, nonce: exchange.nonce, now },
    )
    .map_err(SignInError::IdToken)?;

    // 4. exchange.subject 有值且與驗證後的 subject 不同 → DifferentAccount。
    if let Some(subject) = exchange.subject {
        if subject != identity.subject {
            return Err(SignInError::DifferentAccount);
        }
    }

    // 5. 建構帳號，scope 不含 PLAN_SCOPE → NoPlan。
    let account = Account {
        client_id: exchange.grant.client_id.clone(),
        subject: identity.subject.clone(),
        email: identity.email,
        tokens: Some(Tokens {
            access_token,
            refresh_token,
            id_token,
            scopes,
            expires_at,
            earliest_refresh_at,
        }),
    };
    let has_plan = account.tokens.as_ref().expect("tokens").scopes.iter().any(|s| s == PLAN_SCOPE);

    if !has_plan {
        store
            .update(|saved| {
                saved.remember(Account {
                    client_id: account.client_id.clone(),
                    subject: account.subject.clone(),
                    email: account.email.clone(),
                    tokens: None,
                });
                Ok(())
            })
            .map_err(|e| SignInError::Storage(e.to_string()))?;
        return Err(SignInError::NoPlan);
    }

    // 6. sign_in：保存帳號、設為使用中。
    store
        .update(|saved| {
            saved.sign_in(account.clone());
            Ok(())
        })
        .map_err(|e| SignInError::Storage(e.to_string()))?;
    Ok(account)
}

/// POST token 端點並解析回覆，回傳 (access_token, refresh_token, id_token, scopes, expires_at, earliest_refresh_at)。
async fn exchange_token(
    endpoints: &Endpoints,
    exchange: &Exchange<'_>,
    now: i64,
) -> Result<(String, String, String, Vec<String>, i64, Option<i64>), SignInError> {
    // 表單剛好 6 個欄位。
    let form = [
        ("grant_type", "authorization_code"),
        ("client_id", &exchange.grant.client_id),
        ("code", &exchange.grant.code),
        ("code_verifier", exchange.verifier),
        ("redirect_uri", exchange.redirect_uri),
        ("resource", RESOURCE),
    ];
    let reply = post_form(&endpoints.token, &form).await.map_err(|e| SignInError::Unreachable(e))?;

    // 狀態不是 200 → Rejected。
    if reply.status != 200 {
        return Err(SignInError::Rejected { status: reply.status, code: reply.error_code() });
    }
    let access_token = reply.body.get("access_token").and_then(Value::as_str).unwrap_or("");
    let refresh_token = reply.body.get("refresh_token").and_then(Value::as_str).unwrap_or("");
    let id_token = reply.body.get("id_token").and_then(Value::as_str).unwrap_or("");
    // 三個 token 任何一個缺少或空字串 → InvalidResponse。
    if access_token.is_empty() || refresh_token.is_empty() || id_token.is_empty() {
        return Err(SignInError::InvalidResponse);
    }

    // scope、expires_in、earliest_refresh_at。
    let scopes: Vec<String> = reply
        .body
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("")
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();
    let expires_in = reply
        .body
        .get("expires_in")
        .and_then(Value::as_i64)
        .filter(|&v| v > 0)
        .unwrap_or(3600);
    let expires_at = now + expires_in;
    let earliest_refresh_at = earliest_refresh_at(
        reply.body.get("earliest_refresh_at"),
        expires_at,
    );

    Ok((access_token.to_string(), refresh_token.to_string(), id_token.to_string(), scopes, expires_at, earliest_refresh_at))
}

/// 解析 `earliest_refresh_at`：整數當 Unix 秒；字串以 RFC 3339 解析；其他為 None。
/// 保存前取 min(值, expires_at)。
fn earliest_refresh_at(raw: Option<&Value>, expires_at: i64) -> Option<i64> {
    let value = match raw {
        Some(Value::Number(n)) => n.as_i64()?,
        Some(Value::String(s)) => chrono::DateTime::parse_from_rfc3339(s).ok()?.timestamp(),
        _ => return None,
    };
    Some(value.min(expires_at))
}

impl fmt::Display for SignInError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignInError::Unreachable(e) => write!(f, "無法連線到 OpenAI：{e}"),
            SignInError::Rejected { status, code } => match code {
                Some(code) => write!(f, "OpenAI 拒絕（HTTP {status}，代碼 {code}）"),
                None => write!(f, "OpenAI 拒絕（HTTP {status}）"),
            },
            SignInError::InvalidResponse => write!(f, "OpenAI 回覆缺少權杖欄位。"),
            SignInError::IdToken(err) => write!(f, "ID token 驗證失敗：{err}"),
            SignInError::DifferentAccount => write!(f, "登入的帳號與所選帳號不相符。"),
            SignInError::NoPlan => {
                write!(f, "這次登入沒有同意使用 ChatGPT 訂閱額度。可以重新登入並同意，或改用 API key。")
            }
            SignInError::Storage(e) => write!(f, "儲存帳號失敗：{e}"),
        }
    }
}
