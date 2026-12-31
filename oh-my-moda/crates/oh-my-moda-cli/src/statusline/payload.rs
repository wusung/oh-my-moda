//! statusLine stdin JSON（REQ-076 FR-076-02）：欄位名與 Claude Code 相同，
//! 現有使用者腳本可直接沿用。沒有值的欄位省略，不送 `null`（FR-076-09）；`context_window` 的
//! `null` 依 FR-076-08。

use oh_my_moda_config::price_table::{model_cost, ModelUsage};
use oh_my_moda_agent::history::{entry_tokens, HistoryEntry};
use oh_my_moda_agent::request_cost::{history_requests, request_usage};
use oh_my_moda_config::model_pricing::ModelPricing;
use oh_my_moda_model::traits::Usage;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Instant;

use super::git_info::{GitFields, Target};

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
    pub usage: ModelUsage,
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
    /// 本會話內 Edit/Write 工具累計的新增行數（payload cost.total_lines_added）。
    pub total_lines_added: u64,
    /// 本會話內 Edit/Write 工具累計的刪除行數（payload cost.total_lines_removed）。
    pub total_lines_removed: u64,
    /// 附加目錄的實際位置（`--add-dir` 與 `permissions.additionalDirectories`）。
    pub added_dirs: Vec<String>,
    /// 請求是否帶 `thinking`。
    pub thinking: bool,
}

impl Snapshot {
    /// REQ-310：壓縮時摘要請求的用量計入會話累計（花費與 token）。
    pub fn add_compaction_usage(&mut self, usages: &[oh_my_moda_model::traits::Usage]) {
        for u in usages {
            self.usage.add_request(&request_usage(u));
            self.total_api_duration_ms += u.api_duration_ms;
        }
    }

    /// 以對話紀錄統計整個會話的用量與 API 耗時；與 `/usage` 用同一份逐次請求的判斷。
    pub fn count_history(&mut self, entries: &[HistoryEntry]) {
        self.last_reply = last_reply(entries, self.compacted_at);
        for request in history_requests(entries) {
            self.estimated |= request.estimated;
            self.usage.add_request(&request.usage);
        }
        // 追蹤每筆工具呼叫 id 與名稱，讓 ToolResult 能歸屬到 edit/write，
        // 進而累計會話內的增刪行數（REQ-076 cost.total_lines_added/removed）。
        let mut pending_tool: HashMap<String, String> = HashMap::new();
        for entry in entries {
            match entry {
                HistoryEntry::Assistant { tool_calls, .. } => {
                    pending_tool = tool_calls
                        .iter()
                        .map(|tc| (tc.id.clone(), tc.name.clone()))
                        .collect();
                }
                HistoryEntry::ToolResult { tool_call_id, content, is_error } if !*is_error => {
                    if let Some(name) = pending_tool.get(tool_call_id) {
                        let is_edit_write = name == "edit" || name == "write";
                        if is_edit_write {
                            if let Ok(v) = serde_json::from_str::<Value>(content) {
                                self.total_lines_added +=
                                    v.get("lines_added").and_then(Value::as_u64).unwrap_or(0);
                                self.total_lines_removed +=
                                    v.get("lines_removed").and_then(Value::as_u64).unwrap_or(0);
                            }
                        }
                    }
                }
                _ => {}
            }
            if let HistoryEntry::Assistant { usage: Some(usage), .. } = entry {
                self.total_api_duration_ms += usage.api_duration_ms;
            }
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
    let total_cost_usd = model_cost(&snap.model_id, &snap.usage, pricing).map(|(c, _)| c).unwrap_or(0.0);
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
            "total_lines_added": snap.total_lines_added,
            "total_lines_removed": snap.total_lines_removed,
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

/// 寫入 git 欄位；沒有值的鍵移除，不送 `null`（裁決 7）。不執行 git。
/// `worktree` 只在會話進入 worktree 時存在（`target.worktree`）。
pub fn set_git(payload: &mut Value, target: &Target, fields: &GitFields) {
    let repo = fields.repo.as_ref().map(|r| json!({"host": r.host, "owner": r.owner, "name": r.name}));
    let workspace = &mut payload["workspace"];
    put(workspace, "git_worktree", fields.git_worktree.as_ref().map(|name| json!(name)));
    put(workspace, "repo", repo);
    let worktree = target.worktree.as_ref().map(|(path, original)| {
        let mut entry = json!({"path": path.to_string_lossy(), "original_cwd": original.to_string_lossy()});
        put(&mut entry, "name", path.file_name().map(|name| json!(name.to_string_lossy())));
        put(&mut entry, "branch", fields.branch.as_ref().map(|name| json!(name)));
        put(&mut entry, "original_branch", fields.original_branch.as_ref().map(|name| json!(name)));
        entry
    });
    put(payload, "worktree", worktree);
}

fn put(object: &mut Value, key: &str, value: Option<Value>) {
    match value {
        Some(value) => object[key] = value,
        None => {
            object.as_object_mut().and_then(|map| map.remove(key));
        }
    }
}

#[cfg(test)]
mod tests;
