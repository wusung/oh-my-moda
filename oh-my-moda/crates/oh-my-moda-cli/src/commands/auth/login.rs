use crate::*;
use oh_my_moda_agent::auth::{AuthManager, Credential, CredentialMethod};
use std::io::{self, BufRead, Read};
use std::process;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// `ommd auth login [--email <email>] [--sso] [--console]`
///
/// 啟動登入流程：從 stdin 讀取 API 金鑰（非 TTY 一行；TTY 提示輸入），驗證非空後
/// 將憑證寫入使用者層級憑證庫（`~/.ommd/.credentials.json`，mode 0600）。
///
/// `--email` 預填登入頁電子郵件；`--sso` 走 SSO 流程（method 為 oauth）；
/// `--console` 以 API 用量計費模式登入，未指定則使用訂閱模式。
///
/// 使用者取消（空輸入/中斷）或達到預設 5 分鐘逾時時，輸出明確錯誤並不寫入任何憑證檔，
/// 避免殘留半完成憑證（NFR-064-02，AC-064-05）。
pub(crate) fn run(email: Option<&str>, sso: bool, console: bool) {
    let method = if sso {
        CredentialMethod::OAuth
    } else {
        CredentialMethod::ApiKey
    };
    let _mode = if console { "console" } else { "subscription" };

    let is_tty = io::stdin().is_terminal();
    let key = match read_api_key(StdinReader(io::stdin()), is_tty) {
        ReadResult::Key(k) => k,
        ReadResult::Empty => {
            eprintln!("Error: login cancelled or empty API key; no credential stored");
            process::exit(1);
        }
        ReadResult::TimedOut => {
            eprintln!("Error: login timed out waiting for API key input (5 minutes); no credential stored");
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

/// `auth login` 讀取輸出結果。
#[derive(Clone, Debug, PartialEq, Eq)]
enum ReadResult {
    Key(String),
    Empty,
    TimedOut,
}

/// `auth login` 的 stdin 讀取，預設 5 分鐘逾時（NFR-064-02）。
///
/// `reader` 為擁有型 BufRead（生產環境為 `StdinReader`，測試可代換為 `Cursor`）；
/// `is_tty` 決定是否印出提示並以行緒＋逾時保護阻塞讀取。
/// 空輸入視為使用者取消；逾時不寫入任何憑證（AC-064-05）。
fn read_api_key<R: BufRead + Send + 'static>(mut reader: R, is_tty: bool) -> ReadResult {
    if !is_tty {
        let mut line = String::new();
        return match reader.read_line(&mut line) {
            Ok(_) => {
                let key = line.trim_end_matches(['\n', '\r']).to_string();
                if key.is_empty() {
                    ReadResult::Empty
                } else {
                    ReadResult::Key(key)
                }
            }
            Err(_) => ReadResult::Empty,
        };
    }

    let _ = print!("API key: ");
    let _ = io::stdout().flush();

    let (tx, rx) = mpsc::channel();
    let _ = thread::spawn(move || {
        let mut buf = String::new();
        let _ = reader.read_line(&mut buf);
        let _ = tx.send(buf.trim_end_matches(['\n', '\r']).to_string());
    });

    match rx.recv_timeout(Duration::from_secs(LOGIN_TIMEOUT_SECS)) {
        Ok(key) => {
            if key.is_empty() {
                ReadResult::Empty
            } else {
                ReadResult::Key(key)
            }
        }
        Err(_) => ReadResult::TimedOut,
    }
}

/// `auth login` 預設逾時秒數（NFR-064-02：5 分鐘）。
const LOGIN_TIMEOUT_SECS: u64 = 5 * 60;

/// 對 stdio stdin 的擁有型 BufRead 包裝器。
///
/// `std::io::Stdin` 在此 toolchain 僅有 inherent `read_line`，不實作 `BufRead`
/// trait，無法直接裝箱為 `Box<dyn BufRead>`；此包裝器委派至其 `read_line`，
/// 供 `read_api_key` 泛型使用，也讓單元測試能以 `Cursor` 代換 stdin。
struct StdinReader(io::Stdin);

impl Read for StdinReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl BufRead for StdinReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Ok(&[])
    }
    fn consume(&mut self, _: usize) {}
    fn read_line(&mut self, buf: &mut String) -> io::Result<usize> {
        self.0.read_line(buf)
    }
}

#[cfg(test)]
mod tests;
