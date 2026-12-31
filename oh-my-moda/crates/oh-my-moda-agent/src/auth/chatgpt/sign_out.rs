//! 撤銷並清除 token（REQ-324 FR-324-15）。

use super::accounts::Store;
use super::endpoints::{post_form, Endpoints};
use super::refresh::session_lock;
use anyhow::anyhow;

const ATTEMPTS: u32 = 3;

#[derive(Debug, PartialEq, Eq)]
pub enum SignOut {
    Revoked,
    /// 本機已清除，但伺服器沒有確認撤銷。
    Unconfirmed,
    AlreadySignedOut,
}

/// 登出一個帳號。保留 client ID 與身分，供下次登入使用。
/// 在獨立的工作中執行：呼叫端被取消時，撤銷過的 token 仍會從本機清除。
pub async fn sign_out(store: &Store, endpoints: &Endpoints, client_id: &str, subject: &str) -> anyhow::Result<SignOut> {
    let work = revoke_and_clear(store.clone(), endpoints.clone(), client_id.to_string(), subject.to_string());
    tokio::spawn(work).await.map_err(|_| anyhow!("登出工作沒有完成"))?
}

/// 登出全部有 token 的帳號，保留 client ID 與身分。逐一撤銷，一個失敗不影響其他。
pub async fn sign_out_all(store: &Store, endpoints: &Endpoints) -> Vec<SignOut> {
    let saved = match store.load() {
        Ok(saved) => saved,
        Err(_) => return Vec::new(),
    };
    let mut results = Vec::new();
    for account in saved.accounts() {
        if account.tokens.is_none() {
            continue;
        }
        match sign_out(store, endpoints, &account.client_id, &account.subject).await {
            Ok(result) => results.push(result),
            Err(_) => results.push(SignOut::Unconfirmed),
        }
    }
    results
}

async fn revoke_and_clear(store: Store, endpoints: Endpoints, client_id: String, subject: String) -> anyhow::Result<SignOut> {
    let find = |store: &Store| -> anyhow::Result<Option<String>> {
        let saved = store.load()?;
        let account = saved.accounts().iter().find(|a| a.client_id == client_id && a.subject == subject);
        Ok(account.and_then(|a| a.tokens.as_ref()).map(|t| t.refresh_token.clone()))
    };
    // 沒登入過時目錄可能不存在，先確認再取鎖。
    if find(&store)?.is_none() {
        return Ok(SignOut::AlreadySignedOut);
    }
    let _lock = session_lock(&store).await.map_err(|why| anyhow!(why))?;
    // 等待期間 token 可能已更新，要撤銷最新的。
    let Some(token) = find(&store)? else { return Ok(SignOut::AlreadySignedOut) };
    let revoked = revoke(&endpoints, &client_id, &token).await;
    store.update(|saved| Ok(saved.clear_tokens(&client_id, &subject)))?;
    Ok(if revoked { SignOut::Revoked } else { SignOut::Unconfirmed })
}

/// 連線失敗與 5xx 才重試。
async fn revoke(endpoints: &Endpoints, client_id: &str, token: &str) -> bool {
    let form = [("token", token), ("token_type_hint", "refresh_token"), ("client_id", client_id)];
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            tokio::time::sleep(endpoints.retry_delay * attempt).await;
        }
        match post_form(&endpoints.revoke, &form).await {
            Ok(reply) if reply.status < 500 => return reply.status == 200,
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests;
