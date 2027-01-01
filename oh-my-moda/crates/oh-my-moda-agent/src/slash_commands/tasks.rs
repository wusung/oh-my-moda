//! `/tasks`（SA-191 裁決 7、8）：列出本會話的背景項目（背景命令與非行程工作）；在 TTY 以選單操作。
//!
//! - 排序：執行中（含停止中）在前，其餘依登記順序；有效的 MCP 事件訂閱夾在中間列出。
//! - 選單：Esc 關閉、`x` 停止目前項（先確認）、Enter 查看完整內容（不停止）。
//!   選單只列執行中優先的前幾筆，超出畫面高度的以「另有 N 筆未列出」說明。
//! - 描述沒有時用命令第一行；顯示前清除控制字元（裁決 8）。
//! - 非 TTY 只印清單（裁決 7）。
//! - 停止沿用 `background::stop`，原因為 `User`；查兩個註冊表（tasks 與 jobs）；回報以實際狀態為準，不因按了 `x` 就寫「已停止」。
//! - 使用者停止事件訂閱不喚醒閒置對話；停止通知附在下一則訊息的請求。

mod events;

use crate::background::{self, jobs::{Job, State}};
use crate::tool::bash::tasks::{self, Entry, Status, StopReason};
use crate::tool::mcp::{Listed, SUBSCRIPTIONS};
use oh_my_moda_ui::select_menu::{select_with_key, Pressed};
use std::io::IsTerminal;
use std::time::SystemTime;

const EMPTY: &str = "沒有背景項目。";
const TITLE: &str = "背景項目（x 停止，Enter 查看，Esc 關閉）";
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

/// `/tasks` 選單的一項：背景命令，非行程工作，或仍有效的 MCP 事件訂閱。
#[derive(Clone)]
enum Item {
    Command(Entry),
    Job(Job),
    Event(Listed),
}

fn is_active_job(job: &Job) -> bool {
    matches!(job.state, State::Running | State::Stopping(_))
}

