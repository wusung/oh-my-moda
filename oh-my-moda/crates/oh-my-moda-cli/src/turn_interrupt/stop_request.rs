//! 跨 session 中斷要求（SA-118／REQ-109 AC-109-02）。
//!
//! turn 執行中，該 session 在目錄內登記 `<session_id>.running`（內容 `{"pid":N}`）；
//! 另一個 session 執行 `ommd stop <id>` 時，對存活的登記寫入 `<session_id>.stop`
//!（內容 `{"source_session":"..."}`），執行中的 turn 輪詢到後即以 `session` 來源中斷。
//! 目錄：`OMMD_INTERRUPT_DIR`，預設 `~/.moda/interrupts`。

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

/// 要求方 session id 的環境變數；未設時 `source_session` 為 `"unknown"`（FR-109-05）。
pub const SOURCE_SESSION_ENV: &str = "OMMD_SESSION_ID";

pub fn default_dir() -> PathBuf {
    if let Some(dir) = oh_my_moda_config::env::lookup_env("OMMD_INTERRUPT_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".moda")
        .join("interrupts")
}

fn running_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.running"))
}

fn stop_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.stop"))
}

/// turn 執行期間的登記；drop 時移除登記與未處理的要求。
pub(crate) struct Registration {
    running: PathBuf,
    stop: PathBuf,
}

impl Registration {
    pub(crate) fn new(dir: &Path, id: &str) -> Self {
        let running = running_path(dir, id);
        let stop = stop_path(dir, id);
        // 上一個 turn 結束後才到的要求不得中斷新的 turn。
        let _ = fs::remove_file(&stop);
        if fs::create_dir_all(dir).is_ok() {
            let _ = fs::write(&running, json!({"pid": std::process::id()}).to_string());
        }
        Self { running, stop }
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.running);
        let _ = fs::remove_file(&self.stop);
    }
}

/// 取出並移除本 session 的中斷要求；回傳要求方 session（不可得為 `"unknown"`）。
pub(crate) fn take(dir: &Path, id: &str) -> Option<String> {
    let path = stop_path(dir, id);
    let body = fs::read_to_string(&path).ok()?;
    let _ = fs::remove_file(&path);
    let source = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| v.get("source_session").and_then(Value::as_str).map(str::to_string))
        .filter(|s| !s.is_empty());
    Some(source.unwrap_or_else(|| "unknown".to_string()))
}

/// 對 `id`（完整 id，或 ≥8 字元的前綴）符合且仍存活的執行中 turn 送出中斷要求。
/// `source_session` 為 None 時讀 `OMMD_SESSION_ID`。回傳已送出要求的 session id。
pub fn request_stop(dir: &Path, id: &str, source_session: Option<&str>) -> Vec<String> {
    let source = source_session
        .map(str::to_string)
        .or_else(|| oh_my_moda_config::env::lookup_env(SOURCE_SESSION_ENV))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string());
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut sent = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(running_id) = name.strip_suffix(".running") else { continue };
        let matches = running_id == id || (id.len() >= 8 && running_id.starts_with(id));
        if !matches {
            continue;
        }
        if !registration_alive(&entry.path()) {
            let _ = fs::remove_file(entry.path());
            continue;
        }
        let body = json!({"source_session": source}).to_string();
        if fs::write(stop_path(dir, running_id), body).is_ok() {
            sent.push(running_id.to_string());
        }
    }
    sent.sort();
    sent
}

/// 登記檔內的 pid 是否仍存活（行程已結束的殘留登記視為失效）。
fn registration_alive(path: &Path) -> bool {
    let pid = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.get("pid").and_then(Value::as_u64));
    match pid {
        Some(pid) => pid_alive(pid),
        None => false,
    }
}

#[cfg(unix)]
fn pid_alive(pid: u64) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else { return false };
    // SAFETY: signal 0 只做存在／權限檢查，不送訊號。
    let rc = unsafe { libc::kill(pid, 0) };
    rc == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(not(unix))]
fn pid_alive(_pid: u64) -> bool {
    true
}
