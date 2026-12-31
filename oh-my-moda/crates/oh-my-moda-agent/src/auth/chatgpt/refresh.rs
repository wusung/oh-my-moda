//! 取得可用的 access token，快到期時先更新（REQ-324 FR-324-14）。
//!
//! 每次更新都會換發新的 refresh token，舊的隨即失效。因此同一時間只能有一個程序更新，
//! 而且伺服器換發之後一定要存檔：整段在獨立的工作中執行，呼叫端被取消也會做完。

use super::accounts::{Account, Store, Tokens};
use super::endpoints::{post_form, Endpoints};
use super::RESOURCE;
use std::fmt;
use std::fs::File;
use std::time::Duration;

/// 剩餘時間不超過這個秒數就更新。
const MARGIN: i64 = 300;
const LOCK_FILE: &str = ".chatgpt-session.lock";
const LOCK_RETRY: Duration = Duration::from_millis(100);
const LOCK_ATTEMPTS: u32 = 600;
/// 代表 refresh token 不能再用的代碼（官方文件 Errors and recovery）。
const UNUSABLE: [&str; 6] = [
    "invalid_grant",
    "invalid_refresh_token",
    "refresh_token_expired",
    "refresh_token_invalidated",
    "refresh_token_reused",
    "token_expired",
];

#[derive(Debug)]
pub enum RefreshError {
    NotSignedIn,
    SignInAgain,
    /// 暫時無法更新；保存的 token 不變。
    Temporary(String),
    Storage(String),
}

/// 使用中帳號的可用 token；快到期時先更新。回傳的帳號一定有 `tokens`。
pub async fn usable(store: &Store, endpoints: &Endpoints, now: i64) -> Result<Account, RefreshError> {
    let saved = store.load().map_err(storage)?;
    let account = saved.active().ok_or(RefreshError::NotSignedIn)?;
    if !due(tokens(account)?, now) {
        return Ok(account.clone());
    }
    let work = renew(store.clone(), endpoints.clone(), account.client_id.clone(), account.subject.clone(), now);
    let stopped = |_| Err(RefreshError::Temporary("更新工作沒有完成".to_string()));
    tokio::spawn(work).await.unwrap_or_else(stopped)
}

fn tokens(account: &Account) -> Result<&Tokens, RefreshError> {
    account.tokens.as_ref().ok_or(RefreshError::NotSignedIn)
}

fn due(tokens: &Tokens, now: i64) -> bool {
    tokens.expires_at - MARGIN <= now && tokens.earliest_refresh_at.is_none_or(|at| at <= now)
}

fn storage(e: anyhow::Error) -> RefreshError {
    RefreshError::Storage(format!("{e:#}"))
}

async fn renew(store: Store, endpoints: Endpoints, client_id: String, subject: String, now: i64) -> Result<Account, RefreshError> {
    let _lock = session_lock(&store).await.map_err(RefreshError::Storage)?;
    // 等待期間其他程序可能已經更新、登出或切換帳號。
    let saved = store.load().map_err(storage)?;
    let same = |a: &&Account| a.client_id == client_id && a.subject == subject;
    let account = saved.accounts().iter().find(same).ok_or(RefreshError::NotSignedIn)?;
    let old = tokens(account)?;
    if !due(old, now) {
        return Ok(account.clone());
    }
    let sent = old.refresh_token.as_str();
    let form = [("grant_type", "refresh_token"), ("client_id", &client_id), ("refresh_token", sent), ("resource", RESOURCE)];
    let problem = match post_form(&endpoints.token, &form).await {
        Err(why) => why,
        Ok(reply) => {
            let code = reply.error_code();
            if let Some(new) = reply.tokens(Some(old), now).filter(|_| reply.status == 200) {
                return replace(&store, account, sent, Some(new))?.ok_or(RefreshError::NotSignedIn);
            }
            if (400..500).contains(&reply.status) && code.as_deref().is_some_and(|c| UNUSABLE.contains(&c)) {
                // 期間重新登入過就用新的 token。
                return replace(&store, account, sent, None)?.ok_or(RefreshError::SignInAgain);
            }
            code.map_or_else(|| format!("HTTP {}", reply.status), |code| format!("HTTP {}，{code}", reply.status))
        }
    };
    if old.expires_at > now { Ok(account.clone()) } else { Err(RefreshError::Temporary(problem)) }
}

/// 保存的 refresh token 仍是送出的那一個時才換掉。回傳目前保存的帳號；沒有 token 時為 `None`。
fn replace(store: &Store, account: &Account, sent: &str, new: Option<Tokens>) -> Result<Option<Account>, RefreshError> {
    let stored = store.update(|saved| Ok(saved.replace_tokens(&account.client_id, &account.subject, sent, new).cloned()));
    Ok(stored.map_err(storage)?.filter(|a| a.tokens.is_some()))
}

/// 更新與登出共用的跨程序鎖，隨回傳的檔案關閉而釋放。與 `Store` 的鎖不同檔，持有期間可以呼叫 `Store::update`。
/// 等待時不阻塞執行緒。
pub(super) async fn session_lock(store: &Store) -> Result<File, String> {
    let path = store.dir().join(LOCK_FILE);
    let failed = |e: std::io::Error| format!("無法鎖定 {}：{e}", path.display());
    let mut options = File::options();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(&path).map_err(failed)?;
    for _ in 0..LOCK_ATTEMPTS {
        if try_lock(&file).map_err(failed)? {
            return Ok(file);
        }
        tokio::time::sleep(LOCK_RETRY).await;
    }
    Err("另一個 ommd 正在更新或登出 ChatGPT 帳號，等待逾時".to_string())
}

#[cfg(unix)]
fn try_lock(file: &File) -> std::io::Result<bool> {
    use std::io::{Error, ErrorKind};
    use std::os::fd::AsRawFd as _;
    loop {
        // SAFETY: fd 在 `file` 存活期間有效。
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(true);
        }
        let e = Error::last_os_error();
        match e.kind() {
            ErrorKind::Interrupted => {}
            ErrorKind::WouldBlock => return Ok(false),
            _ => return Err(e),
        }
    }
}

#[cfg(not(unix))]
fn try_lock(_: &File) -> std::io::Result<bool> {
    Ok(true)
}

impl fmt::Display for RefreshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSignedIn => write!(f, "尚未以 ChatGPT 登入。"),
            Self::SignInAgain => write!(f, "ChatGPT 登入已失效，請執行 `ommd auth login --provider chatgpt` 重新登入。"),
            Self::Temporary(why) => write!(f, "暫時無法更新 ChatGPT 登入：{why}"),
            Self::Storage(why) => write!(f, "無法讀寫 ChatGPT 帳號：{why}"),
        }
    }
}

#[cfg(test)]
mod tests;