/// 依顯示順序排序（純函式，供測試）：執行中的命令、事件訂閱、其餘命令；同群內保持原順序。
fn order_items(mut items: Vec<Item>) -> Vec<Item> {
    items.sort_by_key(|item| match item {
        Item::Command(entry) => match is_active(entry) {
            true => 0,
            false => 2,
        },
        Item::Job(job) => match is_active_job(job) {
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
    all.extend(background::jobs::list().into_iter().map(Item::Job));
    all.extend(SUBSCRIPTIONS.active().into_iter().map(Item::Event));
    order_items(all)
}

/// 非行程工作的狀態標籤。
fn state_label_for_job(state: &State) -> &'static str {
    match state {
        State::Running => "執行中",
        State::Stopping(_) => "停止中",
        State::Completed => "已完成",
        State::Failed => "失敗",
        State::Stopped(_) => "已停止",
    }
}

/// 非行程工作的種類標籤。
fn job_kind_label(job: &Job) -> &'static str {
    match &job.kind {
        crate::background::jobs::Kind::Mcp { .. } => "MCP",
        crate::background::jobs::Kind::Agent { .. } => "子代理",
    }
}

/// 非行程工作的描述文字（清除控制字元）。
fn job_describe(job: &Job) -> String {
    match &job.kind {
        crate::background::jobs::Kind::Mcp { server, tool } => {
            sanitize(&format!("{server}/{tool}"))
        }
        crate::background::jobs::Kind::Agent { description, .. } => sanitize(description),
    }
}

/// 非行程工作的單行顯示：種類、描述、狀態、執行時間／結果、id。
fn job_line(job: &Job, now: SystemTime) -> String {
    let state = match &job.state {
        State::Running | State::Stopping(_) => {
            let secs = now.duration_since(job.started_at).unwrap_or_default().as_secs();
            format!("已執行 {secs}s")
        }
        State::Completed => "已完成".to_string(),
        State::Failed => match &job.outcome {
            Some(crate::background::jobs::Outcome::Failed { error, .. }) => sanitize(error),
            _ => "失敗".to_string(),
        },
        State::Stopped(reason) => reason.reason_str().to_string(),
    };
    format!(
        "[{}] {} {} — {} — {}",
        state_label_for_job(&job.state),
        job_kind_label(job),
        job_describe(job),
        state,
        job.id,
    )
}

/// 單一項目的清單行。
fn item_line(item: &Item, now: SystemTime) -> String {
    match item {
        Item::Command(entry) => line(entry, now),
        Item::Job(job) => job_line(job, now),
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

/// 非行程工作的完整內容（不停止，未受信任內容已清除控制字元）。
fn details_job(job: &Job) -> String {
    let kind_desc = match &job.kind {
        crate::background::jobs::Kind::Mcp { server, tool } => {
            sanitize(&format!("MCP {server}/{tool}"))
        }
        crate::background::jobs::Kind::Agent { description, .. } => sanitize(description),
    };
    let outcome = match &job.outcome {
        Some(crate::background::jobs::Outcome::Completed { result, .. }) => {
            format!("已完成：{}", sanitize(result))
        }
        Some(crate::background::jobs::Outcome::Failed { error, .. }) => {
            format!("失敗：{}", sanitize(error))
        }
        None => "尚未完成".to_string(),
    };
    format!(
        "種類：{}\n描述：{}\n狀態：{}\n結果：{}",
        job_kind_label(job),
        kind_desc,
        state_label_for_job(&job.state),
        outcome,
    )
}

/// 停止流程：以註冊表的現況為準（開選單時的副本可能已過期），確認前後各取一次狀態。
/// 只有確認時仍為執行中才送停止；`Stopping` 不重複送出；已結束的不送訊號。
/// `is_job` 為 true 時查 `jobs` 註冊表，false 時查 `tasks` 註冊表。
async fn stop_flow(id: &str, is_job: bool) -> String {
    // 第一次取狀態：只有 Running 才會詢問並送停止；Stopping 不重複送出。
    let (fresh_status, fresh_desc) = if is_job {
        match background::jobs::entry(id) {
            Some(j) => {
                let desc = job_describe(&j);
                match j.state {
                    State::Running => (true, desc),
                    State::Stopping(_) => {
                        return format!("正在停止中，未重複送出：{desc}");
                    }
                    _ => {
                        return format!(
                            "未停止：項目目前為「{}」。",
                            state_label_for_job(&j.state)
                        );
                    }
                }
            }
            None => return "找不到該背景項目。".to_string(),
        }
    } else {
        match tasks::entry(id) {
            Some(e) => {
                let desc = describe(&e);
                match e.status {
                    Status::Running => (true, desc),
                    Status::Stopping => {
                        return format!("正在停止中，未重複送出：{desc}");
                    }
                    _ => {
                        return format!(
                            "未停止：命令目前為「{}」。",
                            status_label(&e.status)
                        );
                    }
                }
            }
            None => return "找不到該背景命令。".to_string(),
        }
    };

    let question = if is_job {
        format!("停止背景項目？{fresh_desc}")
    } else {
        format!("停止背景命令？{fresh_desc}")
    };
    if !confirm_stop(question).await {
        return "已取消，未停止任何命令。".to_string();
    }

    // 確認畫面期間命令可能已結束或已被停止：送訊號前再以註冊表為準。
    let still_running = if is_job {
        match background::jobs::entry(id) {
            Some(j) => matches!(j.state, State::Running),
            None => false,
        }
    } else {
        match tasks::entry(id) {
            Some(e) => matches!(e.status, Status::Running),
            None => false,
        }
    };
    if !still_running {
        if is_job {
            match background::jobs::entry(id) {
                Some(j) => match j.state {
                    State::Stopping(_) => {
                        return format!("正在停止中，未重複送出：{}", job_describe(&j));
                    }
                    _ => {
                        return format!(
                            "未停止：項目在確認前{}。",
                            state_label_for_job(&j.state)
                        );
                    }
                },
                None => return "找不到該背景項目。".to_string(),
            }
        } else {
            match tasks::entry(id) {
                Some(e) => match e.status {
                    Status::Stopping => {
                        return format!("正在停止中，未重複送出：{}", describe(&e));
                    }
                    _ => {
                        return format!(
                            "未停止：命令在確認前{}。",
                            status_label(&e.status)
                        );
                    }
                },
                None => return "找不到該背景命令。".to_string(),
            }
        }
    }

    if let Err(e) = background::stop(id, StopReason::User).await {
        return match e {
            background::StopError::NotFound => "找不到該背景項目。".to_string(),
        };
    }

    if is_job {
        match background::jobs::entry(id) {
            Some(j) if matches!(j.state, State::Stopped(_)) => {
                format!("已停止背景項目：{}", job_describe(&j))
            }
            Some(j) => format!("未停止：項目在確認前{}。", state_label_for_job(&j.state)),
            None => "找不到該背景項目。".to_string(),
        }
    } else {
        match tasks::entry(id) {
            Some(after) if after.status == Status::Stopped && after.stop_reason == Some(StopReason::User) => {
                format!("已停止背景命令：{}", describe(&after))
            }
            Some(after) => format!("未停止：命令在確認前{}。", status_label(&after.status)),
            None => "找不到該背景命令。".to_string(),
        }
    }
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
            Item::Job(job) => details_job(job),
            Item::Event(ev) => events::details(ev),
        },
        Pressed::Key => match item {
            Item::Command(entry) => stop_flow(&entry.task_id, false).await,
            Item::Job(job) => stop_flow(&job.id, true).await,
            Item::Event(ev) => events::stop(ev).await,
        },
    }
}

#[cfg(test)]
mod tests;
