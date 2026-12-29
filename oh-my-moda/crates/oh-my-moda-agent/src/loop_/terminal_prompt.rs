//! 在終端詢問使用者是否核准：固定底部區的選單，放不下時改用文字（REQ-316 FR-316-08、27）。

use crate::approval_prompt::dialog::{Answer, Dialog, Offers};
use crate::approval_prompt::{question, Request, Screen};
use oh_my_moda_config::permission_rules;
use oh_my_moda_ui::stdin_gate::{self, menu};
use std::io::Write;

/// 回傳選定的意義與附帶的文字。Esc 與 `No`（無文字）會中斷回合；EOF 或讀取錯誤視為 `No`。
/// 文字詢問只有 `y`、`n`，沒有第 2 項（FR-316-27）。
pub(super) async fn ask(label: &str, request: &Request<'_>, offers: &Offers) -> Result<(Answer, Option<String>), anyhow::Error> {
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
        let check = |text: &str| {
            let rule = format!("Bash({text})");
            permission_rules::check_rule(&rule)
        };
        match tokio::task::spawn_blocking(move || menu::ask_menu(&menu, show, &check)).await? {
            Ok(Some(chosen)) => {
                let item = chosen.item;
                let text = chosen.text;
                let answer = dialog.answer(item);
                return Ok(match answer {
                    Answer::No if text.is_none() => {
                        refuse().await;
                        (Answer::No, None)
                    }
                    Answer::SaveRule(rules) => match text {
                        None if rules.len() == 1 => (Answer::Yes, None), // 單一規則清空：只核准這一次
                        None => (Answer::SaveRule(rules), None), // 多條規則：存入原規則
                        Some(rule_text) => (Answer::SaveRule(vec![format!("Bash({rule_text})")]), Some(rule_text)),
                    },
                    answer => (answer, text),
                });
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
        let read_result = tokio::task::spawn_blocking(move || -> std::io::Result<(usize, String)> {
            let mut input = String::new();
            let n = oh_my_moda_ui::stdin_gate::ask_line(|| crate::loop_helpers::show_question(&question), &mut input)?;
            Ok((n, input))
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
