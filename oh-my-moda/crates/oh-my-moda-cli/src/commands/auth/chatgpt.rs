//! SA-366（REQ-324）：`ommd auth login --provider chatgpt`，以及 `auth status`、`auth logout` 的 ChatGPT 部分。
//!
//! 帳號存在 `~/.ommd/.chatgpt.json`，與 `.credentials.json` 分開。提示寫到 stderr，結果寫到 stdout。

mod paste;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, anyhow, bail};
use oh_my_moda_ui::secret_prompt::{Answer, Ask, SecretPrompt, TIMEOUT};
use oh_my_moda_agent::auth::chatgpt::login::Login;
use oh_my_moda_agent::auth::chatgpt::sign_out::{SignOut, sign_out_all};
use oh_my_moda_agent::auth::chatgpt::{Account, Endpoints, Saved, Store};
use oh_my_moda_agent::auth::store::default_store_path;
use oh_my_moda_agent::terminal_text::for_stdout;
use serde::Serialize;
use std::ffi::OsString;
use std::io::{BufRead, IsTerminal, Write};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(5 * 60);

/// 登入流程的結果；錯誤以 `Err` 回傳。
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Finished {
    Done,
    /// 使用者按 Ctrl+C，帳號沒有變更。
    Interrupted,
}

/// 這次登入要做的事。
#[derive(Debug, PartialEq, Eq)]
enum Choice {
    /// 重新登入既有帳號，沿用它的 client ID。
    Again(Account),
    /// 還有 token 的其他帳號：直接切換，不開瀏覽器。
    Switch(Account),
    New,
}

pub(crate) async fn login(email: Option<&str>) -> Result<Finished> {
    let store = store()?;
    let saved = store.load()?;
    let terminal = std::io::stdin().is_terminal();
    let choice = if terminal && !saved.accounts().is_empty() {
        match choose(&saved) {
            Ok(c) => c,
            Err(e) if e.to_string() == "interrupted" => return Ok(Finished::Interrupted),
            Err(e) => return Err(e),
        }
    } else {
        without_menu(&saved, email)
    };
    let returning = match choice {
        Choice::Switch(account) => {
            let switched = store.update(|saved| Ok(saved.activate(&account.client_id, &account.subject)))?;
            // 選單顯示期間，另一個行程可能已登出這個帳號。
            if !switched {
                bail!("這個帳號已經登出，請重新執行登入");
            }
            println!("已切換到 ChatGPT 帳號 {}", label(&account));
            return Ok(Finished::Done);
        }
        Choice::Again(account) => Some(account),
        Choice::New => None,
    };
    let account = match sign_in(&store, returning.as_ref(), terminal).await? {
        Some(account) => account,
        None => return Ok(Finished::Interrupted),
    };
    println!("已登入 ChatGPT 帳號 {}", label(&account));
    if saved.accounts().is_empty() {
        eprintln!("符合條件的請求會使用你的 ChatGPT 訂閱額度，對話內容會送到 OpenAI。用量在 https://chatgpt.com/settings/usage 管理。");
    }
    Ok(Finished::Done)
}

/// 開瀏覽器或印出做法，等回呼或貼上的網址。Ctrl+C 回傳 `None`（取消）。
async fn sign_in(store: &Store, returning: Option<&Account>, terminal: bool) -> Result<Option<Account>> {
    let login = Login::start(store, returning).await.map_err(|e| anyhow!("{e}"))?;
    let url = login.url().to_string();
    eprintln!("在瀏覽器開啟以下網址登入 ChatGPT：\n{url}");
    let opened = has_browser(|name| std::env::var_os(name)) && crate::commands::mcp::browser::open(&url).is_ok();
    if !opened {
        let port = login.port();
        eprintln!("在有瀏覽器的電腦執行：ssh -L {port}:127.0.0.1:{port} <主機>，再開啟上面的網址。");
        if terminal {
            eprintln!("無法轉送時，把瀏覽器最後停留的完整網址貼在這裡（輸入不會顯示）。這不是 OpenAI 記載的做法。");
        }
    }
    let (reader, typed, interrupted) = paste::start(terminal);
    let endpoints = Endpoints::official();
    let pasted = async {
        match typed.await {
            Ok(text) => text,
            Err(_) => std::future::pending().await, // 不能貼上：只等瀏覽器
        }
    };
    let result = tokio::select! {
        result = tokio::time::timeout(LIMIT, login.finish(store, &endpoints, pasted)) => Some(result),
        Ok(()) = interrupted => None,
    };
    reader.stop(); // 還原終端後才印結果
    match result {
        Some(Ok(result)) => Ok(Some(result.map_err(|e| anyhow!("{e}"))?)),
        Some(Err(_)) => bail!("登入逾時（5 分鐘），請重新登入"),
        None => Ok(None),
    }
}

/// 沒有選單時：`email` 剛好符合一個帳號就用它，否則用使用中的帳號，都沒有就新增。
fn without_menu(saved: &Saved, email: Option<&str>) -> Choice {
    let mut matching = saved.accounts().iter().filter(|a| email.is_some() && a.email.as_deref() == email);
    let named = matching.next().filter(|_| matching.next().is_none());
    named.or(saved.active()).map_or(Choice::New, |account| picked(saved, account))
}

