//! `ommd accept-program [path]` — 受理程式執行（REQ-108 / FR-108-01～04）。
//!
//! 提供 `[path]` 時，將該程式（以 SHA-256 雜湊與正規化路徑）加入本機允許清單；
//! 未提供時，列出最近變更的程式（依受理時間遞減）。唯讀本機檔案，不發任何
//! 網路請求，不改動 Claude Code 執行時期狀態；不存在的路徑以明確錯誤與非零
//! 退出碼結束（NFR-108-01／02）。
//!
//! 允許清單預設寫 `~/.moda/accepted-programs.json`（與 sessions/paste-cache 同一
//! ~/.moda 慣例），可用 `OMMD_ACCEPT_PROGRAM_DATA_FILE` 覆寫（測試用）。

use crate::*;
use oh_my_moda_agent::cli_session_store::atomic_write;
use oh_my_moda_config::env::ensure_dir_700;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process;

const DATA_FILE_NAME: &str = "accepted-programs.json";
const DATA_FILE_ENV: &str = "OMMD_ACCEPT_PROGRAM_DATA_FILE";

/// 允許清單單一筆記錄。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct AcceptedProgram {
    /// 使用者給定的路徑。
    pub(crate) path: String,
    /// 正規化後的絕對路徑（主鍵）。
    pub(crate) canonical_path: String,
    /// 程式檔案的 SHA-256 雜湊（十六進位）。
    pub(crate) hash: String,
    /// 檔案大小（位元組）。
    pub(crate) size: u64,
    /// 受理時間（UTC ISO-8601）。
    pub(crate) accepted_at: String,
}

/// 允許清單容器。
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct AcceptedPrograms {
    pub(crate) programs: Vec<AcceptedProgram>,
}

/// 允許清單檔路徑：`OMMD_ACCEPT_PROGRAM_DATA_FILE` > `~/.moda/accepted-programs.json`。
fn data_file() -> PathBuf {
    std::env::var(DATA_FILE_ENV)
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(PathBuf::new)
                .join(".moda")
                .join(DATA_FILE_NAME)
        })
}

/// 載入允許清單；檔案不存在或損壞時回傳空清單（fail-open）。
fn load_programs(path: &Path) -> AcceptedPrograms {
    match std::fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => AcceptedPrograms::default(),
    }
}

/// SHA-256 雜湊檔案內容。
fn hash_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("無法讀取檔案 '{}': {}", path.display(), e))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

/// 目前 UTC 時間（ISO-8601）。
fn now_utc() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// `accept-program [path]` 核心邏輯；回傳要印到 stdout 的訊息。
pub(crate) fn run_with(path: Option<&Path>, data_file: &Path) -> Result<String, String> {
    match path {
        Some(p) => accept_program(p, data_file),
        None => list_programs(data_file),
    }
}

fn accept_program(path: &Path, data_file: &Path) -> Result<String, String> {
    // NFR-108-02: 不存在的路徑 → 明確錯誤（由 run() 轉成非零退出碼）。
    let metadata = std::fs::metadata(path)
        .map_err(|e| format!("找不到程式 '{}': {}", path.display(), e))?;
    if !metadata.is_file() {
        return Err(format!("'{}' 不是一般檔案，無法受理", path.display()));
    }
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("無法正規化路徑 '{}': {}", path.display(), e))?;
    let hash = hash_file(path)?;
    let entry = AcceptedProgram {
        path: path.to_string_lossy().to_string(),
        canonical_path: canonical.to_string_lossy().to_string(),
        hash: hash.clone(),
        size: metadata.len(),
        accepted_at: now_utc(),
    };
    let mut programs = load_programs(data_file);
    // 以 canonical path 為主鍵：重複受理時更新既有紀錄，不重複條目。
    if let Some(existing) = programs
        .programs
        .iter_mut()
        .find(|e| e.canonical_path == entry.canonical_path)
    {
        *existing = entry;
    } else {
        programs.programs.push(entry);
    }
    let json = serde_json::to_string_pretty(&programs)
        .map_err(|e| format!("序列化允許清單失敗: {e}"))?;
    if let Some(parent) = data_file.parent() {
        ensure_dir_700(parent).map_err(|e| format!("無法建立資料目錄: {e}"))?;
    }
    atomic_write(data_file, &json)
        .map_err(|e| format!("寫入允許清單失敗: {e}"))?;
    Ok(format!(
        "已受理程式：{}\n  雜湊（SHA-256）：{}\n  大小：{} 位元組\n  允許清單：{}\n",
        path.display(),
        hash,
        metadata.len(),
        data_file.display()
    ))
}

fn list_programs(data_file: &Path) -> Result<String, String> {
    let programs = load_programs(data_file);
    let mut out = String::new();
    out.push_str("ommd accept-program\n");
    out.push_str("===================\n");
    out.push_str("\n");
    if programs.programs.is_empty() {
        out.push_str("尚無受理程式（允許清單為空）。\n");
        return Ok(out);
    }
    let mut items: Vec<&AcceptedProgram> = programs.programs.iter().collect();
    // 最近受理（變更）的排在最前（ISO-8601 字串可直接字典排序）。
    items.sort_by(|a, b| b.accepted_at.cmp(&a.accepted_at));
    out.push_str("最近變更的程式（依受理時間遞減）：\n");
    for p in &items {
        out.push_str(&format!(
            "  {}  | hash={}  | {} bytes  | accepted at {}\n",
            p.path, p.hash, p.size, p.accepted_at
        ));
    }
    Ok(out)
}

/// 對外入口：印出成功訊息到 stdout；錯誤則印至 stderr 並以非零退出碼結束。
pub(crate) fn run(path: Option<PathBuf>) {
    let data_file = data_file();
    match run_with(path.as_deref(), &data_file) {
        Ok(out) => {
            print!("{out}");
        }
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests;
