use crate::*;
use oh_my_moda_agent::auth::{AuthManager, Credential, CredentialMethod};
use oh_my_moda_agent::device_code_flow::DeviceCodeFlowHandler;
use oh_my_moda_agent::slash_commands::login::PROVIDERS;
use oh_my_moda_config::settings::Settings;
use super::chatgpt::Finished;
use oh_my_moda_ui::secret_prompt::{Ask, SecretPrompt};
use std::io::{self, BufRead, Read};
use std::process;
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

mod secret_input;

/// `ommd auth login [--provider <id>] [--method <api-key|oauth|device>] [--email <email>] [--sso] [--console]`
///
/// 第一階段（M0-M2）：僅支援 `api-key` 方式，預設 provider 為 `moda`。
/// - TTY 且未給 `--provider`：列出可選 provider（`moda` 排第一、Enter 預設），再以不回顯提示讀入 API 金鑰。
/// - 非 TTY：從 stdin 讀一行（`printf '%s\n' "$KEY" | ommd auth login --provider moda`）。
/// `--email <email>` 預填電子郵件並儲存於憑證 account 欄位（REQ-064 FR-064-02）；`--sso` 與
/// `--console` 在第一階段仍以 api-key 方式執行，後續階段才接端點 OAuth/Console 流程。
/// 不得以命令列參數傳入金鑰（argv 會出現在 `ps` 與 shell history）。
///
/// 使用者取消（空輸入/中斷）或達到預設 5 分鐘逾時時，輸出明確錯誤並不寫入任何憑證檔，
/// 避免殘留半完成憑證（NFR-221-03，AC-221-08）。
///
/// 再次登入同一 provider 會覆寫既有憑證（等於「更新」，FR-221-02）。
pub(crate) async fn run(
    provider: Option<&str>,
    method: Option<&str>,
    email: Option<&str>,
    sso: bool,
    console: bool,
) {
    let method_given = method.is_some();
    let method = resolve_login_method(method);

    // REQ-252：IdP 設備碼登入（company sign-in via device management）。
    if method == CredentialMethod::Device {
        return run_device_login().await;
    }

    // 第一階段僅支援 api-key；--sso／--console 旗標先不拒絕，以 api-key 方式繼續，
    // 端點 OAuth/Console 流程於 M3-M6 實作（REQ-064 FR-064-02／03）。
    if sso || console {
        eprintln!("注意：第一階段僅支援 api-key 登入（--sso／--console 將於 M3-M6 實作），此次以 api-key 方式繼續。");
    }

    if provider == Some("") {
        eprintln!("Error: --provider 不得為空字串");
        process::exit(1);
    }
    if !io::stdin().is_terminal() {
        let provider = provider.unwrap_or(PROVIDERS[0]);
        return store(provider, method, email, read_stdin_key(), None);
    }
    match secret_input::read(provider) {
        Some((provider, key, prompt)) => store(&provider, method, email, key, Some(prompt)),
        None => {
            // 選了 ChatGPT：旗標檢查在此條路徑執行，再轉成結束碼。
            if method_given || sso || console {
                eprintln!("Error: --provider chatgpt 不支援 --method、--sso、--console");
                process::exit(1);
            }
            chatgpt_login_exit(email).await;
        }
    }
}

/// 呼叫 `chatgpt::login` 並轉成行程結束碼：`Interrupted` → 130，其他錯誤 → 1，成功 → 0。
async fn chatgpt_login_exit(email: Option<&str>) -> ! {
    match super::chatgpt::login(email).await {
        Ok(Finished::Done) => process::exit(0),
        Ok(Finished::Interrupted) => {
            eprintln!("登入取消（Ctrl-C），未變更任何帳號");
            process::exit(130);
        }
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    }
}

/// 寫入憑證庫。`prompt` 持有到儲存成功為止：失敗時先還原終端、丟棄剩下的輸入再結束行程。
fn store(provider: &str, method: CredentialMethod, email: Option<&str>, key: String, prompt: Option<SecretPrompt>) {
    let credential = Credential {
        provider: provider.to_string(),
        method,
        account: email.map(|e| e.to_string()),
        expires_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        value: key,
    };
    let saved = AuthManager::new()
        .map_err(|e| format!("無法開啟憑證庫：{e}"))
        .and_then(|mut mgr| mgr.upsert(credential).map_err(|e| format!("儲存憑證失敗：{e}")));
    if let Err(e) = saved {
        drop(prompt); // process::exit 不會執行 Drop
        eprintln!("Error: {e}");
        process::exit(1);
    }
    if let Some(mut prompt) = prompt {
        prompt.accept();
    }
    println!("已登入提供者 '{provider}'（方式：api-key）");
}

