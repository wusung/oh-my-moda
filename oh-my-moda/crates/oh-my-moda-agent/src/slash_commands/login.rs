//! REQ-221 AC-221-09：互動 `/login [provider]`（對應 Claude Code `/login`）。
//!
//! 列出可選 provider（`moda` 排第一、Enter 預設）→ 不回顯讀入 API 金鑰 → 寫入憑證庫
//! `~/.ommd/.credentials.json`。模型每次請求重新解析金鑰，故同一 session 立即生效。
//! 金鑰不出現在輸入列、歷史或任何輸出（NFR-221-01）；提示出現前已關閉終端回顯（D-258）。
//! 選擇提供者與讀取金鑰的步驟由 `ommd auth login` 共用。

use crate::auth::{AuthManager, Credential, CredentialMethod, DEFAULT_PROVIDER};
use oh_my_moda_ui::secret_prompt::{Answer, Ask, PipedLines, SecretPrompt, TIMEOUT};
use std::io::{self, IsTerminal, Write};

/// 第二階段 provider：ChatGPT，由 `ommd auth login --provider chatgpt` 共用。
pub const CHATGPT: &str = "chatgpt";

/// 可登入的提供者清單（`moda` 排第一且為預設，其次是 ChatGPT）。
pub const PROVIDERS: &[&str] = &[DEFAULT_PROVIDER, CHATGPT];

/// 沒有取得選擇或金鑰的原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// 不在清單內的選擇。輸入可能就是金鑰，所以不帶內容。
    InvalidChoice,
    /// 空白，或輸入已結束。
    Empty,
    TimedOut,
    Interrupted,
}

/// `/login` 的結果。
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// 已處理完，內容為要顯示的訊息。
    Done(String),
    /// 選了 ChatGPT：由 CLI 接著登入。返回時終端已還原。
    ChatGpt,
}

/// `/login` 進入點：從終端機讀取選擇與金鑰，寫入憑證庫。
pub fn handle(parts: &[&str]) -> Outcome {
    let provider = parts.get(1).copied();
    let save = |c| AuthManager::new()?.upsert(c);
    let stdin = io::stdin();
    if stdin.is_terminal() {
        run_hidden(provider, || SecretPrompt::open(TIMEOUT), &mut io::stdout(), save)
    } else {
        run(provider, &mut PipedLines(&mut stdin.lock()), &mut io::stdout(), save)
    }
}

/// 終端機上的 `/login`：`open` 關閉回顯，成功之後才印出提示。返回時終端已還原。
pub fn run_hidden(
    provider_arg: Option<&str>,
    open: impl FnOnce() -> io::Result<SecretPrompt>,
    out: &mut dyn Write,
    save: impl FnOnce(Credential) -> anyhow::Result<()>,
) -> Outcome {
    if let Some(unknown) = provider_arg.filter(|p| !PROVIDERS.contains(p)) {
        return Outcome::Done(unknown_provider(unknown));
    }
    if provider_arg == Some(CHATGPT) {
        return Outcome::ChatGpt;
    }
    match open() {
        Ok(mut prompt) => run(provider_arg, &mut prompt, out, save),
        Err(e) => Outcome::Done(echo_error(&e)),
    }
}

/// 可測試核心：`input` 提供選擇與金鑰，`save` 寫入憑證（測試注入，不碰真實檔案）。
pub fn run(
    provider_arg: Option<&str>,
    input: &mut dyn Ask,
    out: &mut dyn Write,
    save: impl FnOnce(Credential) -> anyhow::Result<()>,
) -> Outcome {
    let provider = match provider_arg {
        Some(p) if PROVIDERS.contains(&p) => Ok(p),
        Some(p) => return Outcome::Done(unknown_provider(p)),
        None => select_provider(input, out),
    };
    match provider {
        Ok(CHATGPT) => return Outcome::ChatGpt,
        Ok(_) => {}
        Err(stop) => return Outcome::Done(cancelled(stop)),
    };
    let provider = provider.unwrap();
    let prompt = format!("貼上 {provider} 的 API 金鑰（輸入不會顯示，Enter 送出）：");
    let value = match read_key(input, out, &prompt) {
        Ok(value) => value,
        Err(stop) => return Outcome::Done(cancelled(stop)),
    };
    let credential = Credential {
        provider: provider.to_string(),
        method: CredentialMethod::ApiKey,
        account: None,
        expires_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        value,
    };
    match save(credential) {
        Ok(()) => {
            input.accept();
            Outcome::Done(format!("已登入提供者 '{provider}'（方式：api-key）；本 session 之後的請求立即使用此憑證"))
        }
        Err(e) => Outcome::Done(format!("登入失敗：儲存憑證失敗：{e}")),
    }
}

