use crate::*;
use chrono::Utc;
use oh_my_moda_ui::secret_prompt::{discard_typed, Answer, Ask, SecretPrompt, TIMEOUT};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::process;

/// 長效憑證被 moda 端點拒絕（HTTP 401，伺服器端撤銷或過期）時的訊息（FR-079-05／AC-079-04）。
pub(crate) const REVOKED_MESSAGE: &str =
    "長效憑證已失效（moda 端點回 HTTP 401），請重新執行 `ommd setup-token`。";

/// `ommd setup-token`（REQ-079，moda 平台例外）
///
/// 由使用者提供 moda 簽發的長效憑證（互動輸入不回顯，或 stdin；不接受 argv），
/// 先以 moda 端點（沿用現有端點設定）驗證，驗證成功才存 `~/.ommd/token.json`
/// （0600，與 `auth login` 分離）。ommd 不在本地產生任何 token（FR-079-01）。
pub(crate) async fn run(bare: bool) {
    // D-113、D-242：使用者即將輸入的憑證不得送往未信任專案指定的 endpoint 或 `ANTHROPIC_BASE_URL`；
    // 在提示與讀取 stdin 之前檢查。
    let settings = load_settings(None, false, None, None, bare);
    let endpoint = settings.endpoint_for_user_credential().unwrap_or_else(|e| {
        eprintln!("{e}");
        process::exit(1);
    });
    let Some(credential) = read_credential() else {
        eprintln!("Error: 未讀到憑證（請以互動輸入或 stdin 提供 moda 簽發的長效憑證）；未寫入任何檔案。");
        process::exit(1);
    };

    // FR-079-03：只以 moda 端點回應判斷憑證有效性，不看任何本地旗標。
    if let Err(reason) = validate_credential(endpoint, settings.model_name(), &credential).await {
        discard_typed();
        eprintln!("Error: 憑證無效，moda 端點驗證失敗：{reason}；未寫入任何檔案。");
        process::exit(1);
    }

    let Some(path) = default_setup_token_path() else {
        discard_typed();
        eprintln!("Error: 無法判定 home 目錄；未寫入任何檔案。");
        process::exit(1);
    };
    if let Err(e) = save_credential(&path, &credential) {
        discard_typed();
        eprintln!("Error: 無法寫入憑證檔：{e}");
        process::exit(1);
    }
    // 確認訊息不含憑證本身（AC-079-02）。
    println!("已通過 moda 端點驗證，長效憑證已儲存至 {}（權限 0600）。", path.display());
}

/// 讀取憑證：stdin 為終端機時提示並以不回顯方式讀一行，否則讀整個 stdin。
fn read_credential() -> Option<String> {
    let mut stdin = std::io::stdin();
    if stdin.is_terminal() {
        return read_hidden();
    }
    let mut buf = String::new();
    stdin.read_to_string(&mut buf).ok()?;
    parse_credential(&buf)
}

/// 終端機輸入：確認回顯已關閉之後才提示（D-258）。讀到有效憑證後即還原終端，
/// 端點驗證期間 Ctrl+C 照常結束行程；其他結束方式都丟棄剩下的輸入。
fn read_hidden() -> Option<String> {
    let mut prompt = SecretPrompt::open(TIMEOUT).unwrap_or_else(|e| {
        eprintln!(
            "Error: 無法關閉終端回顯（{e}），繼續輸入會顯示憑證；未讀取輸入，未寫入任何檔案。\
             請改由 stdin 提供：ommd setup-token < 憑證檔"
        );
        process::exit(1);
    });
    let mut err = std::io::stderr();
    let answer = prompt.ask(&mut err, "請貼上 moda 簽發的長效憑證（輸入不回顯）：");
    prompt.end_line(&mut err, "");
    match answer {
        Answer::Line(line) => {
            let credential = parse_credential(&line)?;
            prompt.accept();
            Some(credential)
        }
        Answer::Interrupted => {
            drop(prompt); // process::exit 不會執行 Drop
            eprintln!("Error: 已取消（Ctrl-C）；未寫入任何檔案。");
            process::exit(130);
        }
        Answer::TimedOut => {
            drop(prompt);
            eprintln!("Error: 等待輸入逾時（5 分鐘）；未寫入任何檔案。");
            process::exit(1);
        }
        Answer::Unreadable | Answer::Closed => None,
    }
}

