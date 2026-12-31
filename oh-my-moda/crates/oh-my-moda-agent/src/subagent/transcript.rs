//! 子代理自己的對話紀錄（REQ-310 FR-310-30）：有紀錄器才會自動壓縮，內容不進主對話。

use crate::agent::Agent;
use crate::history::HistoryRecorder;
use crate::tool::output_limit::store::create_own_dir;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// 給剛建立、還沒執行的子代理一個新的紀錄器。
///
/// `parent` 是啟動者的紀錄檔：
/// - 父檔案的上層目錄名稱是 `subagents`（子代理再啟動子代理）→ 同一個目錄；
/// - 檔名以 `.messages.jsonl` 結尾（主會話紀錄檔）→ `<會話目錄>/<id>/subagents/agent-<子代理 uuid>.jsonl`；
/// - 其他或 `None`（`--no-session-persistence`）→ `in_memory()`。
///
/// `<id>`（會話目錄）與 `subagents` 兩層目錄用 `create_own_dir` 建立（0700；
/// 符號連結或屬於他人回錯誤）。任何錯誤降為 `in_memory()`，子代理照常執行。
/// 紀錄檔以 `HistoryRecorder::open` 開啟，檔案 0600。
pub(crate) fn recorded(mut agent: Agent, parent: Option<&Path>, id: &Uuid) -> Agent {
    let path = match parent.and_then(|p| {
        // 巢狀子代理：父檔已在 `subagents` 目錄內 → 同一個目錄，不建立第二層。
        if p.parent().is_some_and(|d| d.file_name().is_some_and(|n| n == "subagents")) {
            return p.parent().map(|d| d.join(format!("agent-{id}.jsonl")));
        }
        // 主會話紀錄檔 `<會話目錄>/<id>.messages.jsonl` →
        // `<會話目錄>/<id>/subagents/agent-<子代理 uuid>.jsonl`。
        let stem = p.file_name()?.to_str()?.strip_suffix(".messages.jsonl")?;
        if stem.is_empty() {
            return None;
        }
        p.parent().map(|d| d.join(stem).join("subagents").join(format!("agent-{id}.jsonl")))
    }) {
        Some(path) => path,
        None => return in_memory(agent),
    };
    let subagents_dir = match path.parent() {
        Some(d) => d,
        None => return in_memory(agent),
    };
    let id_dir = match subagents_dir.parent() {
        Some(d) => d,
        None => return in_memory(agent),
    };
    // 只建立 `<id>` 與 `subagents` 兩層，不可對會話目錄本身呼叫。
    if create_own_dir(id_dir).is_err() || create_own_dir(subagents_dir).is_err() {
        return in_memory(agent);
    }
    agent.history_recorder = Some(HistoryRecorder::open(path, Vec::new()));
    agent
}

fn in_memory(mut agent: Agent) -> Agent {
    agent.history_recorder = Some(HistoryRecorder::in_memory());
    agent
}

/// `subagents` 目錄內屬於自己建立的子代理紀錄檔：`agent-<uuid>.jsonl`（uuid 用 36 字元的寫法）。
pub(crate) fn is_own_subagent_file(entry: &fs::DirEntry) -> io::Result<bool> {
    Ok(entry.file_type()?.is_file() && entry.file_name().to_str().is_some_and(is_own_subagent_name))
}

/// 子代理紀錄檔名稱：`agent-` 前綴 + 36 字元的連字符 uuid + `.jsonl` 後綴。
fn is_own_subagent_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".jsonl") else { return false };
    let Some(uuid_str) = stem.strip_prefix("agent-") else { return false };
    uuid_str.len() == uuid::fmt::Hyphenated::LENGTH && Uuid::try_parse(uuid_str).is_ok()
}

/// `recorded` 的反向：子代理紀錄檔 `<目錄>/<id>/subagents/agent-<uuid>.jsonl`
/// → 主會話紀錄檔 `<目錄>/<id>.messages.jsonl`；不是這個結構時回 `None`。
pub(crate) fn main_session(path: &Path) -> Option<PathBuf> {
    let subagents = path.parent()?;
    if subagents.file_name()? != "subagents" {
        return None;
    }
    let id_dir = subagents.parent()?;
    let id = id_dir.file_name()?.to_str()?;
    let name = path.file_name()?.to_str()?;
    let uuid_str = name.strip_prefix("agent-")?.strip_suffix(".jsonl")?;
    if Uuid::try_parse(uuid_str).is_err() {
        return None;
    }
    // `id_dir` 是 `<目錄>/<id>`，主會話檔在其旁邊：`<目錄>/<id>.messages.jsonl`。
    id_dir.parent().map(|d| d.join(format!("{id}.messages.jsonl")))
}

#[cfg(all(test, unix))]
mod tests;
