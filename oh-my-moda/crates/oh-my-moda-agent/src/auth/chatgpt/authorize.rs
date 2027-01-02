//! 授權網址組裝與回呼檢查（REQ-324 FR-324-07、FR-324-08）。
//!
//! 每次 `Attempt` 都重新產生 `state`、`nonce`、`PKCE verifier`；這三個值是
//! 單次登入嘗試的秘密，`Debug` 輸出一律印成 `<secret>`，不得進入 log。

use crate::auth::chatgpt::{AUTHORIZE_URL, REGISTRATION_CLIENT, RESOURCE, SCOPE};
use crate::terminal_text::strip_terminal_controls;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::digest;
use ring::rand::{SecureRandom as _, SystemRandom};
use std::fmt;
use url::Url;

/// 已登入過的帳號：再次登入時使用，以節省使用者在帳號選擇畫面的步驟。
pub struct Returning<'a> {
    pub client_id: &'a str,
    pub id_token: Option<&'a str>,
    pub email: Option<&'a str>,
}

/// 一次登入嘗試。每次都重新產生 state、nonce、verifier。
pub struct Attempt {
    state: String,
    nonce: String,
    verifier: String,
    redirect_uri: String,
    client_id: Option<String>,
    code_challenge: String,
}

/// 回呼檢查通過後，換取 token 需要的資料。
pub struct Grant {
    pub client_id: String,
    pub code: String,
}

#[derive(Debug)]
pub enum CallbackError {
    State,
    Denied,
    Provider(String),
    MissingCode,
    MissingClientId,
    ClientMismatch,
}

impl Attempt {
    /// 建立一次登入嘗試：產生隨機值、組 callback URI。
    /// `returning` 為 `Some` 時代表再次登入，先解析出要用的 client ID。
    pub fn new(port: u16, returning: Option<&Returning<'_>>) -> Self {
        let random32 = || {
            let mut buf = [0u8; 32];
            SystemRandom::new()
                .fill(&mut buf)
                .expect("系統隨機來源不可用");
            URL_SAFE_NO_PAD.encode(&buf)
        };
        let verifier = random32();
        let nonce = random32();
        let state = random32();
        let code_challenge = URL_SAFE_NO_PAD.encode(digest::digest(&digest::SHA256, verifier.as_bytes()).as_ref());

        let client_id = returning.map(|r| r.client_id.to_string());
        let redirect_uri = format!("http://127.0.0.1:{port}/auth/callback");

        Self {
            state,
            nonce,
            verifier,
            redirect_uri,
            client_id,
            code_challenge,
        }
    }

    /// 組授權網址。參數一律用 `query_pairs_mut().append_pair`，不自己拼字串。
    pub fn authorize_url(&self, host_id: &str, returning: Option<&Returning<'_>>) -> Url {
        let client_id = self.client_id.as_deref().unwrap_or(REGISTRATION_CLIENT);
        let mut url = Url::parse(AUTHORIZE_URL).expect("固定授權端點必為合法 URL");
        url.query_pairs_mut()
            .append_pair("client_id", client_id)
            .append_pair("ext_agent_host_id", host_id)
            .append_pair("response_type", "code")
            .append_pair("redirect_uri", &self.redirect_uri)
            .append_pair("scope", SCOPE)
            .append_pair("resource", RESOURCE)
            .append_pair("state", &self.state)
            .append_pair("nonce", &self.nonce)
            .append_pair("code_challenge_method", "S256")
            .append_pair("code_challenge", &self.code_challenge);
        match returning {
            Some(r) => {
                // 再次登入不送 agent_name_hint；有 id_token／email 時加 hint。
                if let Some(id_token) = r.id_token {
                    if !id_token.is_empty() {
                        url.query_pairs_mut().append_pair("id_token_hint", id_token);
                    }
                }
                if let Some(email) = r.email {
                    if !email.is_empty() {
                        url.query_pairs_mut().append_pair("login_hint", email);
                    }
                }
            }
            None => {
                url.query_pairs_mut().append_pair("agent_name_hint", "ommd");
            }
        }
        url
    }

