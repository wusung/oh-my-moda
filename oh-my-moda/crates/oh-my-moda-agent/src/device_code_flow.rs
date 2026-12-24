//! REQ-252：裝置管理登入（company sign-in via device management）。
//!
//! `--device-code-flow` 與 `ommd auth login --method device` 執行 IdP 設備碼流程：
//! - 讀取 managed settings 的 `inferenceIdpOidc` 作為身分提供者（REQ-252 FR-252-01）；未設定時保留
//!   原有模擬行為，供 REQ-101 `--device-code-flow` 探路用途。
//! - 向 IdP 裝置授權端點請求裝置碼，顯示驗證網址與一次性驗證碼，輪詢權杖端點直到
//!   使用者完成、拒絕、逾時或取消；成功後以 `CredentialMethod::Device` 寫入憑證庫
//!   `~/.ommd/.credentials.json`（SA-221 鏈），後續模型請求會優先於環境變數取用該權杖
//!   (FR-221-08)，公司登入不需 `apiKeyHelper` 指令碼（FR-252-03）。
//!
//! IdP 端點契約（供模擬 IdP 與本端點對齊）：
//! - POST `{inferenceIdpOidc}/device/code`，JSON body `{"clientId":"ommd"}` →
//!   `{"device_code","user_code","verification_uri","verification_uri_complete?","expires_in","interval?"}`。
//! - POST `{inferenceIdpOidc}/device/token`，JSON body
//!   `{"device_code","clientId":"ommd","grant_type":"urn:ietf:params:oauth:grant-type:device_code"}` →
//!   `{"access_token","expires_in?"}`，或 400 `{"error":"authorization_pending"|"slow_down"|"expired"|"access_denied"}`。

use crate::auth::{AuthManager, Credential, CredentialMethod};
use oh_my_moda_config::credentials::DEFAULT_PROVIDER;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::tls::describe_error;
use reqwest::Client;
use serde::Deserialize;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::time::sleep;

/// 無 IdP 組織設定時的模擬流程等待秒數（保留既有 REQ-101 行為）。
const SIMULATED_WAIT_SECS: u64 = 5;
/// 有 IdP 時的輪詢上限（秒）。
const POLL_TIMEOUT_SECS: u64 = 10 * 60;
/// IdP 未給 interval 時的預設輪詢間隔（秒）。
const DEFAULT_POLL_INTERVAL_SECS: u64 = 5;
/// 登入用的固定 client id。
const CLIENT_ID: &str = "ommd";
/// 權杖交換所需的 grant_type（RFC 8628 §4.4）。
const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// IdP 裝置授權端點回應（RFC 8628 風格）。
#[derive(Debug, Deserialize)]
struct DeviceAuthorization {
    device_code: String,
    user_code: String,
    verification_uri: String,
    #[serde(default)]
    verification_uri_complete: Option<String>,
    expires_in: u64,
    #[serde(default)]
    interval: Option<u64>,
}

/// IdP 權杖端點成功回應。
#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    expires_in: Option<u64>,
}

/// 權杖端點的可預期錯誤（RFC 8628 §3.5）。
#[derive(Debug)]
enum DeviceFlowError {
    AuthorizationPending,
    SlowDown,
    Expired,
    AccessDenied,
    Other(String),
}

