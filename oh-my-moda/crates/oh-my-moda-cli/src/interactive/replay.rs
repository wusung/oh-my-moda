//! 恢復會話後，在接受輸入之前把先前的對話印在對話區（REQ-010 FR-010-15～23；SA-335）。
//!
//! 只讀記憶體中的會話紀錄：不送請求、不執行工具與 hook，也不寫檔。

use oh_my_moda_agent::history::replay::{Item, items};
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_agent::{Agent, replay_assistant_text, replay_tool_call};
use oh_my_moda_cli::paste::mark;
use oh_my_moda_cli::{bottom_bar, dialogue};
use oh_my_moda_ui::theme::{Color, Style};
use std::io::{self, IsTerminal, Write};
use std::sync::{Arc, Mutex};

/// stdin 與 stdout 都是終端才重播（FR-010-22）。
pub(super) fn enabled() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// 重播 `agent` 目前會話的對話；沒有訊息時不印任何內容。
pub(super) fn show(agent: &Arc<Mutex<Agent>>) {
    if !enabled() {
        return;
    }
    let recorder = agent.lock().unwrap_or_else(|e| e.into_inner()).history_recorder.clone();
    let Some(recorder) = recorder else { return };
    let (entries, compaction) = (recorder.full_snapshot(), recorder.compaction_state());
    let compacted = compaction.summary.is_some();
    let items = items(&entries, if compacted { compaction.start } else { 0 });
    if items.is_empty() && !compacted {
        return;
    }
    println!();
    if compacted {
        let path = recorder.transcript_path().map(|p| format!(" · {}", p.display())).unwrap_or_default();
        let line = strip_terminal_controls(&format!("Conversation compacted{path}")).replace('\n', " ");
        println!("{}\n", Style { foreground: Some(Color::Muted), ..Style::default() }.paint(&line, dialogue::depth()));
    }
    print(&items);
    let _ = io::stdout().flush();
}

/// 各段之間的空白列與進行中相同：助手文字自帶前後空白列，相鄰的使用者訊息之間空一列。
fn print(items: &[Item<'_>]) {
    let mut open = false; // 前一段之後還沒有空白列
    let mut rest = items;
    while let Some(item) = rest.first() {
        // D-425：畫面不顯示貼上標籤；送給模型的歷史不動。
        let users: Vec<String> = rest.iter().map_while(|i| if let Item::User(text) = i { Some(mark::strip_tags(text)) } else { None }).collect();
        rest = &rest[users.len().max(1)..];
        match item {
            Item::User(_) => {
                if open {
                    println!();
                }
                bottom_bar::echo_queued(&users);
            }
            Item::Assistant(text) => replay_assistant_text(text),
            Item::Tool { name, args, result } => replay_tool_call(name, args, *result),
        }
        open = !matches!(item, Item::Assistant(_));
    }
    if open {
        println!();
    }
}
