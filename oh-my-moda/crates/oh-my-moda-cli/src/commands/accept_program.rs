//! `ommd accept-program [path]` — 受理程式執行（REQ-108 / FR-108-01～04）。
//!
//! 提供 `[path]` 時，將該程式（以 SHA-256 雜湊與正規化路徑）加入本機允許清單；
//! 未提供時，列出最近變更的程式（依受理時間遞減）。唯讀本機檔案，不發任何
//! 網路請求，不改動 Claude Code 執行時期狀態；不存在的路徑以明確錯誤與非零
//! 退出碼結束（NFR-108-01／02）。
//!
//! 允許清單預設寫 `~/.moda/accepted-programs.json`（與 sessions/paste-cache 同一
//! ~/.moda 慣例），可用 `OMMD_ACCEPT_PROGRAM_DATA_FILE` 覆寫（測試用）。資料模型與
//! 讀取在 `oh_my_moda_config::accepted_programs`，agent 的 Bash 權限閘門讀同一份清單：
//! 受理且大小／SHA-256 相符的程式視同 allow 規則放行，受理後變更則拒絕（SA-117、AC-108-01）。

use oh_my_moda_agent::cli_session_store::atomic_write;
use oh_my_moda_config::accepted_programs::{
    data_file, hash_file, load as load_programs, load_for_update, AcceptedProgram,
};
use oh_my_moda_config::env::ensure_dir_700;
use oh_my_moda_config::file_update::in_place;
use std::path::{Path, PathBuf};
use std::process;

/// 目前 UTC 時間（ISO-8601）。
/// 毫秒精度：同一秒內先後受理的程式仍能依受理先後排序（秒精度時排序結果不確定）。
fn now_utc() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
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
    let mut programs = load_for_update(data_file).map_err(|e| e.to_string())?;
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
    write_list(data_file, &json).map_err(|e| format!("寫入允許清單失敗: {e}"))?;
    Ok(format!(
        "已受理程式：{}\n  雜湊（SHA-256）：{}\n  大小：{} 位元組\n  允許清單：{}\n",
        path.display(),
        hash,
        metadata.len(),
        data_file.display()
    ))
}

/// 清單在受沙箱保護的 `~/.moda` 下，既有檔原地寫入（D-375）。
fn write_list(data_file: &Path, json: &str) -> std::io::Result<()> {
    if !in_place::overwrite(data_file, json.as_bytes(), in_place::mode(0o600))? {
        atomic_write(data_file, json).map_err(std::io::Error::other)?;
    }
    Ok(())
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