/// `ommd auth login --method device`：IdP 設備碼登入（REQ-252 FR-252-02／03）。
async fn run_device_login() {
    let settings = match Settings::load() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: 載入設定失敗：{e}");
            process::exit(1);
        }
    };
    let handler = DeviceCodeFlowHandler::new(Arc::new(settings));
    match handler.run().await {
        Ok(()) => println!("已登入提供者 'moda'（方式：device）"),
        Err(e) => {
            eprintln!("Error: 裝置碼登入失敗：{e}");
            process::exit(1);
        }
    }
}

/// 解析 `--method`；oauth 尚未實作，直接結束行程（第一階段僅支援 api-key）。
fn resolve_login_method(method: Option<&str>) -> CredentialMethod {
    match method {
        None | Some("api-key") => CredentialMethod::ApiKey,
        Some("oauth") => {
            eprintln!(
                "Error: --method {} 尚未實作（第一階段僅支援 api-key；M3-M6 排入第二階段），請使用 --method api-key",
                method.unwrap()
            );
            process::exit(1);
        }
        Some("device") => CredentialMethod::Device, // REQ-252 / M6：IdP 設備碼登入（device_code_flow.rs）
        Some(m) => {
            eprintln!("Error: 未知登入方式 '{m}'（預期 api-key｜oauth｜device）");
            process::exit(1);
        }
    }
}

/// 非 TTY 從 stdin 讀一行當 API 金鑰；輸入結束或空輸入皆視為使用者取消，不寫憑證。
fn read_stdin_key() -> String {
    let reader = StdinReader(io::stdin());
    match read_stdin_with_timeout(reader, LOGIN_TIMEOUT_SECS) {
        ReadResult::Key(k) => k,
        ReadResult::Empty | ReadResult::Interrupted => {
            eprintln!("Error: 登入取消：未從 stdin 讀取到 API 金鑰（輸入已結束），未儲存任何憑證");
            process::exit(1);
        }
        ReadResult::TimedOut => {
            eprintln!("Error: 登入逾時（5 分鐘）：等待 stdin API 金鑰輸入，未儲存任何憑證");
            process::exit(1);
        }
    }
}

/// NFR-221-03：登入流程預設 5 分鐘逾時。
const LOGIN_TIMEOUT_SECS: u64 = 5 * 60;

/// TTY 登入時的金鑰輸入提示（FR-221-02；可單元測試）。
pub(crate) fn secret_prompt(provider: &str) -> String {
    format!("貼上 {provider} 的 API 金鑰（輸入不會顯示，Enter 送出，Ctrl-C 取消）：")
}

/// `auth login` 讀取輸出結果。
#[derive(Clone, Debug, PartialEq, Eq)]
enum ReadResult {
    Key(String),
    Empty,
    TimedOut,
    Interrupted, // TTY 讀取期間收到 SIGINT（Ctrl-C 取消）
}

/// `auth login` 的 stdin 讀取（非 TTY：讀一行，無逾時；`reader` 生產環境為 `StdinReader`，
/// 單元測試可代換為 `Cursor`）。空輸入視為使用者取消。
fn read_api_key<R: BufRead>(mut reader: R, _is_tty: bool) -> ReadResult {
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(_) => {
            let key = line.trim_end_matches(['\n', '\r']).to_string();
            if key.is_empty() {
                ReadResult::Empty
            } else {
                ReadResult::Key(key)
            }
        }
        Err(_) => ReadResult::Empty,
    }
}

/// 非 TTY stdin 讀取：於子執行緒讀取一行，預設 5 分鐘逾時（NFR-064-02）。
/// 逾時或輸入結束（使用者取消）皆不寫入任何憑證。
fn read_stdin_with_timeout<R: BufRead + Send + 'static>(reader: R, secs: u64) -> ReadResult {
    let (tx, rx) = mpsc::channel();
    let _ = thread::spawn(move || {
        let _ = tx.send(read_api_key(reader, false));
    });
    match rx.recv_timeout(Duration::from_secs(secs)) {
        Ok(ReadResult::Empty) => ReadResult::Empty,
        Ok(key) => key,
        Err(_) => ReadResult::TimedOut,
    }
}

/// 對 stdio stdin 的擁有型 BufRead 包裝器。
///
/// `std::io::Stdin` 在此 toolchain 僅有 inherent `read_line`，不實作 `BufRead`
/// trait；此包裝器委派至其 `read_line`。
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
