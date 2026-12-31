//! 主迴圈處理的輸入單元，與排隊項目的送出（D-198／REQ-308 FR-308-04）。

use super::submission::{self, Origin, Submission};
use crate::paste::{expand_placeholders, has_lost_placeholder, strip_zero_width, PasteState};
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::input_queue::checks::{self, Check};
use oh_my_moda_cli::render::PretypeGate;
use oh_my_moda_cli::turn_interrupt::{self, TurnInterruptConfig, TurnOutcome};
use oh_my_moda_cli::{bottom_bar, dialogue, input_queue, render, turn_status};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::{Hooks, InterruptSource, PromptContext};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

/// 一次交給 `handle_input_line` 的輸入。
pub(super) struct Unit {
    /// 送出的一則；長貼上為 `[Pasted text #N +M lines]`。
    pub(super) raw: String,
    /// 同一回合中排在 `raw` 之前的訊息，已可直接送出。
    pub(super) earlier: Vec<String>,
    /// 排隊階段已完成檢查的 hook 內容，順序與 `earlier` ＋ `raw` 相同。
    contexts: Vec<PromptContext>,
    /// 整批都已在排隊階段完成 `UserPromptSubmit` 檢查。
    checked: bool,
    queued: bool,
}

impl Unit {
    /// 閒置時輸入的一則。
    pub(super) fn typed(raw: String) -> Self {
        Self { raw, earlier: Vec::new(), contexts: Vec::new(), checked: false, queued: false }
    }

    /// 印到對話區；佇列的項目在 [`take`] 已印過。
    pub(super) fn echo(&self) {
        if !self.queued {
            bottom_bar::echo_user(&self.raw);
        }
    }

    /// 送出時所帶的資料。
    pub(super) fn submission(self) -> Submission {
        let origin = if self.checked { Origin::Checked } else { Origin::Typed };
        Submission { earlier: self.earlier, contexts: self.contexts, origin }
    }
}

/// 還原貼上內容並整理成要送出的文字。單行上限只套在打字的那一行（佔位符還原前），
/// 貼上的內容不截斷（D-423）。
pub(super) fn resolve(raw: &str, paste: &PasteState, gate: &mut PretypeGate) -> String {
    let mut typed = raw.to_string();
    gate.admit(&mut typed);
    strip_zero_width(&expand_placeholders(paste, &typed)).trim().to_string()
}

/// 要送出的一則（FR-201-06）。快取遺失時，`/` 命令與 `!` 命令不得執行，回傳 `None`：有固定底部區時
/// 原文留在輸入列；整行模式留不住，改印原文。一般文字照常送出（佔位符已移除）。
pub(super) fn submit(raw: &str, paste: &PasteState, gate: &mut PretypeGate) -> Option<String> {
    if has_lost_placeholder(paste, raw) {
        let text = strip_zero_width(&expand_placeholders(paste, raw)).trim().to_string();
        if text.starts_with('/') || text.starts_with('!') {
            // 結尾換行一併放回會被當成 Enter 重送；整行模式下會無限重複。
            let draft = raw.trim_end_matches(['\r', '\n']);
            if bottom_bar::active() {
                bottom_bar::note("ommd: 貼上內容的快取已遺失，命令未執行，原文保留在輸入列");
                oh_my_moda_ui::stdin_gate::push_pending(draft.as_bytes());
            } else {
                let shown = oh_my_moda_agent::terminal_text::strip_terminal_controls(draft);
                bottom_bar::note(&format!("ommd: 貼上內容的快取已遺失，命令未執行\n{shown}"));
            }
            return None;
        }
    }
    let input = resolve(raw, paste, gate);
    if input.starts_with('/') || input.starts_with('!') {
        bottom_bar::command_echo(); // SA-303 A.6：命令可能讀整行或啟動子程序，回顯須開啟
    }
    Some(input)
}

/// 之後排入的訊息以 `session` 的 hook 檢查。
pub(super) fn install_checks(agent: &Arc<Mutex<Agent>>, session: Option<Uuid>) {
    let hooks = agent.lock().unwrap_or_else(|e| e.into_inner()).prompt_hooks(turn_interrupt::session_key(session));
    checks::install(hooks);
}

/// 等佇列第一則檢查完成。中斷時排隊的內容放回輸入列，不送出。
async fn wait_for_check(session: Option<Uuid>) {
    turn_status::begin();
    let cfg = TurnInterruptConfig::for_session(turn_interrupt::session_key(session), render::interactive());
    let outcome = {
        let _bar = if cfg.watch_keyboard { bottom_bar::begin_turn() } else { None };
        let finished = async {
            while input_queue::waiting_for_check() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        turn_interrupt::run(finished, &Hooks::new(Settings::default()), &cfg).await
    };
    if let TurnOutcome::Interrupted(source) = outcome {
        let recalled = input_queue::recall_to_input();
        if !(recalled && matches!(source, InterruptSource::Person { .. })) {
            dialogue::show_interrupted(&turn_interrupt::describe(&source));
        }
    }
}

/// 取出佇列的下一批並印到對話區；還在檢查時先等待。佇列為空時回傳 `None`；
/// 等待過或有訊息被擋下、最後沒有可送的內容時回傳空的，主迴圈須重畫提示框才等待輸入。
pub(super) async fn take(paste: &mut PasteState, gate: &mut PretypeGate, session: Option<Uuid>) -> Option<Vec<Unit>> {
    let mut redraw = false;
    loop {
        if input_queue::waiting_for_check() {
            redraw = true;
            wait_for_check(session).await;
        }
        let batch = input_queue::next_batch();
        if batch.is_empty() {
            return redraw.then(Vec::new);
        }
        // D-185：含不合法 UTF-8 的項目警告並丟棄，其後的項目照常送出。整批都不合法時不回傳，
        // 改取下一批，避免後面的 `/` 命令留在佇列、主迴圈改去等鍵盤。
        let (mut raws, mut contexts, mut checked) = (Vec::new(), Vec::new(), false);
        for item in batch {
            if item.is_invalid() {
                bottom_bar::note(&oh_my_moda_cli::line_input::invalid_utf8_warning(item.shown()));
                continue;
            }
            if let Some(finished) = item.check.as_ref().map(Check::finish) {
                finished.notices.into_iter().for_each(submission::show);
                match finished.result {
                    Ok(message) => contexts.extend(message.contexts),
                    Err(refused) => {
                        println!("{}", refused.message);
                        redraw = true;
                        continue;
                    }
                }
                checked = true; // 同一批的項目同樣有檢查或同樣沒有
            }
            raws.push(item.folded(paste));
        }
        bottom_bar::refresh_queue();
        if raws.is_empty() {
            continue;
        }
        bottom_bar::echo_queued(&raws);
        let (raw, earlier) = split_batch(raws, paste, gate)?;
        return Some(vec![Unit { raw, earlier, contexts, checked, queued: true }]);
    }
}

/// 一批分成主迴圈處理的最後一則（原樣）與排在它之前、還原後可直接送出的訊息。
fn split_batch(mut raws: Vec<String>, paste: &PasteState, gate: &mut PretypeGate) -> Option<(String, Vec<String>)> {
    let raw = raws.pop()?;
    let earlier = raws.iter().map(|raw| resolve(raw, paste, gate)).collect();
    Some((raw, earlier))
}

/// 離開會話時說明還有幾則沒有送出。
pub(super) fn report_unsent() {
    match input_queue::len() {
        0 => {}
        1 => println!("1 queued message was not sent."),
        n => println!("{n} queued messages were not sent."),
    }
}

#[cfg(test)]
mod tests;
