//! 一次互動登入：先監聽再給網址，等回呼或貼上的網址，換取 token 並保存（REQ-324 FR-324-07～11）。

use super::accounts::{Account, Store};
use super::authorize::{Attempt, CallbackError, Grant, Returning};
use super::callback::{Listener, PATH};
use super::endpoints::Endpoints;
use super::sign_in::{self, Exchange, SignInError};
use std::fmt;
use std::future::Future;
use url::Url;

/// 已開始監聽、等使用者在瀏覽器完成授權的登入。
pub struct Login {
    listener: Listener,
    attempt: Attempt,
    url: Url,
    /// 重新登入的帳號；登入到其他帳號時拒絕。
    subject: Option<String>,
}

#[derive(Debug)]
pub enum LoginError {
    Listen(String),
    Store(String),
    Callback(CallbackError),
    SignIn(SignInError),
    /// 貼上的內容不是這次登入的回呼網址。
    InvalidUrl,
}

impl Login {
    /// 開始監聽並組好授權網址。`returning` 是要重新登入的帳號。
    pub async fn start(store: &Store, returning: Option<&Account>) -> Result<Self, LoginError> {
        let listener = Listener::bind().await.map_err(|e| LoginError::Listen(e.to_string()))?;
        let host_id = store.host_id().map_err(|e| LoginError::Store(format!("{e:#}")))?;
        // 網址會印在畫面上，也會成為開瀏覽器的命令參數，所以不帶 ID token（FR-324-17）。
        let known = returning.map(|a| Returning { client_id: &a.client_id, id_token: None, email: a.email.as_deref() });
        let attempt = Attempt::new(listener.port(), known.as_ref());
        let url = attempt.authorize_url(&host_id, known.as_ref());
        Ok(Self { listener, attempt, url, subject: returning.map(|a| a.subject.clone()) })
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    pub fn port(&self) -> u16 {
        self.listener.port()
    }

    /// 等瀏覽器回呼或 `pasted` 的第一個網址，先到的為準。時限由呼叫端決定。
    /// 不能貼上時傳 `std::future::pending()`。
    pub async fn finish(self, store: &Store, endpoints: &Endpoints, pasted: impl Future<Output = String>) -> Result<Account, LoginError> {
        self.finish_with(store, endpoints, pasted, || chrono::Utc::now().timestamp()).await
    }

    /// `now` 在收到授權後才呼叫；使用者可能過好幾分鐘才完成授權。
    async fn finish_with(self, store: &Store, endpoints: &Endpoints, pasted: impl Future<Output = String>, now: impl Fn() -> i64) -> Result<Account, LoginError> {
        let Self { listener, attempt, subject, .. } = self;
        let port = listener.port();
        let grant = tokio::select! {
            grant = listener.receive(&attempt) => grant.map_err(LoginError::Callback)?,
            text = pasted => accept_pasted(&attempt, port, &text)?,
        };
        let exchange = Exchange {
            grant: &grant,
            verifier: attempt.verifier(),
            redirect_uri: attempt.redirect_uri(),
            nonce: attempt.nonce(),
            subject: subject.as_deref(),
        };
        sign_in::complete(store, endpoints, &exchange, now()).await.map_err(LoginError::SignIn)
    }
}

/// 只接受這次登入的回呼位址，其餘檢查與瀏覽器回呼相同。
fn accept_pasted(attempt: &Attempt, port: u16, text: &str) -> Result<Grant, LoginError> {
    let url = Url::parse(text.trim()).map_err(|_| LoginError::InvalidUrl)?;
    let ours = url.scheme() == "http" && url.host_str() == Some("127.0.0.1") && url.port() == Some(port) && url.path() == PATH;
    if !ours {
        return Err(LoginError::InvalidUrl);
    }
    attempt.accept(&url).map_err(LoginError::Callback)
}

impl fmt::Display for LoginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Listen(why) => write!(f, "無法在本機等待登入結果：{why}"),
            Self::Store(why) => write!(f, "無法讀寫 ChatGPT 帳號檔：{why}"),
            Self::Callback(why) => write!(f, "{why}"),
            Self::SignIn(why) => write!(f, "{why}"),
            Self::InvalidUrl => write!(f, "貼上的內容不是這次登入的回呼網址，請重新登入。"),
        }
    }
}

#[cfg(test)]
mod tests;
