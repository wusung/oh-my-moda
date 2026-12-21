//! statusLine stdin JSON（REQ-076 FR-076-02）：欄位名與 Claude Code 相同，
//! 現有使用者腳本可直接沿用。ommd 沒有資料來源的欄位以 0／`null` 表示。

use crate::pricing::{model_cost, ModelUsage};
use oh_my_moda_agent::history::{entry_tokens, HistoryEntry};
use oh_my_moda_config::model_pricing::ModelPricing;
use serde_json::{json, Value};
use std::time::Instant;

/// 會話層級、啟動後不變的資訊。
#[derive(Debug, Clone)]
pub struct SessionInfo {
    pub session_id: Option<String>,
    pub session_name: Option<String>,
    pub transcript_path: Option<String>,
    pub version: String,
    pub project_dir: String,
    pub started: Instant,
}

impl SessionInfo {
    /// 由會話 id、版本與 `--name` 建立；`project_dir` 取啟動時的工作目錄。
    pub fn new(session: Option<uuid::Uuid>, version: &str, name: Option<String>) -> Self {
        let store = oh_my_moda_agent::cli_session_store::SessionStore::with_default_dir();
        Self {
            session_id: session.map(|id| id.to_string()),
            session_name: name,
            transcript_path: session.map(|id| store.messages_path(&id).to_string_lossy().into_owned()),
            version: version.to_string(),
            project_dir: current_dir(),
            started: Instant::now(),
        }
    }
}

/// 會話中會變動的狀態（每次觸發時取樣）。
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub model_id: String,
    pub output_style: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub context_window_size: u64,
    pub has_messages: bool,
    /// 任何紀錄缺少 API usage 而退回本地估算時為 true。
    pub estimated: bool,
    /// 以 transcript API usage × modelPricing 計算的預估總花費（USD）。
    pub total_cost_usd: f64,
    /// API 耗時（ms）；transcript 不記錄，此處保留 0。
    pub total_api_duration_ms: u64,
}

impl Snapshot {
    /// 以對話紀錄統計 token：助手訊息有 API usage 則以 API 值為準，否則退回本地估算。
    pub fn count_history(&mut self, entries: &[HistoryEntry]) {
        for e in entries {
            match e {
                HistoryEntry::Assistant { usage, .. } => match usage {
                    Some(u) => {
                        self.input_tokens += u.input_tokens;
                        self.output_tokens += u.output_tokens;
                    }
                    None => {
                        self.estimated = true;
                        self.output_tokens += entry_tokens(e);
                    }
                },
                _ => self.input_tokens += entry_tokens(e),
            }
        }
        self.has_messages = !entries.is_empty();
    }
}

/// 目前工作目錄（失敗時為 `.`）。
pub fn current_dir() -> String {
    std::env::current_dir()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".to_string())
}

/// 組出傳給 statusLine 命令的 JSON。
pub fn build_payload(info: &SessionInfo, snap: &Snapshot, pricing: &ModelPricing) -> Value {
    let cwd = current_dir();
    let used = snap.input_tokens + snap.output_tokens;
    let size = snap.context_window_size.max(1);
    let used_pct = ((used as f64 / size as f64) * 100.0).round().min(100.0) as u64;
    let usage = ModelUsage {
        input_tokens: snap.input_tokens,
        output_tokens: snap.output_tokens,
        ..Default::default()
    };
    let total_cost_usd = model_cost(&snap.model_id, &usage, pricing).map(|(c, _)| c).unwrap_or(0.0);
    let current_usage = if snap.has_messages {
        json!({
            "input_tokens": snap.input_tokens,
            "output_tokens": snap.output_tokens,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 0,
        })
    } else {
        Value::Null
    };
    json!({
        "hook_event_name": "Status",
        "session_id": info.session_id,
        "session_name": info.session_name,
        "transcript_path": info.transcript_path,
        "cwd": cwd,
        "model": { "id": snap.model_id, "display_name": snap.model_id },
        "workspace": {
            "current_dir": cwd,
            "project_dir": info.project_dir,
            "added_dirs": [],
        },
        "version": info.version,
        "output_style": { "name": snap.output_style },
        "cost": {
            "total_cost_usd": total_cost_usd,
            "total_duration_ms": info.started.elapsed().as_millis() as u64,
            "total_api_duration_ms": snap.total_api_duration_ms,
            "total_lines_added": 0,
            "total_lines_removed": 0,
        },
        "context_window": {
            "total_input_tokens": snap.input_tokens,
            "total_output_tokens": snap.output_tokens,
            "context_window_size": snap.context_window_size,
            "used_percentage": used_pct,
            "remaining_percentage": 100 - used_pct,
            "current_usage": current_usage,
        },
        "exceeds_200k_tokens": used > 200_000,
    })
}
