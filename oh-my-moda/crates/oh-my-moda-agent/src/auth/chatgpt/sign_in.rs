//! 以授權碼換取 token、驗證身分並保存帳號（REQ-324 FR-324-09、10）。

use super::accounts::{Account, Store};
use super::authorize::Grant;
use super::endpoints::{get, post_form, Endpoints, Reply};
use super::id_token::{verify, Expected, IdTokenError};
use super::{PLAN_SCOPE, RESOURCE};
use std::fmt;

/// 換取 token 需要的資料。
pub struct Exchange<'a> {
    pub grant: &'a Grant,
    pub verifier: &'a str,
    pub redirect_uri: &'a str,
    pub nonce: &'a str,
    /// 再次登入時所選帳號的 subject；首次或新增帳號為 `None`。
    pub subject: Option<&'a str>,
}

#[derive(Debug)]
pub enum SignInError {
    Unreachable(String),
    Rejected { status: u16, code: Option<String> },
    InvalidResponse,
    IdToken(IdTokenError),
    DifferentAccount,
    NoPlan,
    Storage(String),
}

/// 成功時保存帳號、設為使用中並回傳。失敗時已保存的內容不變；
/// 例外是 `NoPlan`：記住新的身分，下次登入才能沿用同一個 client ID。
pub async fn complete(store: &Store, endpoints: &Endpoints, exchange: &Exchange<'_>, now: i64) -> Result<Account, SignInError> {
    let client_id = exchange.grant.client_id.as_str();
    let form = [
        ("grant_type", "authorization_code"),
        ("client_id", client_id),
        ("code", &exchange.grant.code),
        ("code_verifier", exchange.verifier),
        ("redirect_uri", exchange.redirect_uri),
        ("resource", RESOURCE),
    ];
    let reply = accepted(post_form(&endpoints.token, &form).await)?;
    let tokens = reply.tokens(None, now).ok_or(SignInError::InvalidResponse)?;
    let jwks = accepted(get(&endpoints.jwks).await)?;
    let expected = Expected { client_id, nonce: exchange.nonce, now };
    let identity = verify(&tokens.id_token, &jwks.body, &expected).map_err(SignInError::IdToken)?;
    if exchange.subject.is_some_and(|subject| subject != identity.subject) {
        return Err(SignInError::DifferentAccount);
    }
    let has_plan = tokens.scopes.iter().any(|scope| scope == PLAN_SCOPE);
    let account = Account {
        client_id: client_id.to_string(),
        subject: identity.subject,
        email: identity.email,
        tokens: has_plan.then_some(tokens),
    };
    let saved = account.clone();
    let stored = store.update(|all| {
        if has_plan { all.sign_in(saved) } else { all.remember(saved) }
        Ok(())
    });
    stored.map_err(|e| SignInError::Storage(format!("{e:#}")))?;
    if has_plan { Ok(account) } else { Err(SignInError::NoPlan) }
}

fn accepted(reply: Result<Reply, String>) -> Result<Reply, SignInError> {
    let reply = reply.map_err(SignInError::Unreachable)?;
    if reply.status == 200 { Ok(reply) } else { Err(SignInError::Rejected { status: reply.status, code: reply.error_code() }) }
}

impl fmt::Display for SignInError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreachable(why) => write!(f, "無法連線到 OpenAI：{why}"),
            Self::Rejected { status, code: Some(code) } => write!(f, "OpenAI 拒絕登入（HTTP {status}，{code}）。"),
            Self::Rejected { status, code: None } => write!(f, "OpenAI 拒絕登入（HTTP {status}）。"),
            Self::InvalidResponse => write!(f, "OpenAI 的回覆缺少必要的 token。"),
            Self::IdToken(why) => write!(f, "無法確認登入的身分：{why}。"),
            Self::DifferentAccount => write!(f, "登入的帳號與所選的帳號不同。"),
            Self::NoPlan => write!(f, "這次登入沒有同意使用 ChatGPT 訂閱額度。可以重新登入並同意，或改用 API key。"),
            Self::Storage(why) => write!(f, "無法保存 ChatGPT 帳號：{why}"),
        }
    }
}

#[cfg(test)]
mod tests;