    /// 檢查回呼，檢查順序固定：state → error → code → client_id（FR-324-08）。
    pub fn accept(&self, callback: &Url) -> Result<Grant, CallbackError> {
        let pairs: Vec<(String, String)> = callback
            .query_pairs()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();

        // 1. state 不存在、重複出現或不相同 → State。
        let states: Vec<&str> = pairs
            .iter()
            .filter(|(k, _)| k == "state")
            .map(|(_, v)| v.as_str())
            .collect();
        if states.len() != 1 || !states_equal(states[0], &self.state) {
            return Err(CallbackError::State);
        }

        // 2. error 存在：access_denied → Denied；其他 → Provider(經過過濾並截斷的值)。
        if let Some((_, error)) = pairs.iter().find(|(k, _)| k == "error") {
            let value: String = strip_terminal_controls(error).chars().take(200).collect();
            if error == "access_denied" {
                return Err(CallbackError::Denied);
            }
            return Err(CallbackError::Provider(value));
        }

        // 3. code 不存在或空字串 → MissingCode。
        let codes: Vec<&str> = pairs
            .iter()
            .filter(|(k, _)| k == "code")
            .map(|(_, v)| v.as_str())
            .collect();
        let code = codes.first().copied().unwrap_or("");
        if code.is_empty() {
            return Err(CallbackError::MissingCode);
        }

        // 4. client_id。
        let client_ids: Vec<&str> = pairs
            .iter()
            .filter(|(k, _)| k == "client_id")
            .map(|(_, v)| v.as_str())
            .collect();
        match self.client_id.as_deref() {
            None => {
                // 首次登入：回呼必須帶回已發行的 client_id，且不可是動態註冊入口。
                let client_id = client_ids.first().copied().unwrap_or("");
                if client_id.is_empty() || client_id == REGISTRATION_CLIENT {
                    return Err(CallbackError::MissingClientId);
                }
                Ok(Grant {
                    client_id: client_id.to_string(),
                    code: code.to_string(),
                })
            }
            Some(saved) => {
                // 再次登入：有 client_id 且與保存的不同 → ClientMismatch；無時沿用保存的。
                if let Some(cb) = client_ids.first() {
                    if *cb != saved {
                        return Err(CallbackError::ClientMismatch);
                    }
                }
                Ok(Grant {
                    client_id: saved.to_string(),
                    code: code.to_string(),
                })
            }
        }
    }

    /// 測試資料的 ID token 有固定的 nonce。
    #[cfg(test)]
    pub(super) fn set_nonce(&mut self, nonce: &str) {
        self.nonce = nonce.to_string();
    }

    pub fn nonce(&self) -> &str {
        &self.nonce
    }

    pub fn verifier(&self) -> &str {
        &self.verifier
    }

    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }
}

/// state 僅用於一次登入嘗試，驗證後即捨棄；ring 0.17 已將
/// `constant_time::verify_slices_are_equal` 標記棄用，這裡改用一般比較並註明。
fn states_equal(a: &str, b: &str) -> bool {
    a.as_bytes() == b.as_bytes()
}

impl fmt::Display for CallbackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CallbackError::State => write!(f, "授權回呼的 state 不正確，請重新發起登入。"),
            CallbackError::Denied => write!(f, "使用者拒絕了 ChatGPT 授權。"),
            CallbackError::Provider(value) => write!(f, "OpenAI 回報錯誤：{value}"),
            CallbackError::MissingCode => write!(f, "授權回呼中沒有授權碼。"),
            CallbackError::MissingClientId => write!(f, "授權回呼中沒有已發行的用戶端 ID。"),
            CallbackError::ClientMismatch => write!(f, "授權回呼的用戶端 ID 與儲存的不相符。"),
        }
    }
}

// Attempt、Grant 含 state、nonce、verifier、code 等秘密，Debug 必須不印出實值。
impl fmt::Debug for Attempt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attempt")
            .field("state", &"<secret>")
            .field("nonce", &"<secret>")
            .field("verifier", &"<secret>")
            .field("redirect_uri", &self.redirect_uri)
            .field("client_id", &self.client_id)
            .finish()
    }
}

impl fmt::Debug for Grant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grant")
            .field("client_id", &self.client_id)
            .field("code", &"<secret>")
            .finish()
    }
}

#[cfg(test)]
mod tests;