/// 列出提供者並讀取選擇。確認有效之後才印出名稱；無效的輸入一律不顯示。
pub fn select_provider(input: &mut dyn Ask, out: &mut dyn Write) -> Result<&'static str, Stop> {
    let mut list = String::from("可用的登入提供者：\n");
    for (i, p) in PROVIDERS.iter().enumerate() {
        let mark = if *p == DEFAULT_PROVIDER { "（預設）" } else { "" };
        let label = if *p == CHATGPT { "Continue with ChatGPT" } else { p };
        list.push_str(&format!("  {}. {label}{mark}\n", i + 1));
    }
    let choice = match input.ask(out, &format!("{list}選擇提供者 [1]: ")) {
        Answer::Line(line) => parse_selection(&line).ok_or(Stop::InvalidChoice),
        Answer::Unreadable => Err(Stop::InvalidChoice),
        other => Err(stopped(&other)),
    };
    input.end_line(out, choice.unwrap_or_default());
    choice
}

/// 印出 `prompt` 並讀取金鑰；空白視為取消。
pub fn read_key(input: &mut dyn Ask, out: &mut dyn Write, prompt: &str) -> Result<String, Stop> {
    let answer = input.ask(out, prompt);
    input.end_line(out, "");
    match answer {
        Answer::Line(key) if !key.trim().is_empty() => Ok(key),
        other => Err(stopped(&other)),
    }
}

fn stopped(answer: &Answer) -> Stop {
    match answer {
        Answer::TimedOut => Stop::TimedOut,
        Answer::Interrupted => Stop::Interrupted,
        Answer::Line(_) | Answer::Unreadable | Answer::Closed => Stop::Empty,
    }
}

/// 無法確認回顯已關閉時的說明。
pub fn echo_error(e: &io::Error) -> String {
    format!(
        "登入取消：無法關閉終端回顯（{e}），繼續輸入會顯示金鑰；未讀取輸入，未儲存任何憑證。\
         請改由 stdin 提供金鑰：ommd auth login --provider {DEFAULT_PROVIDER} < 金鑰檔"
    )
}

fn unknown_provider(p: &str) -> String {
    format!("登入取消：未知的提供者 '{p}'（可用：{}）", PROVIDERS.join(", "))
}

fn cancelled(stop: Stop) -> String {
    match stop {
        Stop::InvalidChoice => "登入取消：無效的提供者選擇，未儲存任何憑證",
        Stop::Empty => "登入取消：未輸入 API 金鑰，未儲存任何憑證",
        Stop::TimedOut => "登入逾時（5 分鐘），未儲存任何憑證",
        Stop::Interrupted => "登入取消（Ctrl-C），未儲存任何憑證",
    }
    .to_string()
}

/// 空白＝預設；數字＝清單序號；或直接輸入 provider id。
pub fn parse_selection(input: &str) -> Option<&'static str> {
    let t = input.trim();
    if t.is_empty() {
        return Some(DEFAULT_PROVIDER);
    }
    if let Ok(n) = t.parse::<usize>() {
        return n.checked_sub(1).and_then(|i| PROVIDERS.get(i)).copied();
    }
    PROVIDERS.iter().find(|p| **p == t).copied()
}

#[cfg(test)]
mod tests;
