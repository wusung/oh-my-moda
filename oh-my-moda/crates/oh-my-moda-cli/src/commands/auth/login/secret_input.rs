//! TTY 下選擇提供者並不回顯地讀取金鑰（SA-064／AC-064-05、D-258）。
//!
//! 讀取、訊號與終端還原在 `oh_my_moda_ui::secret_prompt`；選擇提供者與 `/login` 共用。

use super::{secret_prompt, ReadResult};
use oh_my_moda_agent::slash_commands::login::{self, Stop};
use oh_my_moda_ui::secret_prompt::{SecretPrompt, TIMEOUT};
use std::io::{self, Write};
use std::process;

impl From<Stop> for ReadResult {
    fn from(stop: Stop) -> Self {
        match stop {
            Stop::InvalidChoice | Stop::Empty => ReadResult::Empty,
            Stop::TimedOut => ReadResult::TimedOut,
            Stop::Interrupted => ReadResult::Interrupted,
        }
    }
}

/// 取得提供者與金鑰；未給提供者時先列出清單。選到 ChatGPT 時回傳 `None`
///（先丟掉 [`SecretPrompt`]，由呼叫端走 OAuth 流程）。取消或失敗時說明原因並結束行程，不寫憑證。
/// 回傳的 [`SecretPrompt`] 由呼叫端持有到儲存成功為止。
pub(super) fn read(provider: Option<&str>) -> Option<(String, String, SecretPrompt)> {
    // 印出清單之前就關閉回顯：選擇與金鑰可能一次貼上。
    let mut prompt = match SecretPrompt::open(TIMEOUT) {
        Ok(prompt) => prompt,
        Err(e) => {
            eprintln!("Error: {}", login::echo_error(&e));
            process::exit(1);
        }
    };
    let provider = match provider {
        Some(p) => p.to_string(),
        None => match login::select_provider(&mut prompt, &mut io::stdout()) {
            Ok(p) => p.to_string(),
            Err(Stop::InvalidChoice) => exit(prompt, "無效的提供者選擇，未儲存任何憑證", 1),
            Err(stop) => cancel(prompt, stop.into()),
        },
    };
    // ChatGPT：不詢問金鑰，丟棄終端提示，交由呼叫端走 OAuth 流程。
    if provider == login::CHATGPT {
        drop(prompt);
        return None;
    }
    // 提示寫到 stderr，不混入 stdout（FR-221-02）。
    match read_key(&mut prompt, &mut io::stderr(), &secret_prompt(&provider)) {
        ReadResult::Key(key) => Some((provider, key, prompt)),
        stopped => cancel(prompt, stopped),
    }
}

/// 印出提示並讀取一行金鑰。
pub(super) fn read_key(prompt: &mut SecretPrompt, out: &mut dyn Write, text: &str) -> ReadResult {
    login::read_key(prompt, out, text).map_or_else(ReadResult::from, ReadResult::Key)
}

fn cancel(prompt: SecretPrompt, result: ReadResult) -> ! {
    match result {
        ReadResult::Interrupted => exit(prompt, "登入取消（Ctrl-C），未儲存任何憑證", 130),
        ReadResult::TimedOut => exit(prompt, "登入逾時（5 分鐘）：等待 API 金鑰輸入，未儲存任何憑證", 1),
        ReadResult::Empty | ReadResult::Key(_) => exit(prompt, "登入取消：未輸入 API 金鑰，未儲存任何憑證", 1),
    }
}

/// 先丟棄剩下的輸入並還原終端（`process::exit` 不會執行 Drop），再說明原因並結束。
fn exit(prompt: SecretPrompt, reason: &str, code: i32) -> ! {
    drop(prompt);
    eprintln!("Error: {reason}");
    process::exit(code);
}

#[cfg(all(test, unix))]
mod tests;
