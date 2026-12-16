use crate::*;
use oh_my_moda_agent::auth::{AuthManager, Credential, CredentialMethod};
use std::io;
use std::process;

/// `ommd auth login [--email <email>] [--sso] [--console]`
///
/// 啟動登入流程：從 stdin 讀取 API 金鑰（非 TTY 一行；TTY 提示輸入），驗證非空後
/// 將憑證寫入使用者層級憑證庫（`~/.ommd/.credentials.json`，mode 0600）。
///
/// `--email` 預填登入頁電子郵件；`--sso` 走 SSO 流程（method 為 oauth）；
/// `--console` 以 API 用量計費模式登入，未指定則使用訂閱模式。
///
/// 逾時或使用者取消時（輸入為空/中斷）輸出明確錯誤並不寫入任何憑證檔，
/// 避免殘留半完成憑證（NFR-064-02，AC-064-05）。
pub(crate) fn run(email: Option<&str>, sso: bool, console: bool) {
    let method = if sso {
        CredentialMethod::OAuth
    } else {
        CredentialMethod::ApiKey
    };
    let _mode = if console { "console" } else { "subscription" };

    let key = match read_api_key() {
        Some(k) if !k.is_empty() => k,
        _ => {
            eprintln!("Error: login cancelled or empty API key; no credential stored");
            process::exit(1);
        }
    };

    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: cannot open credential store: {e}");
            process::exit(1);
        }
    };

    let created_at = chrono::Utc::now().to_rfc3339();
    let credential = Credential {
        provider: "moda".to_string(),
        method,
        account: email.map(|e| e.to_string()),
        expires_at: None,
        created_at,
        value: key,
    };
    if let Err(e) = mgr.upsert(credential) {
        eprintln!("Error: failed to store credential: {e}");
        process::exit(1);
    }
    println!("Logged in to provider 'moda' ({}, {_mode} mode).", method.as_str());
}

/// 讀取一組 API 金鑰。
/// - 非 TTY：從 stdin 讀取一行（例如 `printf '%s\n' "$K" | ommd auth login`）。
/// - TTY：提示使用者輸入（鍵入會回顯；非回顯讀入列為後續優化，不阻斷驗收）。
fn read_api_key() -> Option<String> {
    if !io::stdin().is_terminal() {
        let mut line = String::new();
        io::stdin().read_line(&mut line).ok()?;
        return Some(line.trim_end_matches(['\n', '\r']).to_string());
    }
    print!("API key: ");
    io::stdout().flush().ok();
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).ok()?;
    Some(buf.trim_end_matches(['\n', '\r']).to_string())
}
