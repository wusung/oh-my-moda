//! ChatGPT 權杖更新（REQ-324 FR-324-14）。
//!
//! 使用 refresh_token 換取新的 access_token。更新時取得新 refresh_token（輪替）、
//! 保留舊 id_token（換取回覆沒有 nonce，無法驗證）、保留舊 scope（若回覆未送）。
//! 任何步驟失敗時，已保存的內容逐位元不變。

use crate::auth::chatgpt::accounts::{Account, Saved, Store, Tokens};
use crate::auth::chatgpt::endpoints::{post_form, Endpoints, Reply};
use crate::auth::chatgpt::RESOURCE;
use serde_json::Value;
use std::fmt;
use std::fs;
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;
use tokio::time::sleep;

const SESSION_LOCK_FILE_NAME: &str = ".chatgpt-session.lock";
const SESSION_LOCK_MODE: u32 = 0o600;
const SESSION_LOCK_RETRY_INTERVAL: Duration = Duration::from_millis(100);
const SESSION_LOCK_MAX_WAIT: Duration = Duration::from_secs(60);

/// 刷新失敗的原因。
#[derive(Debug)]
pub enum RefreshError {
    /// 沒有使用中的帳號或沒有權杖。
    NotSignedIn,
    /// Refresh token 已失效，必須重新登入。
    SignInAgain,
    /// 暫時失敗（連線錯誤、5xx、invalid_client），權杖暫時保留。
    Temporary(String),
    /// 儲存失敗。
    Storage(String),
}

/// 嘗試取得可用的權杖。若 access_token 未過期，直接回傳；否則以 refresh_token
/// 換取新的。必須在 `tokio::spawn` 中呼叫。
pub async fn usable(store: &Store, endpoints: &Endpoints, now: i64) -> Result<Tokens, RefreshError> {
    let saved = store.load().map_err(|e| RefreshError::Storage(e.to_string()))?;
    let Some(active) = saved.active() else {
        return Err(RefreshError::NotSignedIn);
    };
    let Some(tokens) = &active.tokens else {
        return Err(RefreshError::NotSignedIn);
    };

    // access_token 尚未過期，直接回傳。
    if now < tokens.expires_at {
        return Ok(tokens.clone());
    }

    // 尚未到 earliest_refresh_at，仍回舊權杖，不換新。
    if let Some(earliest) = tokens.earliest_refresh_at {
        if now < earliest {
            return Ok(tokens.clone());
        }
    }

    let active = active.clone();
    let tokens = tokens.clone();
    refresh_tokens(store, endpoints, active, tokens, now).await
}

/// 執行 refresh token 換取（以迴圈取代遞迴，避免 async fn 需要 boxing）。
async fn refresh_tokens(
    store: &Store,
    endpoints: &Endpoints,
    mut active: Account,
    mut old_tokens: Tokens,
    now: i64,
) -> Result<Tokens, RefreshError> {
    loop {
        let client_id = &active.client_id;
        let subject = &active.subject;
        let refresh_token = &old_tokens.refresh_token;

        // 取得跨行程更新鎖。
        let _lock = session_lock(store).await.map_err(|e| RefreshError::Storage(e.to_string()))?;

        // 取鎖後重新讀檔：另一行程可能已經換過。
        let saved = store.load().map_err(|e| RefreshError::Storage(e.to_string()))?;
        let Some(active2) = saved.active() else {
            return Err(RefreshError::NotSignedIn);
        };
        let Some(tokens2) = &active2.tokens else {
            return Err(RefreshError::NotSignedIn);
        };

        // 若 refresh_token 已被另一行程換掉，用新的權杖再試一次。
        if tokens2.refresh_token != refresh_token.as_str() {
            if now < tokens2.expires_at {
                return Ok(tokens2.clone());
            }
            active = active2.clone();
            old_tokens = tokens2.clone();
            continue;
        }

        return execute_refresh(
            store,
            endpoints,
            client_id,
            subject,
            refresh_token,
            &old_tokens,
            active.email.clone(),
            now,
        )
        .await;
    }
}

/// POST refresh 表單、解析回覆、儲存新權杖。
async fn execute_refresh(
    store: &Store,
    endpoints: &Endpoints,
    client_id: &str,
    subject: &str,
    refresh_token: &str,
    old_tokens: &Tokens,
    email: Option<String>,
    now: i64,
) -> Result<Tokens, RefreshError> {
    let form = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", client_id),
        ("resource", RESOURCE),
    ];
    let reply = match post_form(&endpoints.token, &form).await {
        Ok(r) => r,
        Err(e) => {
            // 連線錯誤：保留舊權杖。
            return if now < old_tokens.expires_at {
                Ok(old_tokens.clone())
            } else {
                Err(RefreshError::Temporary(e))
            };
        }
    };

    // 非 200 → 分類錯誤。
    if reply.status != 200 {
        return handle_refresh_error(
            store,
            client_id,
            subject,
            reply.status,
            reply.error_code(),
            old_tokens,
            now,
        );
    }

    // 200 但沒有 access_token：保留舊權杖。
    let access_token = reply
        .body
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or("");
    if access_token.is_empty() {
        return if now < old_tokens.expires_at {
            Ok(old_tokens.clone())
        } else {
            Err(RefreshError::Temporary(
                "權杖端點回覆 200 但沒有 access_token".to_string(),
            ))
        };
    }

    let new_tokens = build_refreshed_tokens(reply, old_tokens, refresh_token, now)?;

    // 保存新權杖（同一組 client_id/subject 取代）。
    store
        .update(|saved| {
            saved.sign_in(Account {
                client_id: client_id.to_string(),
                subject: subject.to_string(),
                email,
                tokens: Some(new_tokens.clone()),
            });
            Ok(())
        })
        .map_err(|e| RefreshError::Storage(e.to_string()))?;

    Ok(new_tokens)
}

