//! ChatGPT 登入（REQ-324，SA-366 第 1 張）：授權網址組裝、回呼檢查、ID token
//! 驗證與帳號保存。僅供程式庫使用，第 2 張才加 `ommd auth login --provider chatgpt`
//! 與 `/login` 使用者入口。不讀任何環境變數或設定來改變端點；端點皆為常數。

pub mod accounts;
pub mod authorize;
pub mod callback;
mod endpoints;
pub mod id_token;
pub mod login;
pub mod refresh;
pub mod sign_in;
pub mod sign_out;

pub use endpoints::Endpoints;
pub use accounts::{Account, Saved, Store, Tokens};
pub use authorize::{Attempt, CallbackError, Grant, Returning};
pub use id_token::{verify, Identity, IdTokenError};

/// OpenAI 授權伺服器發行人（FR-324-07）。
pub const ISSUER: &str = "https://auth.openai.com";
/// 授權端點（固定，不提供開關）。
pub const AUTHORIZE_URL: &str = "https://auth.openai.com/api/accounts/authorize";
/// 權杖端點所屬資源（`resource` 參數值）。
pub const RESOURCE: &str = "https://api.openai.com/v1";
/// 首次註冊的進入點 client ID（非發行後儲存使用的 client ID）。
pub const REGISTRATION_CLIENT: &str = "dynamic_agent_client";
/// 首次與再次登入都送的 scope（FR-324-07）。
pub const SCOPE: &str = "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
/// ChatGPT 訂閱使用權限 scope（FR-324-10）。
pub const PLAN_SCOPE: &str = "chatgpt.tokens.use.direct";

#[cfg(test)]
mod test_server;
