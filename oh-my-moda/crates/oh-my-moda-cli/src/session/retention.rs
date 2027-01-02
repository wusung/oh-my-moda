//! 保留期 sweep（REQ-176）：啟動時於背景刪除超過 `cleanupPeriodDays` 的 session 與 plan 檔。
//!
//! - session 目錄（ommd 專屬）：超期 `<id>.json`（依 record 內 `last_used_unix`，缺失時用
//!   `created_unix`）連同 `<id>.messages.jsonl`，先刪 messages 後刪 record（FR-176-05）；
//!   record 不可解析、或 record 內 `id` 與檔名不符 → 不刪。`<id>` 不限 UUID 形式。
//! - 孤兒 `<id>.messages.jsonl`（無對應 record）：mtime 超期即刪。
//! - plans 目錄：`<session-id>-<seq>.md`，mtime 超期即刪（FR-176-12）。預設 `~/.moda/plans`
//!   為 ommd 專屬，session-id 不限形式；自訂 plansDirectory 只認 UUID（ommd 建立的檔名），
//!   避免誤刪使用者自己的 `notes-1.md`。
//! - 存檔的工具輸出 `<id>/tool-results`（REQ-294 FR-294-07）：隨 session 一起刪除，見 [`tool_results`]。
//! - scratchpad（REQ-197 FR-197-04）：隨 session 一起刪除，見 [`scratchpad`]。
//! - 短命子命令（如 `session list`）結束前以 [`finish_startup_sweep`] 限時等待 sweep 完成。
//!
//! 全程 best-effort：單檔失敗只計數、不中止；不寫 stdout；僅 debug 時 stderr 一行統計（FR-176-06）。
mod scratchpad;
mod tool_results;

use serde::Deserialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const SECS_PER_DAY: u64 = 86_400;

/// 單次 sweep 的統計（`--debug` 一行輸出用）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SweepStats {
    /// 檔名符合 session／plan 格式而被檢查的檔案數。
    pub candidates: u64,
    /// 實際刪除的檔案數（scratchpad 與 tool-results 以目錄計，一個 session 各算 1）。
    pub deleted: u64,
    /// 無法判定年齡而保守保留的檔案數。
    pub skipped: u64,
    /// 刪除或讀取失敗（NotFound 除外）的次數。
    pub errors: u64,
}

impl SweepStats {
    /// `--debug` 統計行（stderr）。
    pub fn debug_line(&self) -> String {
        format!(
            "ommd: debug: session cleanup sweep: candidates={} deleted={} skipped={} errors={}",
            self.candidates, self.deleted, self.skipped, self.errors
        )
    }
}

/// record 判定所需的最小結構（NFR-176-03）。
#[derive(Deserialize)]
struct RecordAge {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    last_used_unix: Option<u64>,
    #[serde(default)]
    created_unix: Option<u64>,
}

fn unix_secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn mtime_unix(path: &Path) -> Option<u64> {
    let meta = fs::symlink_metadata(path).ok()?;
    meta.modified().ok().map(unix_secs)
}

/// unlink；NotFound（並發 sweep 已刪）視為成功但不計入 deleted（FR-176-07）。
fn remove(path: &Path, stats: &mut SweepStats) {
    match fs::remove_file(path) {
        Ok(()) => stats.deleted += 1,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(_) => stats.errors += 1,
    }
}

fn is_uuid(s: &str) -> bool {
    Uuid::parse_str(s).is_ok()
}

/// session 檔名主幹：非空、非隱藏檔（`.` 開頭）。
fn is_session_stem(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('.')
}

/// 判定 record 的最後使用時間；不可讀、不可解析、`id` 與檔名主幹不符、兩欄皆缺 → `None`（不刪）。
fn record_last_used(path: &Path, stem: &str) -> Option<u64> {
    let raw = fs::read_to_string(path).ok()?;
    let rec: RecordAge = serde_json::from_str(&raw).ok()?;
    if rec.id.as_deref() != Some(stem) {
        return None;
    }
    rec.last_used_unix.or(rec.created_unix)
}

/// 列出目錄內一般檔案的檔名；目錄不存在或不可讀 → 空。
fn file_names(dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    rd.flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect()
}

/// session 目錄 sweep（FR-176-04／05）。回傳判定為超期而刪除的 session id。
pub fn sweep_sessions(dir: &Path, period_secs: u64, now: u64, stats: &mut SweepStats) -> Vec<String> {
    let mut expired = Vec::new();
    for name in file_names(dir) {
        if let Some(id) = name.strip_suffix(".messages.jsonl") {
            if !is_session_stem(id) || dir.join(format!("{id}.json")).exists() {
                continue; // 有 record 者隨 record 一起處理
            }
            stats.candidates += 1;
            match mtime_unix(&dir.join(&name)) {
                Some(m) if now.saturating_sub(m) > period_secs => {
                    remove(&dir.join(&name), stats);
                    expired.push(id.to_string());
                }
                Some(_) => {}
                None => stats.skipped += 1,
            }
        } else if let Some(id) = name.strip_suffix(".json") {
            if !is_session_stem(id) {
                continue;
            }
            stats.candidates += 1;
            let record = dir.join(&name);
            match record_last_used(&record, id) {
                Some(t) if now.saturating_sub(t) > period_secs => {
                    // 先 messages 後 record，避免製造孤兒（FR-176-05）。
                    let messages = dir.join(format!("{id}.messages.jsonl"));
                    if messages.exists() {
                        remove(&messages, stats);
                    }
                    remove(&record, stats);
                    expired.push(id.to_string());
                }
                Some(_) => {}
                None => stats.skipped += 1,
            }
        }
    }
    tool_results::sweep(dir, &expired, period_secs, now, stats);
    expired
}