fn choose(saved: &Saved) -> Result<Choice> {
    let accounts = saved.accounts();
    let mut prompt = SecretPrompt::open(TIMEOUT).map_err(|e| anyhow!("無法開啟終端提示：{e}"))?;
    eprintln!("ChatGPT 帳號：");
    for (i, account) in accounts.iter().enumerate() {
        eprintln!("  {}. {}", i + 1, described(account, is_active(saved, account)));
    }
    eprintln!("  {}. 新增帳號", accounts.len() + 1);
    eprint!("選擇帳號（直接按 Enter 使用目前的帳號）：");
    let _ = std::io::stderr().flush();
    let answer = prompt.ask(&mut std::io::stderr(), "選擇帳號（直接按 Enter 使用目前的帳號）：");
    let shown = match &answer {
        Answer::Line(line) => {
            let t = line.trim();
            let ok = t.is_empty()
                || t.parse::<usize>().map_or(false, |n| n == accounts.len() + 1 || (1..=accounts.len()).contains(&n));
            if ok { t.to_string() } else { String::new() }
        }
        _ => String::new(),
    };
    prompt.end_line(&mut std::io::stderr(), &shown);
    match answer {
        Answer::Line(line) => selected(saved, line.trim()),
        Answer::Interrupted => Err(anyhow!("interrupted")),
        Answer::TimedOut => bail!("登入逾時（5 分鐘），請重新登入"),
        Answer::Closed | Answer::Unreadable => bail!("沒有選擇帳號"),
    }
}

/// 選單的輸入：編號，或空白代表使用中的帳號。
fn selected(saved: &Saved, input: &str) -> Result<Choice> {
    if input.is_empty() {
        return Ok(without_menu(saved, None));
    }
    let accounts = saved.accounts();
    match input.parse::<usize>() {
        Ok(n) if n == accounts.len() + 1 => Ok(Choice::New),
        Ok(n) if (1..=accounts.len()).contains(&n) => Ok(picked(saved, &accounts[n - 1])),
        _ => bail!("沒有這個選項，請重新執行登入"),
    }
}

fn picked(saved: &Saved, account: &Account) -> Choice {
    if account.tokens.is_some() && !is_active(saved, account) {
        Choice::Switch(account.clone())
    } else {
        Choice::Again(account.clone())
    }
}

fn is_active(saved: &Saved, account: &Account) -> bool {
    saved.active().is_some_and(|a| a.client_id == account.client_id && a.subject == account.subject)
}

/// 遠端連線或沒有圖形環境時不開瀏覽器。
fn has_browser(env: impl Fn(&str) -> Option<OsString>) -> bool {
    let set = |name: &str| env(name).is_some_and(|value| !value.is_empty());
    let remote = set("SSH_CONNECTION") || set("SSH_TTY");
    !remote && (!cfg!(target_os = "linux") || set("DISPLAY") || set("WAYLAND_DISPLAY"))
}

/// 有 email 用 email，否則用 subject 最後 6 個字元。兩者都來自伺服器，先去掉控制碼。
fn label(account: &Account) -> String {
    let text = account.email.clone().unwrap_or_else(|| {
        let skip = account.subject.chars().count().saturating_sub(6);
        account.subject.chars().skip(skip).collect()
    });
    for_stdout(&text).to_string()
}

fn described(account: &Account, active: bool) -> String {
    let active = if active { " (active)" } else { "" };
    let signed_out = if account.tokens.is_none() { " (signed out)" } else { "" };
    format!("{}{active}{signed_out}", label(account))
}

/// 登出全部帳號，回傳登出的數量。
pub(crate) async fn logout_all() -> Result<usize> {
    let results = sign_out_all(&store()?, &Endpoints::official()).await?;
    if results.contains(&SignOut::Unconfirmed) {
        eprintln!("遠端撤銷未確認，可在 ChatGPT 設定中斷開 ommd。");
    }
    Ok(results.len())
}

/// `auth status` 顯示的帳號；不含 token。
#[derive(Serialize)]
pub(crate) struct AccountView {
    account: Option<String>,
    active: bool,
    #[serde(rename = "signedIn")]
    signed_in: bool,
    /// `--text` 的一行。
    #[serde(skip)]
    pub(crate) line: String,
}

/// 不發網路請求。讀不到時印警告並回空清單。
pub(crate) fn accounts() -> Vec<AccountView> {
    let saved = match store().and_then(|store| store.load()) {
        Ok(saved) => saved,
        Err(e) => {
            eprintln!("Warning: 無法讀取 ChatGPT 帳號：{e}");
            return Vec::new();
        }
    };
    let view = |account: &Account| {
        let active = is_active(&saved, account);
        AccountView {
            account: account.email.clone(),
            active,
            signed_in: account.tokens.is_some(),
            line: described(account, active),
        }
    };
    saved.accounts().iter().map(view).collect()
}

/// 與 `.credentials.json` 同一個目錄。
fn store() -> Result<Store> {
    let path = default_store_path().context("找不到家目錄")?;
    Ok(Store::at(path.parent().context("找不到家目錄")?))
}
