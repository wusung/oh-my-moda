//! 互動模式的 `/login`、`/logout`（REQ-221 AC-221-09、REQ-324 FR-324-05、16）。
//! 任何失敗或取消都只印訊息，會話繼續。

use crate::commands::auth::chatgpt::{self, Finished};
use oh_my_moda_agent::slash_commands::{login, logout};
use oh_my_moda_agent::terminal_text::for_stdout;

/// 回傳 `true`：已處理，回到輸入迴圈。
pub(super) async fn command(input: &str) -> bool {
    let parts: Vec<&str> = input.split_whitespace().collect();
    let text = match parts.first().copied() {
        Some("/login") => sign_in(&parts).await,
        Some("/logout") => sign_out(parts.get(1).copied()).await,
        _ => return false,
    };
    if !text.is_empty() {
        println!("{}", for_stdout(&text));
    }
    true
}

async fn sign_in(parts: &[&str]) -> String {
    match login::handle(parts) {
        login::Outcome::Done(text) => text,
        // 成功的訊息由 `chatgpt::login` 印出。
        login::Outcome::ChatGpt => match chatgpt::login(None).await {
            Ok(Finished::Done) => String::new(),
            Ok(Finished::Interrupted) => "登入取消（Ctrl-C），未變更任何帳號".to_string(),
            Err(e) => format!("登入失敗：{e}"),
        },
    }
}

async fn sign_out(provider: Option<&str>) -> String {
    if provider == Some(login::CHATGPT) {
        return logout::message(provider, chatgpt::logout_all().await);
    }
    let removed = logout::remove(provider);
    if provider.is_some() {
        return logout::message(provider, removed);
    }
    match (removed, chatgpt::logout_all().await) {
        (Ok(keys), Ok(accounts)) => logout::message(None, Ok(keys + accounts)),
        (removed, Ok(_)) => logout::message(None, removed),
        // 其他憑證的結果照實說明，再附上 ChatGPT 的錯誤。
        (removed, Err(e)) => format!("{}\nChatGPT 登出失敗：{e}", logout::message(None, removed)),
    }
}
