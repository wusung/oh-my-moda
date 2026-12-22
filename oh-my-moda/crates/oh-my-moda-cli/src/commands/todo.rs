//! `ommd todo` — 待辦事項管理（REQ-241）。
//!
//! 在會話狀態中維護待辦清單（新增、列出、標記完成、移除），
//! 不依賴外部服務（NFR-241-01）。

use crate::*;
use oh_my_moda_agent::cli_session_store::{SessionError, SessionStore};
use oh_my_moda_agent::todo::{
    load_todos_for_session, save_todos_for_session, TodoItem, TodoList, TodoStatus,
};
use std::fs;
use uuid::Uuid;

/// CLI entry point for `ommd todo <subcommand>`.
pub(crate) fn run(cmd: TodoCommand) {
    if let Err(e) = run_with_store(&SessionStore::with_default_dir(), cmd) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}

/// 純函數：以給定的 store 執行（供測試複用）。
pub(crate) fn run_with_store(
    store: &SessionStore,
    cmd: TodoCommand,
) -> Result<(), String> {
    match cmd {
        TodoCommand::List { session_id } => {
            let id = parse_session_id(&session_id)?;
            let list = load_todos_for_session(store, &id)
                .map_err(|e| format!("讀取會話待辦失敗：{e}"))?;
            print_list(&list);
            Ok(())
        }
        TodoCommand::Create { session_id, content } => {
            let id = parse_session_id(&session_id)?;
            let mut list = load_todos_for_session(store, &id)
                .map_err(|e| format!("讀取會話待辦失敗：{e}"))?;
            let new_id = list.add(content.clone());
            save_todos_for_session(store, &id, &list)
                .map_err(|e| format!("寫入會話待辦失敗：{e}"))?;
            println!("已新增待辦 #{new_id}：{content}");
            Ok(())
        }
        TodoCommand::MarkComplete { session_id, id } => {
            let session = parse_session_id(&session_id)?;
            let mut list = load_todos_for_session(store, &session)
                .map_err(|e| format!("讀取會話待辦失敗：{e}"))?;
            if !list.set_status(&id, TodoStatus::Completed) {
                return Err(format!("找不到 id 為 {id} 的待辦事項"));
            }
            save_todos_for_session(store, &session, &list)
                .map_err(|e| format!("寫入會話待辦失敗：{e}"))?;
            println!("已標記待辦 #{id} 為完成");
            Ok(())
        }
        TodoCommand::Remove { session_id, id } => {
            let session = parse_session_id(&session_id)?;
            let mut list = load_todos_for_session(store, &session)
                .map_err(|e| format!("讀取會話待辦失敗：{e}"))?;
            if !list.remove(&id) {
                return Err(format!("找不到 id 為 {id} 的待辦事項"));
            }
            save_todos_for_session(store, &session, &list)
                .map_err(|e| format!("寫入會話待辦失敗：{e}"))?;
            println!("已移除待辦 #{id}");
            Ok(())
        }
    }
}

fn parse_session_id(s: &str) -> Result<Uuid, String> {
    Uuid::parse_str(s).map_err(|e| format!("無效的 --session-id '{s}': {e}"))
}

fn print_list(list: &TodoList) {
    if list.is_empty() {
        println!("待辦清單：目前無待辦事項。");
        return;
    }
    println!("待辦清單：");
    for item in &list.items {
        let mark = match item.status {
            TodoStatus::Completed => "✓",
            TodoStatus::InProgress => "▸",
            TodoStatus::Pending => " ",
        };
        println!("  [{mark}] #{}{} {}", item.id, status_suffix(&item.status), item.content);
    }
}

fn status_suffix(status: &TodoStatus) -> &'static str {
    match status {
        TodoStatus::Completed => "（已完成）",
        TodoStatus::InProgress => "（進行中）",
        TodoStatus::Pending => "",
    }
}

/// `ommd todo` 的子命令（clap Subcommand，字母序）。
#[derive(Debug, clap::Subcommand)]
pub(crate) enum TodoCommand {
    /// 列出目前會話的待辦清單。
    List {
        /// 會話 UUID
        #[arg(long)]
        session_id: String,
    },
    /// 新增一筆待辦。
    Create {
        /// 會話 UUID
        #[arg(long)]
        session_id: String,
        /// 待辦內容
        #[arg(long)]
        content: String,
    },
    /// 將待辦標記為完成。
    MarkComplete {
        /// 會話 UUID
        #[arg(long)]
        session_id: String,
        /// 待辦 id
        #[arg(long)]
        id: String,
    },
    /// 移除一筆待辦。
    Remove {
        /// 會話 UUID
        #[arg(long)]
        session_id: String,
        /// 待辦 id
        #[arg(long)]
        id: String,
    },
}

#[cfg(test)]
mod tests;
