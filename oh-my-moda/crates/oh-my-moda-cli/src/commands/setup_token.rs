use crate::*;
use chrono::Utc;
use rand::RngCore;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process;

/// `ommd setup-token`
///
/// 設定長效認證 token，供無法走互動式瀏覽器登入的環境（CI、腳本、
/// headless 主機）使用。需要 Claude 訂閱。
///
/// 長效 token 與 `auth login` 的短效 session 分離儲存（不同檔案），
/// 撤銷長效 token 不影響互動登入，反之亦然。
///
/// 無其他選項（僅 `-h, --help`）。
pub(crate) async fn run() {
    // FR-079-03 / AC-079-01：需要有效 Claude 訂閱；未訂閱時明確報錯，
    // 不得產生任何 token 檔案。
    if !subscription_active() {
        eprintln!("Error: setup-token requires a Claude subscription. No token was created.");
        process::exit(1);
    }

    // NFR-079-02：以安全亂數產生長效 token。
    let token = generate_token();

    // FR-079-04 / NFR-079-01：儲存於與 auth login 分離的檔案，權限 0600，
    // 僅屬於執行使用者；不以明文寫入日誌或環境變數傾印。
    let path = match default_setup_token_path() {
        Some(p) => p,
        None => {
            eprintln!("Error: cannot determine home directory; no token was created.");
            process::exit(1);
        }
    };

    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
        set_dir_permissions(dir);
    }

    let created_at = Utc::now().to_rfc3339();
    let content = serde_json::to_string_pretty(&SetupTokenStore {
        version: 1,
        token: token.clone(),
        created_at,
    })
    .expect("serialize setup-token store");

    let mut file = match std::fs::File::create(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error: cannot create token file: {e}; no token was created.");
            process::exit(1);
        }
    };
    // Windows 無 POSIX 權限位元，略過 chmod（D-040）。
    #[cfg(unix)]
    let _ = file.set_permissions(std::fs::Permissions::from_mode(0o600));
    if let Err(e) = write!(file, "{content}") {
        eprintln!("Error: cannot write token file: {e}; no token was created.");
        process::exit(1);
    }

    // FR-079-01：輸出可供後續設定使用的 token（僅印到 stdout，不進日誌）。
    println!("{token}");
}

/// 訂閱是否 active。ommd 不自行經營訂閱服務；以環境變數
/// `OMMD_CLAUDE_SUBSCRIPTION_ACTIVE`（1/true/yes）作為訂閱狀態來源，
/// 預設為未訂閱（fail-closed，FR-079-03）。
fn subscription_active() -> bool {
    match std::env::var("OMMD_CLAUDE_SUBSCRIPTION_ACTIVE") {
        Ok(v) => matches!(v.as_str(), "1" | "true" | "yes"),
        Err(_) => false,
    }
}

/// 產生以安全亂數為基礎的長效 token（NFR-079-02；32 bytes = 64 hex 字元）。
fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// setup-token 儲存檔路徑：`~/.ommd/token.json`（與 `auth login`
/// 的 `~/.moda/auth.json` 分離，FR-079-02；不與 `auth` 的
/// 憑證儲存層共用檔案）。
pub(crate) fn default_setup_token_path() -> Option<std::path::PathBuf> {
    std::env::home_dir().map(|home| home.join(".ommd").join("token.json"))
}

/// 讀取已儲存的長效 token，供非互動認證（`--print`）後援使用。
/// 不將 token 寫入任何日誌、錯誤訊息或遙測（NFR-079-04）。
pub(crate) fn load_setup_token() -> Option<String> {
    let path = default_setup_token_path()?;
    let data = std::fs::read_to_string(&path).ok()?;
    let store: SetupTokenStore = serde_json::from_str(&data).ok()?;
    (!store.token.is_empty()).then_some(store.token)
}

/// `auth logout` 撤銷時併同移除長效 token 檔（FR-079-05）。
/// 傳回實際移除的檔案數（0 或 1）；檔案不存在視為已撤銷。
pub(crate) fn remove_setup_token_file() -> usize {
    let Some(path) = default_setup_token_path() else { return 0; };
    match std::fs::remove_file(&path) {
        Ok(()) => 1,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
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
        let mode = meta.permissions().mode() & 0o777;
        if mode != 0o700 {
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        }
    }
}

/// setup-token 儲存檔格式（不輸出到任何日誌或遙測；value 為秘密）。
#[derive(serde::Serialize, serde::Deserialize)]
struct SetupTokenStore {
    version: u32,
    token: String,
    created_at: String, // RFC 3339
}

#[cfg(test)]
mod tests;