/// 去除前後空白；空字串或內含空白／控制字元（多行等）視為無效。
pub(crate) fn parse_credential(raw: &str) -> Option<String> {
    let cred = raw.trim();
    if cred.is_empty() || cred.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    Some(cred.to_string())
}

/// 以憑證呼叫 moda 端點 `GET /v1/models` 驗證（沿用現有端點設定與 reqwest
/// 預設 TLS 驗證，不降級，NFR-079-03）。任何非成功回應都視為無效（FR-079-03）。
async fn validate_credential(endpoint: String, model: String, credential: &str) -> Result<(), String> {
    let model = AnthropicModel::new(endpoint, Some(credential.to_string()), model);
    model
        .list_models()
        .await
        .map(|_| ())
        .map_err(|e| redact(&e.to_string(), credential))
}

/// 錯誤訊息中若出現憑證本身（例如端點回顯），一律遮蔽（NFR-079-01）。
pub(crate) fn redact(msg: &str, credential: &str) -> String {
    msg.replace(credential, "<redacted>")
}

/// 寫入憑證檔：目錄 0700、檔案建立時即 0600（無暫存檔殘留，NFR-079-02）。
pub(crate) fn save_credential(path: &std::path::Path, credential: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
        set_dir_permissions(dir);
    }
    let content = serde_json::to_string_pretty(&SetupTokenStore {
        version: 1,
        token: credential.to_string(),
        created_at: Utc::now().to_rfc3339(),
    })
    .map_err(std::io::Error::other)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    // Windows 無 POSIX 權限位元，略過 0600（D-040）。
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(path)?;
    #[cfg(unix)]
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    file.write_all(content.as_bytes())
}

/// `-p` 錯誤訊息：無其他認證來源、改用長效憑證且端點回 401 時，回傳失效提示；
/// 否則原樣回傳（FR-079-05／AC-079-04）。
pub(crate) fn describe_model_error(err: &anyhow::Error, settings: &Settings) -> String {
    if settings.uses_setup_token() && is_unauthorized(err) {
        return REVOKED_MESSAGE.to_string();
    }
    err.to_string()
}

pub(crate) fn is_unauthorized(err: &anyhow::Error) -> bool {
    oh_my_moda_model::http_status_of(err) == Some(401)
        || err.to_string().contains("returned HTTP 401")
}

/// setup-token 儲存檔路徑：`~/.ommd/token.json`（與 `auth login`
/// 的 `~/.moda/auth.json` 分離，FR-079-02）。
pub(crate) fn default_setup_token_path() -> Option<std::path::PathBuf> {
    oh_my_moda_config::credentials::setup_token_path()
}

/// `auth logout` 刪除本地憑證檔（FR-079-05）。回傳實際移除的檔案數（0 或 1）。
pub(crate) fn remove_setup_token_file() -> usize {
    let Some(path) = default_setup_token_path() else { return 0; };
    match std::fs::remove_file(&path) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

/// 確保 credential 目錄為 0700（Windows 無 POSIX 權限位元，略過，D-040）。
#[cfg(not(unix))]
fn set_dir_permissions(_dir: &std::path::Path) {}

/// 確保 credential 目錄為 0700。
#[cfg(unix)]
fn set_dir_permissions(dir: &std::path::Path) {
    if let Ok(meta) = std::fs::metadata(dir) {
        if meta.permissions().mode() & 0o777 != 0o700 {
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        }
    }
}

/// setup-token 儲存檔格式（value 為秘密，不輸出到任何日誌或遙測）。
#[derive(serde::Serialize)]
struct SetupTokenStore {
    version: u32,
    token: String,
    created_at: String, // RFC 3339
}

#[cfg(test)]
mod tests;
