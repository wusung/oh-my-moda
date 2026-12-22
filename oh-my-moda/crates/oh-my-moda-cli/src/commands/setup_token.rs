use crate::*;
use chrono::Utc;
use std::io::{BufRead, Read as _, Write as _};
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
pub(crate) async fn run() {
    let Some(credential) = read_credential() else {
        eprintln!("Error: 未讀到憑證（請以互動輸入或 stdin 提供 moda 簽發的長效憑證）；未寫入任何檔案。");
        process::exit(1);
    };

    // FR-079-03：只以 moda 端點回應判斷憑證有效性，不看任何本地旗標。
    let settings = load_settings(None, false, None, None);
    if let Err(reason) = validate_credential(&settings, &credential).await {
        eprintln!("Error: 憑證無效，moda 端點驗證失敗：{reason}；未寫入任何檔案。");
        process::exit(1);
    }

    let Some(path) = default_setup_token_path() else {
        eprintln!("Error: 無法判定 home 目錄；未寫入任何檔案。");
        process::exit(1);
    };
    if let Err(e) = save_credential(&path, &credential) {
        eprintln!("Error: 無法寫入憑證檔：{e}");
        process::exit(1);
    }
    // 確認訊息不含憑證本身（AC-079-02）。
    println!("已通過 moda 端點驗證，長效憑證已儲存至 {}（權限 0600）。", path.display());
}

/// 讀取憑證：stdin 為終端機時提示並以不回顯方式讀一行，否則讀整個 stdin。
fn read_credential() -> Option<String> {
    let stdin = std::io::stdin();
    let raw = if stdin.is_terminal() {
        eprint!("請貼上 moda 簽發的長效憑證（輸入不回顯）：");
        let _ = std::io::stderr().flush();
        read_line_no_echo().ok()?
    } else {
        let mut buf = String::new();
        stdin.lock().read_to_string(&mut buf).ok()?;
        buf
    };
    parse_credential(&raw)
}

/// 去除前後空白；空字串或內含空白／控制字元（多行等）視為無效。
pub(crate) fn parse_credential(raw: &str) -> Option<String> {
    let cred = raw.trim();
    if cred.is_empty() || cred.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    Some(cred.to_string())
}

/// 關閉終端機回顯讀一行，讀完（含失敗）一律還原終端機設定。
#[cfg(unix)]
fn read_line_no_echo() -> std::io::Result<String> {
    use std::os::fd::AsRawFd;
    let fd = std::io::stdin().as_raw_fd();
    // SAFETY: termios 為純資料結構；tcgetattr／tcsetattr 只讀寫該結構與 fd 屬性。
    let mut term: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(fd, &mut term) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let original = term;
    term.c_lflag &= !libc::ECHO;
    term.c_lflag |= libc::ECHONL;
    unsafe { libc::tcsetattr(fd, libc::TCSANOW, &term) };
    let mut line = String::new();
    let result = std::io::stdin().lock().read_line(&mut line);
    unsafe { libc::tcsetattr(fd, libc::TCSANOW, &original) };
    result.map(|_| line)
}

/// 非 unix（Windows）：以 crossterm raw mode 讀按鍵，不回顯；Enter 結束，
/// 讀完（含失敗）一律離開 raw mode（D-040）。
#[cfg(not(unix))]
fn read_line_no_echo() -> std::io::Result<String> {
    use crossterm::event::{read, Event, KeyCode, KeyEventKind, KeyModifiers};
    crossterm::terminal::enable_raw_mode()?;
    let mut line = String::new();
    let result = loop {
        match read() {
            Ok(Event::Key(k)) if k.kind != KeyEventKind::Release => match k.code {
                KeyCode::Enter => break Ok(()),
                KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    line.clear();
                    break Ok(());
                }
                KeyCode::Char(c) => line.push(c),
                KeyCode::Backspace => {
                    line.pop();
                }
                _ => {}
            },
            Ok(Event::Paste(text)) => line.push_str(&text),
            Ok(_) => {}
            Err(e) => break Err(e),
        }
    };
    let _ = crossterm::terminal::disable_raw_mode();
    eprintln!();
    result.map(|_| line)
}

/// 以憑證呼叫 moda 端點 `GET /v1/models` 驗證（沿用現有端點設定與 reqwest
/// 預設 TLS 驗證，不降級，NFR-079-03）。任何非成功回應都視為無效（FR-079-03）。
async fn validate_credential(settings: &Settings, credential: &str) -> Result<(), String> {
    let model = AnthropicModel::new(
        settings.model_endpoint_or_default(),
        Some(credential.to_string()),
        settings.model_name(),
    );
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
    let using_setup_token = settings.model_api_key().is_none() && load_setup_token().is_some();
    if using_setup_token && is_unauthorized(err) {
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
    std::env::home_dir().map(|home| home.join(".ommd").join("token.json"))
}

/// 讀取已儲存的長效憑證，供無其他認證來源時的非互動認證使用（AC-079-03）。
pub(crate) fn load_setup_token() -> Option<String> {
    let path = default_setup_token_path()?;
    let data = std::fs::read_to_string(&path).ok()?;
    let store: SetupTokenStore = serde_json::from_str(&data).ok()?;
    (!store.token.is_empty()).then_some(store.token)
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
#[derive(serde::Serialize, serde::Deserialize)]
struct SetupTokenStore {
    version: u32,
    token: String,
    created_at: String, // RFC 3339
}

#[cfg(test)]
mod tests;
