//! statusLine stdin JSON（REQ-076 FR-076-02）：欄位名與 Claude Code 相同，
//! 現有使用者腳本可直接沿用。沒有值的欄位省略，不送 `null`（FR-076-09）；`context_window` 的
//! `null` 依 FR-076-08。

use oh_my_moda_config::price_table::{model_cost, ModelUsage};
use oh_my_moda_agent::history::{estimate_tokens, entry_tokens, HistoryEntry};
use oh_my_moda_config::model_pricing::ModelPricing;
use oh_my_moda_model::traits::Usage;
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
    /// 主對話使用的代理（`--agent` 或設定檔的 `agent`）。
    pub agent: Option<String>,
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
            agent: None,
            started: Instant::now(),
        }
    }

    pub fn with_agent(mut self, agent: Option<String>) -> Self {
        self.agent = agent;
        self
    }
}

/// 會話中會變動的狀態（每次觸發時取樣）。
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub model_id: String,
    pub output_style: String,
    /// 整個會話的累計，只用來計算 `cost`。
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub context_window_size: u64,
    /// 自動壓縮視窗（token）；關閉時為 `None`。
    pub compact_window: Option<u64>,
    /// 最近一次壓縮時的紀錄筆數；在 [`Self::count_history`] 之前設定。
    pub compacted_at: usize,
    /// 最近一次回應的用量；第一次回應前、壓縮後到下一次回應前為 `None`（D-243）。
    pub last_reply: Option<Usage>,
    /// 任何紀錄缺少 API usage 而退回本地估算時為 true。
    pub estimated: bool,
    /// 以 transcript API usage × modelPricing 計算的預估總花費（USD）。
    pub total_cost_usd: f64,
    /// API 耗時（ms）；transcript 不記錄，此處保留 0。
    pub total_api_duration_ms: u64,
    /// 附加目錄的實際位置（`--add-dir` 與 `permissions.additionalDirectories`）。
    pub added_dirs: Vec<String>,
    /// 請求是否帶 `thinking`。
    pub thinking: bool,
}

impl Snapshot {
    /// 以對話紀錄統計 token：助手訊息有 API usage 則以 API 值為準，否則退回本地估算。
    ///
    /// FR-081-11：有 API usage 時輸入只採端點數字，不重疊使用者／工具結果估算；僅
    /// 會話結尾未被吸收的輸入退估算並標示 `estimated`。累加 `api_duration_ms` 供
    /// `total_api_duration_ms` 使用。
    /// REQ-310：壓縮時摘要請求的用量計入會話累計（花費與 token）。
    pub fn add_compaction_usage(&mut self, usages: &[oh_my_moda_model::traits::Usage]) {
        for u in usages {
            self.input_tokens += u.input_tokens;
            self.output_tokens += u.output_tokens;
            self.total_api_duration_ms += u.api_duration_ms;
        }
    }

    pub fn count_history(&mut self, entries: &[HistoryEntry]) {
        self.last_reply = last_reply(entries, self.compacted_at);
        /// 尚未被助手端點 usage 吸收的輸入估算（使用者／注入／工具結果）。
        let mut pending_input_estimate: u64 = 0;
        for e in entries {
            match e {
                HistoryEntry::User { text } | HistoryEntry::Injected { text } => {
                    pending_input_estimate += estimate_tokens(text);
                }
                HistoryEntry::ToolResult { content, .. } => {
                    pending_input_estimate += estimate_tokens(content);
                }
                HistoryEntry::Assistant { usage, .. } => match usage {
                    Some(u) => {
                        self.input_tokens += u.input_tokens;
                        self.output_tokens += u.output_tokens;
                        self.total_api_duration_ms += u.api_duration_ms;
                        pending_input_estimate = 0;
                    }
                    None => {
                        self.estimated = true;
                        self.input_tokens += pending_input_estimate;
                        self.output_tokens += entry_tokens(e);
                        pending_input_estimate = 0;
                    }
                },
            }
        }
        // 會話結尾沒有後續助手回覆的內容（請求中斷）：用估算並標示。
        if pending_input_estimate > 0 {
            self.estimated = true;
            self.input_tokens += pending_input_estimate;
        }
    }
}

/// `compacted_at` 之後最近一次回應的用量。端點沒有回報時（含被中斷的回覆）以估算代替：
/// 前一次回報的用量，加上之後的內容；沒有前一次時為整段對話。
pub(crate) fn last_reply(entries: &[HistoryEntry], compacted_at: usize) -> Option<Usage> {
    let mut last = None;
    let mut context = 0; // 到目前為止的上下文大小
    for e in entries.get(compacted_at..).unwrap_or_default() {
        let tokens = entry_tokens(e);
        if let HistoryEntry::Assistant { usage, .. } = e {
            let reported = usage.filter(Usage::has_tokens);
            let usage = reported.unwrap_or(Usage { input_tokens: context, output_tokens: tokens, ..Usage::default() });
            context = usage.total_input_tokens() + usage.output_tokens;
            last = Some(usage);
        } else {
            context += tokens;
        }
    }
    last
}

/// 目前工作目錄（失敗時為 `.`）。
pub fn current_dir() -> String {
    oh_my_moda_agent::exec_cwd::current()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".to_string())
}

/// 組出傳給 statusLine 命令的 JSON。
pub fn build_payload(info: &SessionInfo, snap: &Snapshot, pricing: &ModelPricing) -> Value {
    let cwd = current_dir();
    let reply = snap.last_reply.unwrap_or_default();
    let total_input = reply.total_input_tokens();
    let window = snap.compact_window.unwrap_or(snap.context_window_size).max(1);
    let used_pct = snap.last_reply.map(|_| ((total_input as f64 / window as f64) * 100.0).round().min(100.0) as u64);
    let usage = ModelUsage {
        input_tokens: snap.input_tokens,
        output_tokens: snap.output_tokens,
        ..Default::default()
    };
    let total_cost_usd = model_cost(&snap.model_id, &usage, pricing).map(|(c, _)| c).unwrap_or(0.0);
    let mut payload = json!({
        "cwd": cwd,
        "model": { "id": snap.model_id, "display_name": snap.model_id },
        "workspace": {
            "current_dir": cwd,
            "project_dir": info.project_dir,
            "added_dirs": snap.added_dirs,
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
            "total_input_tokens": total_input,
            "total_output_tokens": reply.output_tokens,
            "context_window_size": snap.context_window_size,
            "used_percentage": used_pct,
            "remaining_percentage": used_pct.map(|used| 100 - used),
            "current_usage": snap.last_reply.map(|usage| json!({
                "input_tokens": usage.input_tokens,
                "cache_creation_input_tokens": usage.cache_creation_input_tokens,
                "cache_read_input_tokens": usage.cache_read_input_tokens,
                "output_tokens": usage.output_tokens,
            })),
        },
        "exceeds_200k_tokens": total_input + reply.output_tokens > 200_000,
        "thinking": { "enabled": snap.thinking },
        "fast_mode": false,
    });
    let optional = [
        ("session_id", info.session_id.as_ref().map(|id| json!(id))),
        ("session_name", info.session_name.as_ref().map(|name| json!(name))),
        ("transcript_path", info.transcript_path.as_ref().map(|path| json!(path))),
        ("agent", info.agent.as_ref().map(|name| json!({ "name": name }))),
    ];
    for (key, value) in optional {
        if let Some(value) = value {
            payload[key] = value;
        }
    }
    payload
}

#[cfg(test)]
mod tests;
