//! `/tasks`（SA-191 裁決 7、8）：列出本會話的背景命令；在 TTY 以選單操作。
//!
//! - 排序：執行中（含停止中）在前，其餘依登記順序；有效的 MCP 事件訂閱夾在中間列出。
//! - 選單：Esc 關閉、`x` 停止目前項（先確認）、Enter 查看完整內容（不停止）。
//!   選單只列執行中優先的前幾筆，超出畫面高度的以「另有 N 筆未列出」說明。
//! - 描述沒有時用命令第一行；顯示前清除控制字元（裁決 8）。
//! - 非 TTY 只印清單（裁決 7）。
//! - 停止沿用 `tasks::stop`，原因為 `User`；回報以實際狀態為準，不因按了 `x` 就寫「已停止」。
//! - 使用者停止事件訂閱不喚醒閒置對話；停止通知附在下一則訊息的請求。

mod events;

use crate::tool::bash::tasks::{self, Entry, Status, StopReason};
use crate::tool::mcp::{Listed, SUBSCRIPTIONS};
use oh_my_moda_ui::select_menu::{select_with_key, Pressed};
use std::io::IsTerminal;
use std::time::SystemTime;

const EMPTY: &str = "沒有背景命令。";
const TITLE: &str = "背景命令（x 停止，Enter 查看，Esc 關閉）";
const CLOSED: &str = "已關閉。";
const STOP: &str = "停止";
const KEEP: &str = "取消";
/// 選單保留的畫面列數（標題、說明與提示）。
const MENU_RESERVE_ROWS: usize = 6;
/// 選單項目保留的欄數（游標與編號之外的餘量）。
const MENU_RESERVE_COLS: usize = 8;
/// 停止確認時的按鍵：不設定任何字母（只用 Enter 或 Esc）。
const NO_KEY: u8 = 0;

