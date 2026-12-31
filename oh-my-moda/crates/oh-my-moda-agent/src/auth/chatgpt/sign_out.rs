//! ChatGPT 撤銷 token（REQ-324 FR-324-15）。
//!
//! POST 撤銷端點，表單 token=refresh_token&token_type_hint=refresh_token&client_id。
//! 不論成功與否都清除本機 token、保留帳號與 host_id。在 `tokio::spawn` 中呼叫。

use crate::auth::chatgpt::accounts::{Account, Store};
use crate::auth::chatgpt::endpoints::{post_form, Endpoints};
use crate::auth::chatgpt::RESOURCE;
use std::fmt;
use std::time::Duration;

const MAX_RETRIES: u32 = 3;

/// 撤銷結果。
pub enum SignOut {
    /// 伺服器確認撤銷（2xx）。
    Revoked,
    /// 伺服器未確認（非 2xx、非重試錯誤），本機 token 已清除。
    Unconfirmed,
    /// 本機沒有使用中的帳號或沒有權杖，無需撤銷。
    AlreadySignedOut,
}

/// 撤銷使用中的 refresh_token。在 `tokio::spawn` 中呼叫。
pub async fn sign_out(store: &Store, endpoints: &Endpoints) -> SignOut {
    let saved = match store.load() {
        Ok(s) => s,
        Err(_) => return SignOut::AlreadySignedOut,
    };
    let Some(active) = saved.active() else {
        return SignOut::AlreadySignedOut;
    };
    let Some(tokens) = &active.tokens else {
        return SignOut::AlreadySignedOut;
    };

    let client_id = &active.client_id;
    let subject = &active.subject;
    let refresh_token = &tokens.refresh_token;

    let form = [
        ("token", refresh_token.as_str()),
        ("token_type_hint", "refresh_token"),
        ("client_id", client_id.as_str()),
    ];

    let mut delay = endpoints.retry_delay;
    let mut status: Option<u16> = None;
    for attempt in 0..MAX_RETRIES {
        match post_form(&endpoints.revoke, &form).await {
            Ok(reply) => {
                status = Some(reply.status);
                if reply.status == 200 {
                    clear(store, client_id, subject);
                    return SignOut::Revoked;
                }
                // 非 2xx 且非 5xx：不重試。
                if reply.status < 500 {
                    clear(store, client_id, subject);
                    return SignOut::Unconfirmed;
                }
                // 5xx：重試。
            }
            Err(_) => {
                // 連線錯誤：重試。
            }
        }
        if attempt < MAX_RETRIES - 1 {
            tokio::time::sleep(delay).await;
            delay *= 2;
        }
    }

    // 所有重試用盡：清除本機 token，回傳 Unconfirmed。
    clear(store, client_id, subject);
    SignOut::Unconfirmed
}

/// 清除本機 token，保留帳號與 host_id。
fn clear(store: &Store, client_id: &str, subject: &str) {
    if let Err(e) = store.update(|saved| {
        saved.clear_tokens(client_id, subject);
        Ok(())
    }) {
        // 儲存失敗時不阻塞撤銷流程，靜默忽略。
        let _ = e;
    }
}

impl fmt::Display for SignOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignOut::Revoked => write!(f, "ChatGPT 權杖已撤銷。"),
            SignOut::Unconfirmed => write!(f, "已清除本機 ChatGPT 權杖，伺服器未確認撤銷。"),
            SignOut::AlreadySignedOut => write!(f, "尚未登入，無需撤銷。"),
        }
    }
}

impl fmt::Debug for SignOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignOut::Revoked => write!(f, "SignOut::Revoked"),
            SignOut::Unconfirmed => write!(f, "SignOut::Unconfirmed"),
            SignOut::AlreadySignedOut => write!(f, "SignOut::AlreadySignedOut"),
        }
    }
}

#[cfg(test)]
mod tests;

