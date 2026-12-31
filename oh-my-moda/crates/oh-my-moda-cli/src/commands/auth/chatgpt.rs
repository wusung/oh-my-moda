//! `ommd auth login --provider chatgpt` / `auth logout` / `auth status` 的 ChatGPT 分支（REQ-324，第 2 張 2a）。
//!
//! 儲存目錄用家目錄下的 `.ommd`，與 `auth/store.rs` 取得路徑的方式相同；
//! 帳號存在 `~/.ommd/.chatgpt.json`，不放進 `.credentials.json`。

use oh_my_moda_agent::auth::chatgpt::{Account, Endpoints, Login, LoginError, SignOut, Store, sign_out_all};
use oh_my_moda_agent::auth::store::default_store_path;
use oh_my_moda_agent::terminal_text::for_stdout;
use oh_my_moda_ui::secret_prompt::{Answer, SecretPrompt, TIMEOUT};
use anyhow::{Context, Result, anyhow};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::oneshot;

/// `auth logout` 彙總結果。
pub(crate) struct Summary {
    pub(crate) total: usize,
    pub(crate) unconfirmed: usize,
}

/// 登出全部 ChatGPT 帳號。
pub(crate) async fn logout_all() -> Result<Summary> {
    let dir = store_dir()?;
    let store = Store::at(&dir);
    let results = sign_out_all(&store, &Endpoints::official()).await;
    let unconfirmed = results.iter().filter(|r| matches!(r, SignOut::Unconfirmed)).count();
    let total = results.len();
    if unconfirmed > 0 {
        eprintln!("遠端撤銷未確認，可在 ChatGPT 設定中斷開 ommd。");
    }
    if total == 0 {
        println!("已是登出狀態");
    } else {
        println!("已登出全部 ChatGPT 帳號");
    }
    Ok(Summary { total, unconfirmed })
}

/// ChatGPT 帳號的輕量檢視（不含任何 token）。
pub(crate) struct AccountView {
    pub(crate) account: Option<String>,
    pub(crate) active: bool,
    pub(crate) signed_in: bool,
}

/// `ommd auth login --provider chatgpt`：一次互動登入。
pub(crate) async fn login(email: Option<&str>) -> Result<()> {
    let dir = store_dir()?;
    let store = Store::at(&dir);
    let saved = store.load().context("無法讀取 ChatGPT 帳號檔")?;
    let accounts: Vec<Account> = saved.accounts().to_vec();
    let active = saved.active();
    let is_tty = std::io::stdin().is_terminal();

    // 裁決 3／4：選擇要登入的帳號。
    let returning = select_account(&accounts, active, email.as_deref(), is_tty)?;

    // 沒有帳號庫的任何帳號：首次說明在登入成功後才顯示（裁決 11）。
    let first_time = accounts.is_empty();

    let account = login_flow(&store, returning.as_ref(), is_tty).await?;
    let label = account_label(&account);

    if returning.is_some() && active_is(&account, &active) {
        println!("已切換到 ChatGPT 帳號 {label}");
    } else {
        println!("已登入 ChatGPT 帳號 {label}");
    }

    if first_time {
        eprintln!("符合條件的請求會使用你的 ChatGPT 訂閱額度，對話內容會送到 OpenAI。用量在 https://chatgpt.com/settings/usage 管理。");
    }
    Ok(())
}

/// 登出全部 ChatGPT 帳號。
pub(crate) fn logout_all() -> Result<Summary> {
    let dir = store_dir()?;
    let store = Store::at(&dir);
    let runtime = tokio::runtime::Runtime::new().context("無法建立執行階段")?;
    let results = runtime.block_on(sign_out_all(&store, &Endpoints::official()));
    let unconfirmed = results.iter().filter(|r| matches!(r, SignOut::Unconfirmed)).count();
    let total = results.len();
    if unconfirmed > 0 {
        eprintln!("遠端撤銷未確認，可在 ChatGPT 設定中斷開 ommd。");
    }
    if total == 0 {
        println!("已是登出狀態");
    } else {
        println!("已登出全部 ChatGPT 帳號");
    }
    Ok(Summary { total, unconfirmed })
}

/// 列出全部 ChatGPT 帳號的檢視。
pub(crate) fn accounts() -> Vec<AccountView> {
    let Ok(dir) = store_dir() else { return Vec::new() };
    let store = Store::at(&dir);
    let Ok(saved) = store.load() else {
        eprintln!("Warning: 無法讀取 ChatGPT 帳號檔");
        return Vec::new();
    };
    let active = saved.active();
    saved
        .accounts()
        .iter()
        .map(|a| AccountView {
            account: a.email.clone(),
            active: active.map(|ac| ac.client_id == a.client_id && ac.subject == a.subject).unwrap_or(false),
            signed_in: a.tokens.is_some(),
        })
        .collect()
}

/// `auth/store.rs` 的儲存目錄（`~/.ommd`）下的 ChatGPT 帳號目錄。
fn store_dir() -> Result<PathBuf> {
    default_store_path()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .ok_or_else(|| anyhow!("無法確認 ommd 儲存目錄"))
}

