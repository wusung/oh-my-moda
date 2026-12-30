//! REQ-081：互動 `/usage`、`/cost`、`/stats`、`/usage-credits`。
//!
//! 內容與 `ommd usage` 同一份（`commands::usage::report`）。顯示後提示列照常可用，
//! 第一個按鍵若是 `d`／`w`／`r` 就切換視窗或重試；其他按鍵由 `line_edit` 接手成一般輸入。
//! 按鍵轉成對應的指令列（例 `/usage w`），與手動輸入走同一條路徑。
//! 固定底部區（SA-210）啟用時由 `bar_input` 讀鍵並呼叫 [`shortcut`]；逐行輸出時由 [`watch`] 讀鍵。

use super::auto_recap::WatchOutcome;
use super::background_review::ready;
use crate::commands::usage::{self, Window};
use oh_my_moda_agent::code_review::background::BackgroundReviews;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::Agent;
use std::sync::{Arc, Mutex};

const KEY_HINT: &str = "按鍵：d＝24h · w＝7d · r＝重試 · Esc 或其他輸入＝結束";

/// 剛顯示的用量視窗；`None` 表示不監看按鍵。
static SHOWN: Mutex<Option<Window>> = Mutex::new(None);

pub(super) fn set_shown(window: Option<Window>) -> Option<Window> {
    std::mem::replace(&mut *SHOWN.lock().unwrap_or_else(|e| e.into_inner()), window)
}

/// 正在等用量畫面的按鍵。
pub(super) fn watching() -> bool {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// 處理用量指令；不是這類指令時回傳 `false`。
pub(crate) async fn command(input: &str, handler: &SlashCommandHandler, agent: &Arc<Mutex<Agent>>) -> bool {
    if input == "/usage-credits" {
        usage::run_usage_credits();
        return true;
    }
    let Some(window) = usage::parse_slash(input) else { return false };
    let model = agent.lock().unwrap_or_else(|e| e.into_inner()).settings.model_name();
    print!("{}", usage::report(handler.session_id(), &model, Some(window)).await);
    if keys_available() {
        println!("{KEY_HINT}");
        set_shown(Some(window));
    }
    true
}

fn keys_available() -> bool {
    use std::io::IsTerminal;
    cfg!(unix) && std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// 按鍵對應的指令列；不是用量畫面的按鍵時回傳 `None`。
fn key_command(key: u8, shown: Window) -> Option<&'static str> {
    match (key, shown) {
        (b'd', _) | (b'r', Window::Day) => Some("/usage d\n"),
        (b'w', _) | (b'r', Window::Week) => Some("/usage w\n"),
        _ => None,
    }
}

/// 空輸入列收到 `bytes` 時對應的指令列。按鍵後很快又有輸入視為在打字（例如 `do …`），不當成快捷鍵。
#[cfg(unix)]
pub(super) fn shortcut(bytes: &[u8], shown: Window) -> Option<&'static str> {
    const TYPING_GAP_MS: i32 = 250;
    let &[key] = bytes else { return None };
    key_command(key, shown).filter(|_| super::auto_recap::imp::poll_stdin(TYPING_GAP_MS) == 0)
}

/// 逐行輸出：剛顯示用量時監看按鍵；沒有要監看，或使用者按 Esc 時回傳 `None`。
#[cfg(unix)]
pub(crate) fn watch(reviews: &BackgroundReviews) -> Option<WatchOutcome> {
    let shown = set_shown(None)?;
    if oh_my_moda_ui::stdin_gate::has_pending() || oh_my_moda_cli::line_input::stdin_has_buffered_data() {
        return None;
    }
    super::auto_recap::imp::with_raw_tty(|| watch_keys(shown, reviews)).flatten()
}

#[cfg(not(unix))]
pub(crate) fn watch(_reviews: &BackgroundReviews) -> Option<WatchOutcome> {
    None
}

#[cfg(unix)]
fn watch_keys(shown: Window, reviews: &BackgroundReviews) -> Option<WatchOutcome> {
    use super::auto_recap::imp::{back_to_bar, hand_over, poll_stdin, read_available, write_echo, Interrupts};
    use super::auto_recap::line_edit::{Fed, LineEdit};
    use oh_my_moda_ui::stdin_gate::push_pending;

    let mut edit = LineEdit::default();
    let mut interrupts = Interrupts::new();
    loop {
        if edit.is_empty() && ready(reviews) {
            set_shown(Some(shown)); // 通知顯示後繼續監看
            return Some(WatchOutcome::Proceed);
        }
        let ready = poll_stdin(100);
        if interrupts.take() {
            edit.clear(); // PromptSigint 已印提示
        }
        if ready <= 0 {
            if back_to_bar(&edit) {
                // 終端放大：還沒有輸入時改由底部區繼續監看。
                set_shown(edit.is_empty().then_some(shown));
                return Some(WatchOutcome::Wake);
            }
            continue; // 逾時或 EINTR
        }
        let Some(bytes) = read_available() else { return Some(WatchOutcome::Proceed) };
        if edit.is_empty() {
            if bytes == [0x1b] {
                return None;
            }
            if let Some(line) = shortcut(&bytes, shown) {
                write_echo(line);
                push_pending(line.as_bytes());
                return Some(WatchOutcome::Proceed);
            }
        }
        let mut echo = String::new();
        let fed = edit.feed(&bytes, &mut echo);
        write_echo(&echo);
        match fed {
            Fed::Pending => {}
            Fed::Eof => return Some(WatchOutcome::Eof),
            Fed::Line(line) => {
                push_pending(&line);
                return Some(WatchOutcome::Proceed);
            }
            Fed::Handover(rest) => {
                hand_over(rest);
                return Some(WatchOutcome::Proceed);
            }
        }
    }
}

#[cfg(test)]
mod tests;
