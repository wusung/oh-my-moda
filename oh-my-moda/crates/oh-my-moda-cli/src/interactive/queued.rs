//! 主迴圈處理的輸入單元，與排隊項目的送出（D-198／REQ-308 FR-308-04）。

use crate::paste::{expand_placeholders, has_lost_placeholder, strip_zero_width, PasteState};
use oh_my_moda_agent::{Agent, UserMessage};
use oh_my_moda_hooks::PromptContext;
use oh_my_moda_cli::bottom_bar;
use oh_my_moda_cli::input_queue;
use oh_my_moda_cli::input_queue::checks;
use oh_my_moda_cli::prompt_hook::Refused;
use oh_my_moda_cli::render::PretypeGate;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;

/// 一次交給 `handle_input_line` 的輸入。
pub(super) struct Unit {
    /// 送出的一則；長貼上為 `[Pasted text #N +M lines]`。
    pub(super) raw: String,
    /// 同一回合中排在 `raw` 之前的訊息，已可直接送出。
    pub(super) earlier: Vec<String>,
    /// 排隊階段已完成檢查的 hook 內容，順序與 `earlier` ＋ `raw` 相同。
    pub(super) contexts: Vec<PromptContext>,
    /// 整批是否已在排隊階段完成 UserPromptSubmit 檢查。
    pub(super) checked: bool,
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
}

/// 還原貼上內容並整理成要送出的文字。
pub(super) fn resolve(raw: &str, paste: &PasteState, gate: &mut PretypeGate) -> String {
    let mut input = strip_zero_width(&expand_placeholders(paste, raw)).trim().to_string();
    gate.admit(&mut input);
    input.trim().to_string()
}

/// 要送出的一則（FR-201-06）。快取遺失時，`/` 命令與 `!` 命令不得執行：原文留在輸入列，回傳 `None`。
/// 一般文字照常送出（佔位符已移除）。
pub(super) fn submit(raw: &str, paste: &PasteState, gate: &mut PretypeGate) -> Option<String> {
    if has_lost_placeholder(paste, raw) {
        let text = strip_zero_width(&expand_placeholders(paste, raw)).trim().to_string();
        if text.starts_with('/') || text.starts_with('!') {
            bottom_bar::note("ommd: 貼上內容的快取已遺失，命令未執行，原文保留在輸入列");
            oh_my_moda_ui::stdin_gate::push_pending(raw.as_bytes());
            return None;
        }
    }
    let input = resolve(raw, paste, gate);
    if input.starts_with('/') || input.starts_with('!') {
        bottom_bar::command_echo(); // SA-303 A.6：命令可能讀整行或啟動子程序，回顯須開啟
    }
    Some(input)
}

/// 等待佇列第一項的檢查完成；可按 Esc 取回內容。佇列空或第一項非檢查中則立即返回。
pub(super) async fn settle(_agent: &Arc<Mutex<Agent>>, _session: Option<Uuid>) {
    let start = Instant::now();
    loop {
        let Some(id) = input_queue::head_check_id() else { return };
        // 檢查已完成：放行，由後續的 take 處理。
        if checks::is_done(id) == Some(true) {
            return;
        }
        // 已等待超過 30 秒也不應卡住：放行，讓後續以一般流程處理。
        if start.elapsed() > Duration::from_secs(30) {
            return;
        }
        // 按 Esc 取回內容：中止檢查，該訊息不再送出。
        if esc_pending() {
            if let Some(id) = input_queue::head_check_id() {
                checks::abort(id);
            }
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 終端是否有待處理的 Escape（使用者按 Esc 取回）。
fn esc_pending() -> bool {
    let bytes = oh_my_moda_ui::stdin_gate::take_pending_bytes();
    if bytes.is_empty() {
        return false;
    }
    // 將非 Escape 位元組放回，僅消費 Escape。
    let esc_pos = bytes.iter().position(|&b| b == 0x1b);
    if let Some(pos) = esc_pos {
        let mut rest = bytes.clone();
        rest.drain(..=pos);
        oh_my_moda_ui::stdin_gate::push_pending(&rest);
        true
    } else {
        oh_my_moda_ui::stdin_gate::push_pending(&bytes);
        false
    }
}

/// 取出佇列的下一批並印到對話區；佇列為空時回傳 `None`。
pub(super) fn take(paste: &mut PasteState, gate: &mut PretypeGate) -> Option<Vec<Unit>> {
    loop {
        let batch = input_queue::next_batch();
        if batch.is_empty() {
            return None;
        }
        // D-185：含不合法 UTF-8 的項目警告並丟棄，其後的項目照常送出。整批都不合法時不回傳，
        // 改取下一批，避免後面的 `/` 命令留在佇列、主迴圈改去等鍵盤。
        let mut raws = Vec::new();
        let mut contexts = Vec::new();
        let mut checked = true;
        let mut refused: Option<Refused> = None;
        for item in batch {
            if item.is_invalid() {
                bottom_bar::note(&oh_my_moda_cli::line_input::invalid_utf8_warning(item.shown()));
                continue;
            }
            let (text, item_contexts, item_checked, item_refused) = match item.check {
                None => (item.folded(paste), Vec::new(), false, None::<Refused>),
                Some(id) => match checks::take(id) {
                    Some(checks::CheckStatus::Done(Ok(message), notices)) => {
                        for notice in notices {
                            show_notice(&notice);
                        }
                        (message.text, message.contexts, true, None::<Refused>)
                    }
                    Some(checks::CheckStatus::Done(Err(refusal), notices)) => {
                        for notice in notices {
                            show_notice(&notice);
                        }
                        refused = Some(refusal);
                        continue;
                    }
                    None => (item.folded(paste), Vec::new(), false, None),
                },
            };
            raws.push(text);
            contexts.extend(item_contexts);
            if !item_checked {
                checked = false;
            }
        }
        bottom_bar::refresh_queue();
        if let Some(refused) = refused {
            println!("{}", refused.message);
            if raws.is_empty() {
                continue;
            }
        }
        if raws.is_empty() {
            continue;
        }
        bottom_bar::echo_queued(&raws);
        let raw = raws.pop()?;
        let earlier = raws.iter().map(|raw| resolve(raw, paste, gate)).collect();
        return Some(vec![Unit { raw, earlier, contexts, checked, queued: true }]);
    }
}

fn show_notice(notice: &oh_my_moda_cli::prompt_hook::Notice) {
    match notice {
        oh_my_moda_cli::prompt_hook::Notice::Warning(text) => eprintln!("{text}"),
        oh_my_moda_cli::prompt_hook::Notice::Failure(text) | oh_my_moda_cli::prompt_hook::Notice::System(text) => {
            println!("{text}");
        }
    }
}

/// 離開會話時說明還有幾則沒有送出。
pub(super) fn report_unsent() {
    match input_queue::len() {
        0 => {}
        1 => println!("1 queued message was not sent."),
        n => println!("{n} queued messages were not sent."),
    }
}