/// 清除控制字元：`\n`、`\r`、`\t` 改為一個空白（避免前後兩字黏在一起），其餘控制字元刪除。
pub fn sanitize(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            '\n' | '\r' | '\t' => Some(' '),
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

/// 查看用的命令全文：保留換行（方便閱讀），其餘控制字元與 `sanitize` 相同處理。
fn details_text(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            '\n' => Some('\n'),
            '\t' => Some(' '),
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

/// 以顯示寬度截斷到 `cols` 欄內；超出時結尾加 `…`（寬度計算沿用 console）。
fn fit(text: &str, cols: usize) -> String {
    let width = |s: &str| console::measure_text_width(s);
    if width(text) <= cols {
        return text.to_string();
    }
    let budget = cols.saturating_sub(1);
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = width(&c.to_string());
        if used + w > budget {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

fn is_active(entry: &Entry) -> bool {
    matches!(entry.status, Status::Running | Status::Stopping)
}

fn status_label(status: &Status) -> &'static str {
    match status {
        Status::Running => "執行中",
        Status::Stopping => "停止中",
        Status::Exited => "已結束",
        Status::Stopped => "已停止",
    }
}

/// 描述：有描述用描述，沒有用命令第一行；清除控制字元。
fn describe(entry: &Entry) -> String {
    let raw = entry
        .description
        .clone()
        .unwrap_or_else(|| entry.command.lines().next().unwrap_or("").to_string());
    sanitize(&raw)
}

/// 依顯示順序排列：執行中在前，同群內保持登記順序（穩定排序）。
pub fn ordered(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.sort_by_key(|entry| !is_active(entry));
    entries
}

fn line(entry: &Entry, now: SystemTime) -> String {
    let state = match entry.status {
        Status::Running | Status::Stopping => {
            let secs = now.duration_since(entry.started_at).unwrap_or_default().as_secs();
            format!("已執行 {secs}s")
        }
        Status::Exited => match entry.exit_code {
            Some(code) => format!("結束碼 {code}"),
            None => "結束碼未知".to_string(),
        },
        Status::Stopped => match &entry.stop_reason {
            Some(reason) => reason.reason_str().to_string(),
            None => "已停止".to_string(),
        },
    };
    format!(
        "[{}] {} — {} — 輸出：{}",
        status_label(&entry.status),
        describe(entry),
        state,
        sanitize(&entry.output_file.display().to_string()),
    )
}

/// `/tasks` 選單的一項：背景命令，或仍有效的 MCP 事件訂閱。
#[derive(Clone)]
enum Item {
    Command(Entry),
    Event(Listed),
}

/// 依顯示順序排序（純函式，供測試）：執行中的命令、事件訂閱、其餘命令；同群內保持原順序。
fn order_items(mut items: Vec<Item>) -> Vec<Item> {
    items.sort_by_key(|item| match item {
        Item::Command(entry) => match is_active(entry) {
            true => 0,
            false => 2,
        },
        Item::Event(_) => 1,
    });
    items
}

/// 依顯示順序組合清單：執行中的命令、事件訂閱、其餘命令；同群內依登記順序。
fn items() -> Vec<Item> {
    let mut all: Vec<Item> = tasks::list().into_iter().map(Item::Command).collect();
    all.extend(SUBSCRIPTIONS.active().into_iter().map(Item::Event));
    order_items(all)
}

/// 單一項目的清單行。
fn item_line(item: &Item, now: SystemTime) -> String {
    match item {
        Item::Command(entry) => line(entry, now),
        Item::Event(ev) => format!(
            "[訂閱中] {} — MCP 事件 {}（伺服器 {}）",
            sanitize(&ev.description),
            sanitize(&ev.event),
            sanitize(&ev.server),
        ),
    }
}

/// 詢問並等確認：第一項（停止）選 Enter 即為 true，選第二項或 Esc 為 false。
async fn confirm_stop(question: String) -> bool {
    let options = vec![STOP.to_string(), KEEP.to_string()];
    let answer = tokio::task::spawn_blocking(move || {
        select_with_key(|| { println!("{question}"); Ok(()) }, &options, NO_KEY)
    })
    .await;
    matches!(answer, Ok(Ok(Some((0, Pressed::Enter)))))
}

/// 清單文字（已排序、已清除控制字元）；沒有項目時只回一行說明。
pub fn render(entries: Vec<Entry>, now: SystemTime) -> String {
    if entries.is_empty() {
        return EMPTY.to_string();
    }
    ordered(entries)
        .iter()
        .enumerate()
        .map(|(i, entry)| format!("{}. {}", i + 1, line(entry, now)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 目前本行程登記的背景命令與事件訂閱清單（非互動輸出）。
pub fn list_text() -> String {
    let items = items();
    if items.is_empty() {
        return EMPTY.to_string();
    }
    let now = SystemTime::now();
    items
        .iter()
        .enumerate()
        .map(|(i, item)| format!("{}. {}", i + 1, item_line(item, now)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 停止一筆背景命令，原因記為 `User`（裁決 7）。
pub async fn stop_by_user(task_id: &str) -> Result<(), String> {
    tasks::stop(task_id, StopReason::User).await
}

/// 查看單筆的完整內容（不停止）。
fn details(entry: &Entry) -> String {
    format!(
        "命令：\n{}\n描述：{}\n狀態：{}\n輸出：{}",
        details_text(&entry.command),
        describe(entry),
        status_label(&entry.status),
        sanitize(&entry.output_file.display().to_string()),
    )
}

/// 停止流程：以註冊表的現況為準（開選單時的副本可能已過期），確認前後各取一次狀態。
/// 只有確認時仍為執行中才送停止；`Stopping` 不重複送出；已結束的不送訊號。
async fn stop_flow(entry: &Entry) -> String {
    let Some(fresh) = tasks::entry(&entry.task_id) else {
        return "找不到該背景命令。".to_string();
    };
    match fresh.status {
        Status::Running => {}
        Status::Stopping => return format!("正在停止中，未重複送出：{}", describe(&fresh)),
        _ => return format!("未停止：命令目前為「{}」。", status_label(&fresh.status)),
    }

    let question = format!("停止背景命令？{}", describe(&fresh));
    if !confirm_stop(question).await {
        return "已取消，未停止任何命令。".to_string();
    }

    // 確認畫面期間命令可能已結束或已被停止：送訊號前再以註冊表為準。
    let Some(now) = tasks::entry(&entry.task_id) else {
        return "找不到該背景命令。".to_string();
    };
    match now.status {
        Status::Running => {}
        Status::Stopping => return format!("正在停止中，未重複送出：{}", describe(&now)),
        _ => return format!("未停止：命令在確認前{}。", status_label(&now.status)),
    }
    if let Err(e) = stop_by_user(&entry.task_id).await {
        return format!("停止失敗：{}", sanitize(&e));
    }
    match tasks::entry(&entry.task_id) {
        Some(after) if after.status == Status::Stopped && after.stop_reason == Some(StopReason::User) => {
            format!("已停止背景命令：{}", describe(&after))
        }
        Some(after) => format!("未停止：命令在確認前{}。", status_label(&after.status)),
        None => "找不到該背景命令。".to_string(),
    }
}

/// `/tasks` 入口。TTY 時以選單操作；非 TTY 只印清單。
pub async fn run() -> String {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return list_text();
    }
    let items = items();
    if items.is_empty() {
        return EMPTY.to_string();
    }
    let (rows, cols) = console::Term::stdout().size();
    let max_rows = (rows as usize).saturating_sub(MENU_RESERVE_ROWS).max(1);
    let label_cols = (cols as usize).saturating_sub(MENU_RESERVE_COLS).max(10);
    let shown: Vec<Item> = items.iter().take(max_rows).cloned().collect();
    let more = items.len() - shown.len();
    let now = SystemTime::now();
    let options: Vec<String> = shown.iter().map(|item| fit(&item_line(item, now), label_cols)).collect();
    let mut title = if items.iter().any(|item| matches!(item, Item::Event(_))) {
        "背景命令與事件訂閱（x 停止，Enter 查看，Esc 關閉）".to_string()
    } else {
        TITLE.to_string()
    };
    if more > 0 {
        title.push_str(&format!("\n另有 {more} 筆未列出"));
    }

    // 選單是阻塞的讀鍵迴圈，放到阻塞執行緒上執行，不佔住 runtime。
    let picked = tokio::task::spawn_blocking(move || {
        select_with_key(
            || {
                println!("{title}");
                Ok(())
            },
            &options,
            b'x',
        )
    })
    .await;
    let (index, pressed) = match picked {
        Ok(Ok(Some(choice))) => choice,
        _ => return CLOSED.to_string(),
    };
    let item = &shown[index];
    match pressed {
        Pressed::Enter => match item {
            Item::Command(entry) => details(entry),
            Item::Event(ev) => events::details(ev),
        },
        Pressed::Key => match item {
            Item::Command(entry) => stop_flow(entry).await,
            Item::Event(ev) => events::stop(ev).await,
        },
    }
}

#[cfg(test)]
mod tests;
