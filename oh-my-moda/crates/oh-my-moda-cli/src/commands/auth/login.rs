use crate::*;
use oh_my_moda_agent::auth::{AuthManager, Credential, CredentialMethod};
use oh_my_moda_agent::device_code_flow::DeviceCodeFlowHandler;
use oh_my_moda_config::settings::Settings;
use std::io::{self, BufRead, Read};
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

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

    let is_tty = io::stdin().is_terminal();
    let provider = resolve_login_provider(provider, is_tty);

    let key = if is_tty {
        read_tty_key(&provider)
    } else {
        read_stdin_key()
    };

    let mut mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: 無法開啟憑證庫：{e}");
            process::exit(1);
        }
    };

    println!("已登入提供者 '{provider}'（方式：api-key）");

    let created_at = chrono::Utc::now().to_rfc3339();
    let credential = Credential {
        provider,
        method,
        account: email.map(|e| e.to_string()),
        expires_at: None,
        created_at,
        value: key,
    };

    if let Err(e) = mgr.upsert(credential) {
        eprintln!("Error: 儲存憑證失敗：{e}");
        process::exit(1);
    }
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

/// 解析登入提供者：給了非空字串即用；TTY 下未給則互動選擇，非 TTY 未給則預設 `moda`。
fn resolve_login_provider(provider: Option<&str>, is_tty: bool) -> String {
    match provider {
        Some(p) if !p.is_empty() => p.to_string(),
        Some(_) => {
            eprintln!("Error: --provider 不得為空字串");
            process::exit(1);
        }
        None => {
            if is_tty {
                select_provider_interactive()
            } else {
                DEFAULT_PROVIDER.to_string()
            }
        }
    }
}

/// TTY 下以不回顯提示讀入 API 金鑰；使用者取消（Ctrl-C）輸出明確訊息並以 130 結束，不寫憑證（AC-064-05）。
fn read_tty_key(provider: &str) -> String {
    // FR-221-02：TTY 下顯示不回顯的輸入提示（提示寫到 stderr，不混入 stdout）。
    eprint!("{}", secret_prompt(provider));
    let _ = io::stderr().flush();
    match read_secret_with_timeout() {
        ReadResult::Key(k) => k,
        ReadResult::Empty => {
            eprintln!("Error: 登入取消：未輸入 API 金鑰，未儲存任何憑證");
            process::exit(1);
        }
        ReadResult::TimedOut => {
            eprintln!("Error: 登入逾時（5 分鐘）：等待 API 金鑰輸入，未儲存任何憑證");
            process::exit(1);
        }
        ReadResult::Interrupted => {
            // with_echo_disabled 已在 read 返回時還原終端回顯；這裡輸出明確訊息並以 130 結束（AC-064-05）。
            eprintln!("Error: 登入取消（Ctrl-C），未儲存任何憑證");
            process::exit(130);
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

/// 第一階段可供選擇的登入提供者（FR-221-02）：`moda` 排第一且為預設。
/// 第二階段（M3-M6）增至 github-copilot／openai／gitlab／xai。
const PROVIDERS: &[&str] = &["moda"];
const DEFAULT_PROVIDER: &str = "moda";
const DEFAULT_PROVIDER_INDEX: usize = 0;
/// NFR-221-03：登入流程預設 5 分鐘逾時。
const LOGIN_TIMEOUT_SECS: u64 = 5 * 60;

/// TTY 下互動選擇提供者；列出清單後讀一行，空白輸入即預設 `moda`。
fn select_provider_interactive() -> String {
    println!("可用的登入提供者：");
    for (i, p) in PROVIDERS.iter().enumerate() {
        let mark = if *p == DEFAULT_PROVIDER { "（預設）" } else { "" };
        println!("  {}. {}{}", i + 1, p, mark);
    }
    print!("選擇提供者 [{}]: ", DEFAULT_PROVIDER_INDEX + 1);
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        process::exit(1);
    }
    match parse_provider_selection(input.trim()) {
        Ok(idx) => PROVIDERS[idx].to_string(),
        Err(()) => {
            eprintln!("Error: 無效的提供者選擇");
            process::exit(1);
        }
    }
}

/// 將使用者輸入解析為 `PROVIDERS` 索引；空白輸入回傳預設索引（可單元測試）。
pub(crate) fn parse_provider_selection(input: &str) -> Result<usize, ()> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(DEFAULT_PROVIDER_INDEX);
    }
    let n: usize = trimmed.parse().map_err(|_| ())?;
    if n >= 1 && n <= PROVIDERS.len() {
        Ok(n - 1)
    } else {
        Err(())
    }
}