/// 選擇要登入的帳號；`None` 代表新增帳號。
fn select_account(
    accounts: &[Account],
    active: Option<&Account>,
    email: Option<&str>,
    is_tty: bool,
) -> Result<Option<Account>> {
    if accounts.is_empty() {
        return Ok(None);
    }
    if is_tty {
        // 裁決 3：列出選單，Enter 預設使用中的帳號。
        eprintln!("既有的 ChatGPT 帳號：");
        for (i, a) in accounts.iter().enumerate() {
            let active_mark = active.map(|ac| ac.client_id == a.client_id && ac.subject == a.subject).unwrap_or(false);
            let signed_in = a.tokens.is_some();
            let label = account_label(a);
            eprintln!("  {}. {}{}{}", i + 1, label, if active_mark { " (active)" } else { "" }, if !signed_in { " (signed out)" } else { "" });
        }
        eprintln!("  {}. 新增帳號", accounts.len() + 1);
        eprint!("預設使用中的帳號（Enter）：");
        io::stderr().flush().ok();
        let mut input = String::new();
        io::stdin().lock().read_line(&mut input).ok();
        let input = input.trim();
        if input.is_empty() {
            return Ok(active.cloned());
        }
        match input.parse::<usize>() {
            Ok(n) if n >= 1 && n <= accounts.len() => return Ok(Some(accounts[n - 1].clone())),
            Ok(_) if n == accounts.len() + 1 => return Ok(None),
            _ => eprintln!("輸入不正確，使用預設帳號。"),
        }
        return Ok(active.cloned());
    }
    // 裁決 4：非終端。
    if let Some(email) = email {
        let matched: Vec<&Account> = accounts.iter().filter(|a| a.email.as_deref() == Some(email)).collect();
        if matched.len() == 1 {
            return Ok(Some(matched[0].clone()));
        }
    }
    Ok(active.cloned())
}

/// 先監聽、給網址，等回呼或貼上，換取 token 並保存。
async fn login_flow(store: &Store, returning: Option<&Account>, is_tty: bool) -> Result<Account> {
    let mut login = Login::start(store, returning)
        .await
        .context(LoginError::Listen("無法綁定本機埠".to_string()))?;
    let url = login.url().to_string();
    let port = login.port();

    // 裁決 6：是否自動開啟瀏覽器。
    let should_open = should_open_browser();
    if should_open {
        if let Err(e) = open_browser_direct(&url) {
            eprintln!("無法啟動瀏覽器：{e}");
            print_browser_alternatives(port, true);
        }
    } else {
        print_browser_alternatives(port, false);
    }
    println!("{url}");

    // 裁決 7：終端時可貼上回呼網址（輸入不回顯）；非終端不貼上。
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let (tx, rx) = oneshot::channel::<String>();
    let mut paste_handle: Option<std::thread::JoinHandle<()>> = None;
    let pasted_future: Box<dyn std::future::Future<Output = String> + Unpin + Send> = if is_tty {
        let stop = stop.clone();
        let handle = std::thread::spawn(move || {
            let mut prompt = match SecretPrompt::open(TIMEOUT) {
                Ok(p) => p,
                Err(_) => { let _ = tx.send(String::new()); return; }
            };
            let ans = prompt.ask_until(&mut io::stderr(), "貼上授權回呼網址（輸入不會顯示，空白行忽略）：", &stop);
            let text = match ans {
                Some(Answer::Line(s)) if !s.trim().is_empty() => s,
                _ => String::new(),
            };
            let _ = tx.send(text);
            drop(prompt);
        });
        paste_handle = Some(handle);
        Box::pin(async move { rx.await.unwrap_or_default() })
    } else {
        Box::pin(std::future::pending::<String>())
    };

    let result = tokio::time::timeout(Duration::from_secs(5 * 60), login.finish(store, &Endpoints::official(), pasted_future)).await;
    stop.store(true, Ordering::SeqCst);
    if let Some(handle) = paste_handle.take() {
        let _ = handle.join();
    }

    match result {
        Ok(Ok(account)) => Ok(account),
        Ok(Err(e)) => Err(anyhow!("{e}")),
        Err(_) => Err(anyhow!("登入逾時（5 分鐘）")),
    }
}

fn should_open_browser() -> bool {
    if std::env::var_os("SSH_CONNECTION").is_some() || std::env::var_os("SSH_TTY").is_some() {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
            return false;
        }
    }
    true
}

fn print_browser_alternatives(port: u16, tty: bool) {
    println!("在有瀏覽器的電腦執行：ssh -L {port}:127.0.0.1:{port} $(hostname)，再開啟上面的網址。");
    if tty {
        println!("無法轉送時，把瀏覽器最後停留的完整網址貼在這裡（輸入不會顯示）。這不是 OpenAI 記載的做法。");
    }
}

/// 開啟系統預設瀏覽器；失敗時回傳 Err，由呼叫端退回印 URL。
fn open_browser_direct(url: &str) -> Result<()> {
    let mut cmd = if cfg!(target_os = "macos") {
        oh_my_moda_config::env::subprocess::sensitive_command("open")
    } else if cfg!(windows) {
        let mut c = oh_my_moda_config::env::subprocess::sensitive_command("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        oh_my_moda_config::env::subprocess::sensitive_command("xdg-open")
    };
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("無法啟動瀏覽器開啟命令")?;
    Ok(())
}

/// 帳號顯示標籤：有 email 印 email，否則印 subject 最後 6 個字元。
fn account_label(account: &Account) -> String {
    match &account.email {
        Some(email) => for_stdout(email).to_string(),
        None => {
            let subject = &account.subject;
            let len = subject.len();
            if len > 6 { subject[len - 6..].to_string() } else { subject.clone() }
        }
    }
}

fn active_is(account: &Account, active: Option<&Account>) -> bool {
    active.map(|ac| ac.client_id == account.client_id && ac.subject == account.subject).unwrap_or(false)
}