impl std::fmt::Display for DeviceFlowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceFlowError::AuthorizationPending => write!(f, "驗證尚未完成，繼續輪詢"),
            DeviceFlowError::SlowDown => write!(f, "IdP 要求降低輪詢頻率"),
            DeviceFlowError::Expired => write!(f, "裝置碼已過期"),
            DeviceFlowError::AccessDenied => write!(f, "使用者拒絕授權"),
            DeviceFlowError::Other(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for DeviceFlowError {}

/// IdP 設備碼流程處理器。
pub struct DeviceCodeFlowHandler {
    settings: Arc<Settings>,
    http: Client,
}

impl DeviceCodeFlowHandler {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self { settings, http: oh_my_moda_model::tls::client() }
    }

    /// 供測試注入 `http` client。
    pub(crate) fn with_client(settings: Arc<Settings>, http: Client) -> Self {
        Self { settings, http }
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let Some(issuer) = self.settings.inference_idp_oidc.clone() else {
            return self.run_simulated().await;
        };

        // REQ-252：真實 IdP 設備碼流程（managed settings 已設定 `inferenceIdpOidc`）。
        let issuer = issuer.trim_end_matches('/');
        let device_auth_url = format!("{issuer}/device/code");
        let token_url = format!("{issuer}/device/token");

        // 1. 向 IdP 申請裝置碼。
        let auth = self.request_device_code(&device_auth_url).await?;

        // 2. 顯示給使用者的驗證指引（驗證網址＋一次性驗證碼）。
        if let Some(complete) = &auth.verification_uri_complete {
            println!(
                "To sign in, use a web browser to open the page {complete} and enter the code {} to authenticate.",
                auth.user_code
            );
        } else {
            println!(
                "To sign in, use a web browser to open the page {} and enter the code {} to authenticate.",
                auth.verification_uri, auth.user_code
            );
        }
        let mut interval = auth.interval.unwrap_or(DEFAULT_POLL_INTERVAL_SECS).max(1);
        println!(
            "Waiting for authentication... (user code: {}, timeout: {} min)",
            auth.user_code,
            POLL_TIMEOUT_SECS / 60
        );

        // 3. 輪詢權杖端點，直到完成、使用者取消或逾時。
        let deadline = Instant::now() + Duration::from_secs(POLL_TIMEOUT_SECS.min(auth.expires_in));
        loop {
            if Instant::now() >= deadline {
                return Err("device code flow: 等待 IdP 驗證逾時".into());
            }
            tokio::select! {
                biased;
                _ = tokio::signal::ctrl_c() => {
                    return Err("device code flow: 使用者取消登入".into());
                }
                result = self.exchange_token(&token_url, &auth.device_code) => match result {
                    Ok(token) => {
                        self.store_credential(&token.access_token)?;
                        println!("Authentication successful!");
                        return Ok(());
                    }
                    Err(DeviceFlowError::AuthorizationPending) => {}
                    Err(DeviceFlowError::SlowDown) => interval += 5,
                    Err(DeviceFlowError::Expired) => return Err("device code flow: 裝置碼已過期".into()),
                    Err(DeviceFlowError::AccessDenied) => return Err("device code flow: 使用者拒絕授權".into()),
                    Err(DeviceFlowError::Other(e)) => return Err(format!("device code flow: {e}").into()),
                },
            }
            sleep(Duration::from_secs(interval)).await;
        }
    }

    /// 向 IdP 裝置授權端點申請裝置碼。
    async fn request_device_code(
        &self,
        device_auth_url: &str,
    ) -> Result<DeviceAuthorization, Box<dyn std::error::Error + Send + Sync>> {
        let resp = self
            .http
            .post(device_auth_url)
            .json(&serde_json::json!({"clientId": CLIENT_ID}))
            .send()
            .await
            .map_err(|e| describe_error(&e))?
            .error_for_status()?;
        resp.json::<DeviceAuthorization>()
            .await
            .map_err(|e| format!("裝置授權端點回應解析失敗：{e}").into())
    }

    /// 向 IdP 權杖端點交換裝置碼；尚未完成時回傳 `AuthorizationPending`。
    async fn exchange_token(
        &self,
        token_url: &str,
        device_code: &str,
    ) -> Result<TokenResponse, DeviceFlowError> {
        let resp = self
            .http
            .post(token_url)
            .json(&serde_json::json!({
                "device_code": device_code,
                "clientId": CLIENT_ID,
                "grant_type": GRANT_TYPE,
            }))
            .send()
            .await
            .map_err(|e| DeviceFlowError::Other(format!("權杖端點請求失敗：{}", describe_error(&e))))?;
        let status = resp.status();
        if status.is_success() {
            return resp
                .json::<TokenResponse>()
                .await
                .map_err(|e| DeviceFlowError::Other(format!("權杖回應解析失敗：{e}")));
        }
        let body: serde_json::Value = resp.json().await.unwrap_or_default();
        let error = body
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        match error {
            "authorization_pending" => Err(DeviceFlowError::AuthorizationPending),
            "slow_down" => Err(DeviceFlowError::SlowDown),
            "expired" => Err(DeviceFlowError::Expired),
            "access_denied" => Err(DeviceFlowError::AccessDenied),
            e => Err(DeviceFlowError::Other(format!(
                "權杖端點錯誤：{e}（HTTP {status}）"
            ))),
        }
    }

    /// 將取得的存取權杖以裝置碼方式寫入憑證庫（SA-221 鏈）。
    fn store_credential(
        &self,
        access_token: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut mgr = AuthManager::new()
            .map_err(|e| format!("無法開啟憑證庫：{e}"))?;
        let created_at = chrono::Utc::now().to_rfc3339();
        mgr.upsert(Credential {
            provider: DEFAULT_PROVIDER.to_string(),
            method: CredentialMethod::Device,
            account: None,
            expires_at: None,
            created_at,
            value: access_token.to_string(),
        })
        .map_err(|e| format!("儲存裝置碼憑證失敗：{e}"))?;
        Ok(())
    }

    /// 無 `inferenceIdpOidc` 時的模擬流程（保留既有 REQ-101 行為）。
    async fn run_simulated(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        println!("To sign in, use a web browser to open the page https://microsoft.com/devicelogin and enter the code ABCD-EFGH to authenticate.");
        println!("Waiting for authentication...");
        sleep(Duration::from_secs(SIMULATED_WAIT_SECS)).await;
        println!("Authentication successful!");
        Ok(())
    }
}

#[cfg(test)]
mod tests;