/// plan 檔名 `<session-id>-<seq>.md`（seq 為數字）；`uuid_only` 時 session-id 須為 UUID。
fn plan_name_matches(name: &str, uuid_only: bool) -> bool {
    let Some(stem) = name.strip_suffix(".md") else { return false };
    let Some((sid, seq)) = stem.rsplit_once('-') else { return false };
    let sid_ok = if uuid_only { is_uuid(sid) } else { is_session_stem(sid) };
    !seq.is_empty() && seq.bytes().all(|b| b.is_ascii_digit()) && sid_ok
}

/// 自訂 plansDirectory 的 plan 檔名（session-id 為 UUID，即 ommd 建立的檔名）。
#[cfg(test)]
fn is_plan_file(name: &str) -> bool {
    plan_name_matches(name, true)
}

/// plans 目錄 sweep（FR-176-12）：依 mtime。預設目錄（ommd 專屬）不限 session-id 形式。
pub fn sweep_plans(dir: &Path, period_secs: u64, now: u64, stats: &mut SweepStats) {
    let uuid_only = plans_dir("").as_deref() != Some(dir);
    for name in file_names(dir).into_iter().filter(|n| plan_name_matches(n, uuid_only)) {
        stats.candidates += 1;
        let path = dir.join(&name);
        match mtime_unix(&path) {
            Some(m) if now.saturating_sub(m) > period_secs => remove(&path, stats),
            Some(_) => {}
            None => stats.skipped += 1,
        }
    }
}

/// 同步執行一次完整 sweep（session＋plans＋scratchpad）。`now` 由呼叫端提供以利測試。
pub fn sweep(sessions_dir: &Path, plans_dir: Option<&Path>, scratchpads: Option<&Path>, days: u64, now: SystemTime) -> SweepStats {
    let period = days.max(1).saturating_mul(SECS_PER_DAY);
    let now = unix_secs(now);
    let mut stats = SweepStats::default();
    let expired = sweep_sessions(sessions_dir, period, now, &mut stats);
    if let Some(p) = plans_dir {
        sweep_plans(p, period, now, &mut stats);
    }
    if let Some(tree) = scratchpads {
        scratchpad::sweep(tree, sessions_dir, &expired, period, now, &mut stats);
    }
    stats
}

/// 解析 `permissions.plansDirectory`：與 ExitPlanMode 共用 `oh_my_moda_config::plans_dir::resolve_plans_dir`（D-059）；
/// HOME 取不到時回 `None`（不清理 plans，不退回 cwd 相對路徑）。
pub fn plans_dir(setting: &str) -> Option<PathBuf> {
    oh_my_moda_config::plans_dir::resolve_plans_dir(setting).ok()
}

/// 背景 sweep 執行緒（[`finish_startup_sweep`] 取出後限時等待）。
static SWEEP_HANDLE: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// 啟動背景 sweep（每進程一次；啟動不等待，FR-176-03）。
pub fn spawn_startup_sweep(sessions_dir: PathBuf, plans_dir: Option<PathBuf>, scratchpads: PathBuf, days: u64, debug: bool) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let handle = std::thread::Builder::new()
        .name("ommd-session-sweep".into())
        .spawn(move || {
            let stats = sweep(&sessions_dir, plans_dir.as_deref(), Some(&scratchpads), days, SystemTime::now());
            if debug {
                eprintln!("{}", stats.debug_line());
            }
        });
    if let (Ok(h), Ok(mut slot)) = (handle, SWEEP_HANDLE.lock()) {
        *slot = Some(h);
    }
}

/// 命令結束前限時等待背景 sweep 完成（短命子命令如 `session list` 不致在 sweep 前退出）。
/// 未啟動 sweep → 立即返回；逾時 → 放棄等待（best-effort，不影響 exit code）。
pub fn finish_startup_sweep(max_wait: Duration) {
    let Some(handle) = SWEEP_HANDLE.lock().ok().and_then(|mut s| s.take()) else { return };
    let deadline = Instant::now() + max_wait;
    while !handle.is_finished() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    if handle.is_finished() {
        let _ = handle.join();
    }
}

/// 啟動接線（`setup::load_settings` 呼叫）：驗證 `cleanupPeriodDays`（`Err`＝fail-closed，
/// 呼叫端印出後以非 0 退出）；可安全判定保留期時啟動背景 sweep。
/// settings fail-closed（有檔案無法解析）時無法確知使用者設定 → 不 sweep。
/// safe mode 不清理（刪除無法復原，REQ-051 FR-051-07），也就不驗證該鍵。
pub fn startup(
    sources: &[oh_my_moda_config::settings::SettingsSource],
    settings_unreliable: bool,
    plans_setting: &str,
    safe_mode: bool,
) -> Result<(), String> {
    use oh_my_moda_config::retention::{resolve, Retention};
    if safe_mode {
        return Ok(());
    }
    let retention = resolve(sources)?;
    // REQ-050：受限模式讀不到使用者的保留天數，清理可能刪掉原本要保留的資料。
    if settings_unreliable || oh_my_moda_config::restricted::active() {
        return Ok(());
    }
    if let Retention::Days(days) = retention {
        let debug = oh_my_moda_config::env::lookup_env("OMMD_DEBUG").is_some_and(|v| !v.is_empty());
        let sessions = crate::session::SessionStore::default_dir();
        spawn_startup_sweep(sessions, plans_dir(plans_setting), oh_my_moda_agent::scratchpad::tree_root(), days, debug);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