/// 從 refresh 回覆建構新權杖。
fn build_refreshed_tokens(
    reply: Reply,
    old_tokens: &Tokens,
    refresh_token: &str,
    now: i64,
) -> Result<Tokens, RefreshError> {
    let access_token = reply
        .body
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    // 新 refresh_token 輪替；缺少時保留舊的。
    let new_refresh_token = reply
        .body
        .get("refresh_token")
        .and_then(Value::as_str)
        .unwrap_or(refresh_token)
        .to_string();
    // id_token 永遠保留舊的（換取回覆沒有 nonce，無法驗證）。
    let id_token = old_tokens.id_token.clone();
    // scope 缺少時保留舊的。
    let scopes: Vec<String> = reply
        .body
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("")
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();
    let scopes = if scopes.is_empty() {
        old_tokens.scopes.clone()
    } else {
        scopes
    };
    let expires_in = reply
        .body
        .get("expires_in")
        .and_then(Value::as_i64)
        .filter(|&v| v > 0)
        .unwrap_or(3600);
    let expires_at = now + expires_in;
    let earliest_refresh_at = Saved::earliest_refresh_at(
        reply.body.get("earliest_refresh_at"),
        expires_at,
    );

    Ok(Tokens {
        access_token,
        refresh_token: new_refresh_token,
        id_token,
        scopes,
        expires_at,
        earliest_refresh_at,
    })
}

/// 處理 refresh 失敗的錯誤分類。
fn handle_refresh_error(
    store: &Store,
    client_id: &str,
    subject: &str,
    status: u16,
    code: Option<String>,
    old_tokens: &Tokens,
    now: i64,
) -> Result<Tokens, RefreshError> {
    const INVALID_CODES: &[&str] = &[
        "invalid_grant",
        "invalid_request",
        "unauthorized_client",
        "unsupported_grant_type",
        "invalid_token",
        "invalid_scope",
    ];

    // 6 個失效代碼：清除 token，要求重新登入。
    if let Some(code) = &code {
        if INVALID_CODES.iter().any(|&c| c == code.as_str()) {
            store
                .update(|saved| {
                    saved.clear_tokens(client_id, subject);
                    Ok(())
                })
                .map_err(|e| RefreshError::Storage(e.to_string()))?;
            return Err(RefreshError::SignInAgain);
        }
    }

    // 503 / invalid_client / 其他非失效錯誤：保留舊權杖。
    if now < old_tokens.expires_at {
        Ok(old_tokens.clone())
    } else {
        Err(RefreshError::Temporary(format!(
            "刷新權杖失敗（HTTP {status}）"
        )))
    }
}

/// 取得跨行程更新鎖（`.chatgpt-session.lock`）。非阻塞重試，最多等 60 秒。
async fn session_lock(store: &Store) -> Result<fs::File, String> {
    let lock_path = store.dir().join(SESSION_LOCK_FILE_NAME);
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(&lock_path)
        .map_err(|e| format!("開啟 session lock: {e}"))?;

    #[cfg(unix)]
    {
        let _ = fs::set_permissions(&lock_path, fs::Permissions::from_mode(SESSION_LOCK_MODE));

        let start = std::time::Instant::now();
        loop {
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
                return Ok(file);
            }
            let e = std::io::Error::last_os_error();
            if e.kind() != std::io::ErrorKind::WouldBlock {
                return Err(format!("flock: {e}"));
            }
            if start.elapsed() >= SESSION_LOCK_MAX_WAIT {
                return Err("取得 session lock 逾時".to_string());
            }
            sleep(SESSION_LOCK_RETRY_INTERVAL).await;
        }
    }
    #[cfg(not(unix))]
    {
        Ok(file)
    }
}

impl fmt::Display for RefreshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RefreshError::NotSignedIn => write!(f, "尚未登入，請先執行 auth login。"),
            RefreshError::SignInAgain => {
                write!(f, "登入憑證已失效，請重新執行 auth login。")
            }
            RefreshError::Temporary(e) => write!(f, "暫時無法更新權杖：{e}"),
            RefreshError::Storage(e) => write!(f, "儲存權杖失敗：{e}"),
        }
    }
}

#[cfg(test)]
mod tests;
