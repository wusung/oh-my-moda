//! `/tasks`（SA-191 裁決 7、8）：列出本會話的背景命令；在 TTY 可選一筆停止（原因 `User`）。
//!
//! - 排序：執行中（含停止中）在前，其餘依登記順序。
//! - 描述沒有時用命令第一行；命令與描述顯示前清除控制字元（裁決 8）。
//! - 非 TTY 只印清單（裁決 7）。選單取消（Esc／Ctrl-C）不停止任何命令。
//! - 停止沿用 `tasks::stop`，原因為 `User`；不另寫一套停止流程。

use crate::tool::bash::tasks::{self, Entry, Status, StopReason};
use std::io::IsTerminal;
use std::time::SystemTime;

const EMPTY: &str = "沒有背景命令。";
const CLOSE: &str = "關閉";
const STOP: &str = "停止";
const KEEP: &str = "取消";

/// 清除控制字元（含換行與 ESC），避免命令文字改寫終端畫面。
pub fn sanitize(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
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

/// 目前本行程登記的背景命令清單（非互動輸出）。
pub fn list_text() -> String {
    render(tasks::list(), SystemTime::now())
}

/// 停止一筆背景命令，原因記為 `User`（裁決 7）。
pub async fn stop_by_user(task_id: &str) -> Result<(), String> {
    tasks::stop(task_id, StopReason::User).await
}

/// `/tasks` 入口。TTY 時以選單選一筆；非 TTY 只印清單。
pub async fn run() -> String {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return list_text();
    }
    let entries = ordered(tasks::list());
    if entries.is_empty() {
        return EMPTY.to_string();
    }
    let intro = render(entries.clone(), SystemTime::now());
    let mut options: Vec<String> = entries
        .iter()
        .enumerate()
        .map(|(i, entry)| format!("{}. {}", i + 1, describe(entry)))
        .collect();
    options.push(CLOSE.to_string());

    // 選單是阻塞的讀鍵迴圈，放到阻塞執行緒上執行，不佔住 runtime。
    let picked = tokio::task::spawn_blocking(move || {
        oh_my_moda_ui::select_menu::select(
            || {
                println!("{intro}");
                Ok(())
            },
            &options,
        )
    })
    .await;
    let index = match picked {
        Ok(Ok(Some(index))) if index < entries.len() => index,
        _ => return "已取消。".to_string(),
    };
    let entry = &entries[index];
    if !is_active(entry) {
        return format!("此命令已不在執行中，未停止：{}", describe(entry));
    }

    let confirm = vec![STOP.to_string(), KEEP.to_string()];
    let question = format!("停止背景命令？{}", describe(entry));
    let answer = tokio::task::spawn_blocking(move || {
        oh_my_moda_ui::select_menu::select(
            || {
                println!("{question}");
                Ok(())
            },
            &confirm,
        )
    })
    .await;
    match answer {
        Ok(Ok(Some(0))) => match stop_by_user(&entry.task_id).await {
            Ok(()) => format!("已停止背景命令：{}", describe(entry)),
            Err(e) => format!("停止失敗：{}", sanitize(&e)),
        },
        _ => "已取消，未停止任何命令。".to_string(),
    }
}

#[cfg(test)]
mod tests;
