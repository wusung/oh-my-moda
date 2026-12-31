//! 在終端詢問使用者是否核准：固定底部區的選單，放不下時改用文字（REQ-316 FR-316-08、27）。

use crate::approval_prompt::dialog::{Answer, Dialog, Offers};
use crate::approval_prompt::{question, Request, Screen};
use oh_my_moda_config::permission_rules::bash::typed_rule;
use oh_my_moda_ui::stdin_gate::{self, cancel, menu};
use std::io::Write;

/// 本詢問的 `CancelToken`；由 `ask_permission` 透過 `scope` 設定，
/// 供 `spawn_blocking` 內的 `ask_line`/`ask_menu` 以 `cancel::with_token` 取消。
tokio::task_local! {
    pub(super) static CANCEL: Option<cancel::CancelToken>;
}

/// 回傳選定的意義與附帶的文字。Esc 與 `No`（無文字）會中斷回合；EOF 或讀取錯誤視為 `No`。
/// 文字詢問只有 `y`、`n`，沒有第 2 項（FR-316-27）。
pub(super) async fn ask(label: &str, request: &Request<'_>, offers: &Offers) -> Result<(Answer, Option<String>), anyhow::Error> {
    let _asking = stdin_gate::permission::Asking::begin(); // 期間中斷 turn 視為拒絕（D-188）
    let mut dialog = Dialog::new(request, offers);
    if let Some(height) = menu::menu_rows_above(&dialog.menu) {
        // 內容沒有完整顯示時不提供第 2 項（FR-316-11；lead 審查第 3 點）。
        if *offers != Offers::default() && dialog.omits(label, request, Screen { height, ..Screen::current() }) {
            dialog = Dialog::new(request, &Offers::default());
        }
    }
    if let Some(height) = menu::menu_rows_above(&dialog.menu) {
        let content = dialog.content(label, request, Screen { height, ..Screen::current() });
        let menu = dialog.menu.clone();
        let show = move || crate::loop_helpers::show_question(&content);
        let check = |text: &str| typed_rule(text).map(drop);
        match tokio::task::spawn_blocking(move || {
            let token = CANCEL.try_with(Clone::clone).unwrap_or_default();
            cancel::with_token(token, || menu::ask_menu(&menu, show, &check))
        }).await? {
            Ok(Some(chosen)) => {
                let (answer, text) = dialog.resolve(chosen);
                if answer == Answer::No && text.is_none() {
                    refuse().await;
                }
                return Ok((answer, text));
            }
            Ok(None) => {} // 放不下選單：重新以文字詢問，先前的按鍵不沿用
            Err(_) => {
                crate::loop_helpers::wait_if_escaped().await;
                return Ok((Answer::No, None));
            }
        }
    }
    let allowed = ask_line(|| question(label, request, Screen::current())).await?;
    Ok((if allowed { Answer::Yes } else { Answer::No }, None))
}

/// 沒有附說明的拒絕與 Esc 相同：中斷回合（FR-316-23）。不在回合中時只拒絕這一次。
async fn refuse() -> bool {
    stdin_gate::report_esc();
    crate::loop_helpers::wait_if_escaped().await;
    false
}

/// 終端 y/n 詢問；EOF 或讀取錯誤視為拒絕。
async fn ask_line(question: impl Fn() -> String) -> Result<bool, anyhow::Error> {
    loop {
        let question = question();
        let read_result = tokio::task::spawn_blocking(move || {
            let token = CANCEL.try_with(Clone::clone).unwrap_or_default();
            cancel::with_token(token, || -> std::io::Result<(usize, String)> {
                let mut input = String::new();
                let n = stdin_gate::ask_line(|| crate::loop_helpers::show_question(&question), &mut input)?;
                Ok((n, input))
            })
        })
        .await?;
        let input = match read_result {
            // EOF on stdin (non-interactive environments) defaults to deny.
            Ok((0, _)) => {
                eprintln!("stdin closed; denying permission by default");
                return Ok(false);
            }
            Ok((_, input)) => {
                // When kernel ECHO is off (not the default since D-018), echo the answer line ourselves.
                if crate::loop_helpers::stdin_echo_suspended() {
                    print!("{input}");
                    let _ = std::io::stdout().flush();
                }
                input.trim().to_lowercase()
            }
            Err(_) => {
                crate::loop_helpers::wait_if_escaped().await;
                return Ok(false);
            }
        };
        match input.as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(refuse().await),
            _ => println!("Please enter 'y' for yes or 'n' for no."),
        }
    }
}
