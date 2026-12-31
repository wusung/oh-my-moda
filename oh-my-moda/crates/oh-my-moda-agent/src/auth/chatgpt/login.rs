//! 一次互動登入：先監聽再給網址，等回呼或貼上的網址，換取 token 並保存（REQ-324 FR-324-07～11）。

use super::accounts::{Account, Store};
use super::authorize::{Attempt, CallbackError, Returning};
use super::callback::Listener;
use super::endpoints::Endpoints;
use super::sign_in::{self, Exchange};
use std::fmt;
use url::Url;

/// 一次互動登入：監聽本機回呼並組好授權網址，等待瀏覽器回呼或使用者貼上的網址，
/// 然後換取 token 並保存帳號。
pub struct Login {
    listener: Listener,
    attempt: Attempt,
    url: Url,
}

#[derive(Debug)]
pub enum LoginError {
    Listen(String),
    Store(String),
    Callback(CallbackError),
    SignIn(super::sign_in::SignInError),
    InvalidUrl,
}

impl Login {
    /// 開始監聽並組好授權網址。`returning` 是要重新登入的帳號。
    pub async fn start(store: &Store, returning: Option<&Account>) -> Result<Self, LoginError> {
        let listener = Listener::bind()
            .await
            .map_err(|e| LoginError::Listen(e.to_string()))?;
        let port = listener.port();
        let host_id = store.host_id().map_err(|e| LoginError::Store(e.to_string()))?;
        let returning = returning.map(|a| Returning {
            client_id: &a.client_id,
            id_token: None,
            email: a.email.as_deref(),
        });
        let attempt = Attempt::new(port, returning.as_ref());
        let url = attempt.authorize_url(&host_id, returning.as_ref());
        Ok(Self { listener, attempt, url })
    }

    /// 授權網址：印給使用者，供開啟瀏覽器。
    pub fn url(&self) -> &Url {
        &self.url
    }

    /// 監聽的本機埠號。
    pub fn port(&self) -> u16 {
        self.listener.port()
    }

    /// 等瀏覽器回呼或 `pasted` 的第一個網址，先到的為準。時限由呼叫端決定。
    pub async fn finish(
        self,
        store: &Store,
        endpoints: &Endpoints,
        pasted: impl std::future::Future<Output = String> + Unpin,
    ) -> Result<Account, LoginError> {
        let Login { listener, attempt, url: _ } = self;
        let port = listener.port();
        let url = tokio::select! {
            url = listener.receive(&attempt) => url?,
            pasted_url = pasted => {
                let url = match pasted_url.trim().parse::<Url>() {
                    Ok(url) => url,
                    Err(_) => return Err(LoginError::InvalidUrl),
                };
                if url.scheme() != "http"
                    || url.host_str() != Some("127.0.0.1")
                    || url.port() != Some(port)
                    || url.path() != "/auth/callback"
                {
                    return Err(LoginError::InvalidUrl);
                }
                url
            }
        };
        let grant = attempt.accept(&url).map_err(LoginError::Callback)?;
        let now = chrono::Utc::now().timestamp();
        let exchange = Exchange {
            grant: &grant,
            verifier: attempt.verifier(),
            redirect_uri: attempt.redirect_uri(),
            nonce: attempt.nonce(),
            subject: None,
        };
        let account = sign_in::complete(store, endpoints, &exchange, now)
            .await
            .map_err(LoginError::SignIn)?;
        Ok(account)
    }
}

impl fmt::Display for LoginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoginError::Listen(why) => write!(f, "無法開啟本機回呼埠：{why}"),
            LoginError::Store(why) => write!(f, "無法讀取主機識別：{why}"),
            LoginError::Callback(err) => write!(f, "{err}"),
            LoginError::SignIn(err) => write!(f, "{err}"),
            LoginError::InvalidUrl => write!(f, "貼上的網址不正確，請重新複製完整的回呼網址。"),
        }
    }
}

#[cfg(test)]
mod tests;