/// TTY 登入時的金鑰輸入提示（FR-221-02；可單元測試）。
pub(crate) fn secret_prompt(provider: &str) -> String {
    format!("貼上 {provider} 的 API 金鑰（輸入不會顯示，Enter 送出，Ctrl-C 取消）：")
}

/// TTY 下以不回顯的提示讀入 API 金鑰，預設 5 分鐘逾時（NFR-221-03）。
/// 讀取期間攔截 SIGINT（Ctrl-C 取消）：讀取被中斷時回傳 `ReadResult::Interrupted`，
/// 呼叫端輸出明確取消訊息並以 130 結束，不寫入任何憑證（AC-064-05）。
#[cfg(unix)]
fn read_secret_with_timeout() -> ReadResult {
    SIGINT_RECEIVED.store(false, Ordering::SeqCst);
    install_sigint_handler();

    let (tx, rx) = mpsc::channel();
    let _ = thread::spawn(move || {
        let line = with_echo_disabled(|| {
            let mut buf = String::new();
            let _ = io::stdin().read_line(&mut buf);
            buf.trim_end_matches(['\n', '\r']).to_string()
        });
        eprintln!(); // ECHO 關閉時 Enter 不換行，補上換行
        let _ = tx.send(line);
    });

    let result = match rx.recv_timeout(Duration::from_secs(LOGIN_TIMEOUT_SECS)) {
        Ok(key) => {
            if key.is_empty() {
                if SIGINT_RECEIVED.load(Ordering::SeqCst) {
                    ReadResult::Interrupted
                } else {
                    ReadResult::Empty
                }
            } else {
                ReadResult::Key(key)
            }
        }
        Err(_) => ReadResult::TimedOut,
    };

    restore_sigint_handler();
    result
}

/// 非 Unix 平台：無終端訊號概念，維持原本行為。
#[cfg(not(unix))]
fn read_secret_with_timeout() -> ReadResult {
    let (tx, rx) = mpsc::channel();
    let _ = thread::spawn(move || {
        let mut buf = String::new();
        let _ = io::stdin().read_line(&mut buf);
        let line = buf.trim_end_matches(['\n', '\r']).to_string();
        eprintln!();
        let _ = tx.send(line);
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

/// 全域旗標：SIGINT 是否已在讀取期間到達。
static SIGINT_RECEIVED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
use std::sync::Mutex;
#[cfg(unix)]
static OLD_SIGINT: Mutex<Option<libc::sigaction>> = Mutex::new(None);

#[cfg(unix)]
extern "C" fn sigint_handler(_signo: libc::c_int) {
    SIGINT_RECEIVED.store(true, Ordering::SeqCst);
}

#[cfg(unix)]
fn install_sigint_handler() {
    use libc::{sigaction, sigemptyset, SIGINT};
    unsafe {
        let mut old: libc::sigaction = std::mem::zeroed();
        let mut new: libc::sigaction = std::mem::zeroed();
        new.sa_sigaction = sigint_handler as usize;
        let _ = sigemptyset(&mut new.sa_mask);
        new.sa_flags = 0; // 不設 SA_RESTART，讓阻塞的 read 被訊號中斷
        let _ = sigaction(SIGINT, &new, &mut old);
        *OLD_SIGINT.lock().unwrap() = Some(old);
    }
}

#[cfg(unix)]
fn restore_sigint_handler() {
    use libc::{sigaction, SIGINT};
    unsafe {
        if let Some(old) = OLD_SIGINT.lock().unwrap().take() {
            let _ = sigaction(SIGINT, &old, std::ptr::null_mut());
        }
    }
}

#[cfg(not(unix))]
fn install_sigint_handler() {}

#[cfg(not(unix))]
fn restore_sigint_handler() {}

/// 在 TTY 上暫時關閉 ECHO 再執行 f，結束後回復（不回顯秘密輸入）；非 Unix 平台直接執行。
#[cfg(unix)]
fn with_echo_disabled<F: FnOnce() -> String>(f: F) -> String {
    use libc::{tcgetattr, tcsetattr, TCSANOW};
    unsafe {
        let mut old: libc::termios = std::mem::zeroed();
        if tcgetattr(libc::STDIN_FILENO, &mut old) != 0 {
            return f();
        }
        let mut new = old;
        new.c_lflag &= !libc::ECHO;
        let _ = tcsetattr(libc::STDIN_FILENO, TCSANOW, &new);
        let out = f();
        let _ = tcsetattr(libc::STDIN_FILENO, TCSANOW, &old);
        out
    }
}

#[cfg(not(unix))]
fn with_echo_disabled<F: FnOnce() -> String>(f: F) -> String {
    f()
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
