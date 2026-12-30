//! D-088（REQ-276 FR-276-11）：背景 `/code-review` 完成後回到主對話。
//!
//! 審查在背景執行，提示列照常可用；完成後在提示列等待期間（或目前回合結束後）
//! 顯示完成提示與審查結果，並把 `<task-notification>` 當作一個回合送給主模型。

use super::auto_recap::AutoRecap;
use super::submission::{Origin, Submission};
use oh_my_moda_agent::code_review::background::BackgroundReviews;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::terminal_text::for_stdout;
use oh_my_moda_agent::Agent;
use oh_my_moda_agent::tool::bash::tasks::{has_finished_main, notification_text, running_main, take_finished, Starter};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// 結束等待的原因。
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Wake {
    /// stdin 可讀（或沒有需要等的審查）：照常讀行。
    Input,
    /// 有審查完成。
    Review,
    /// 終端已放得下固定底部區。
    Space,
}

/// 背景命令或審查是否有可喚醒的項目（lead 裁導 B-5）。
pub(crate) fn ready(reviews: &BackgroundReviews) -> bool {
    reviews.has_ready() || has_finished_main()
}

/// 背景命令或審查是否有正在執行的項目（lead 裁導 B-5）。
pub(crate) fn pending(reviews: &BackgroundReviews) -> bool {
    reviews.is_running() || running_main()
}

/// 交付所有已完成的審查：顯示結果並各觸發一次主模型回應。
pub(crate) async fn deliver(
    handler: &SlashCommandHandler,
    agent: &Arc<Mutex<Agent>>,
    active_session: Option<Uuid>,
    recap: &mut AutoRecap,
) {
    for note in handler.background_reviews.take_ready() {
        if oh_my_moda_cli::render::interactive() {
            print!("\r\x1b[2K"); // 蓋掉等待中的提示列
        }
        // D-124：前一段對話開始的審查只顯示給使用者，不送進目前對話。
        let origin = if note.detached { " (from a previous conversation; not added to this one)" } else { "" };
        println!("{}{origin}\n{}", for_stdout(&note.headline()), for_stdout(note.body()));
        if note.detached {
            continue;
        }
        let mut model_error = false;
        super::handle_input_line(&note.to_prompt(), Submission::new(Origin::Background, Vec::new()), handler, agent, active_session, recap, &mut model_error).await;
    }

    // B-6：交付主對話的背景命令完成通知。只有有可喚醒項目時才取出。
    if !has_finished_main() {
        return;
    }
    let finished = take_finished(Starter::Main);
    let mut prompts = Vec::new();
    for entry in finished {
        let text = notification_text(&entry);
        if entry.detached {
            // 已脫離的只顯示摘要，不送模型。
            println!("{}", for_stdout(&text));
            continue;
        }
        println!("{}", for_stdout(&text));
        prompts.push(text);
    }
    if prompts.is_empty() {
        return;
    }
    // 多則通知以換行接成一個 prompt，走一次回合。
    let combined = prompts.join("\n");
    let mut model_error = false;
    super::handle_input_line(&combined, Vec::new(), handler, agent, active_session, recap, &mut model_error).await;
}

/// 有審查執行中時，等到 stdin 可讀或審查完成；沒有審查時立即返回。
///
/// 不改 termios：canonical 模式下 stdin 要整行才可讀，打到一半的字留在終端行緩衝，
/// 通知顯示後仍可繼續編輯、送出。
/// 非 TTY（`tty`=false）不等：後續行可能已在 std 的讀取緩衝內，poll fd 看不到；
/// 通知在下一行之前或 EOF 時交付。
#[cfg(unix)]
pub(crate) fn wait_for_input(reviews: &BackgroundReviews, tty: bool) -> Wake {
    const POLL_MS: i32 = 200;
    loop {
        if ready(reviews) {
            return Wake::Review;
        }
        if !tty || !pending(reviews) || oh_my_moda_ui::stdin_gate::has_pending() {
            // 審查可能在上面兩次檢查之間完成；再看一次才放行阻塞讀取。
            return if ready(reviews) { Wake::Review } else { Wake::Input };
        }
        let mut pfd = libc::pollfd { fd: libc::STDIN_FILENO, events: libc::POLLIN, revents: 0 };
        // SAFETY: pfd 為有效的單一 pollfd；EINTR（Ctrl+C）回負值，續等即可。
        if unsafe { libc::poll(&mut pfd, 1, POLL_MS) } > 0 {
            return Wake::Input;
        }
        if oh_my_moda_cli::bottom_bar::can_return() {
            super::bar_input::back_to_bar();
            return Wake::Space;
        }
    }
}

/// 非 Unix 沒有 stdin poll：維持阻塞讀行，通知在下一次輸入後交付。
#[cfg(not(unix))]
pub(crate) fn wait_for_input(reviews: &BackgroundReviews, _tty: bool) -> Wake {
    if ready(reviews) { Wake::Review } else { Wake::Input }
}
