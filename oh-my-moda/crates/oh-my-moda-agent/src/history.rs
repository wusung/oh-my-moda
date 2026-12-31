//! Persisted conversation history for session resume (REQ-010 / FR-010-07~14).
//!
//! The history file lives next to the session record:
//! `<session-id>.messages.jsonl` (one JSON object per line).
//!
//! Injection (REQ-010 / FR-010-07):
//! - On resume, the stored entries are rebuilt into `Generation` values and
//!   inserted between the system prompt and the current user input.
//! - The history budget is controlled by `OMMD_HISTORY_BUDGET` (legacy
//!   `OMD_HISTORY_BUDGET` honored with a warning): unset / empty / invalid /
//!   `0` means unlimited (`u64::MAX`); a positive integer is the cap. Invalid
//!   values still print a stderr warning saying history is unlimited
//!   ("不限制歷史"). (REQ-310 批次 2b：取消 32,000 token 歷史預算。)
//! - When the budget is exceeded, the *oldest* whole message groups (turns) are
//!   dropped first, keeping tool_use/tool_result pairs intact (FR-010-09). A
//!   truncation marker is inserted (as a system-role generation) afterwards.
//! - History is never pinned to the first user message.
//!
//! OMMD_DEBUG=1 prints the injection summary (injected count/tokens, truncation)
//! to stderr.

use oh_my_moda_model::thinking::ThinkingBlock;
use oh_my_moda_model::traits::{Generation, Usage};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

pub mod assistant_text;
pub mod live_turn;
mod compaction;
mod line_changes;
mod repair;
mod rewind;
pub use rewind::{Mark, Prompt};
pub mod request_usage;
mod timestamp;

pub use compaction::{ActiveHistory, CompactionState, boundary_line, copy_conversation_lines, read_active_history};
pub mod replay;
pub mod session_record;

/// Prefix used to tag the truncation marker message so
/// `format_messages_for_openai` can route it to the system channel
/// (NFR-010-06: the marker is not disguised as a user/assistant message).
pub const TRUNCATION_MARKER_PREFIX: &str = "\u{0}ommd:history-truncated\u{0} ";

/// A single recorded conversation entry, in transcript order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HistoryEntry {
    User { text: String },
    Assistant {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        usage: Option<Usage>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tool_calls: Vec<HistoryToolCall>,
        /// D-089：thinking block（含 signature）；舊 transcript 沒有此欄位。
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        thinking: Vec<ThinkingBlock>,
    },
    ToolResult {
        tool_call_id: String,
        content: String,
        /// FR-172-23：錯誤標記；舊 transcript 沒有此欄位，視為未標記。
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_error: bool,
    },
    /// 系統代為送出的 user 文字（例：`Skill` 工具載入的內文），不算使用者輸入，也不開新回合。
    Injected { text: String },
}

/// Serializable mirror of `oh_my_moda_model::traits::ToolCall`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

impl HistoryEntry {
    /// Rebuild this entry as a `Generation` for injection into the prompt.
    pub fn to_generation(&self) -> Generation {
        match self {
            HistoryEntry::User { text } | HistoryEntry::Injected { text } => Generation {
                thinking: Vec::new(), usage: None,
                text: text.clone(),
                tool_calls: Vec::new(),
            },
            HistoryEntry::Assistant { text, tool_calls, thinking, .. } => Generation {
                thinking: thinking.clone(),
                usage: None,
                text: if tool_calls.is_empty() {
                    assistant_text::mark(text)
                } else {
                    text.clone()
                },
                tool_calls: tool_calls
                    .iter()
                    .map(|tc| oh_my_moda_model::traits::ToolCall {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        args: tc.arguments.clone(),
                    })
                    .collect(),
            },
            HistoryEntry::ToolResult { tool_call_id, content, is_error } => Generation {
                thinking: Vec::new(), usage: None,
                text: format!("\u{0}{}:{}\n{}", if *is_error { "TOOL_CALL_ERROR" } else { "TOOL_CALL_ID" }, tool_call_id, content),
                tool_calls: Vec::new(),
            },
        }
    }
}

/// Rough token estimate: ~4 chars per token (same order of magnitude as the
/// rest of the codebase's heuristics). Always at least 1 for non-empty input.
pub fn estimate_tokens(s: &str) -> u64 {
    tokens_for_chars(s.chars().count() as u64)
}

/// `estimate_tokens` 的換算式，供逐行累計字元數的呼叫端使用（SA-313）。
pub fn tokens_for_chars(chars: u64) -> u64 {
    chars.div_ceil(4)
}

/// D-089：thinking 本體的 token 估算（簽章不計）。
pub fn thinking_tokens(blocks: &[ThinkingBlock]) -> u64 {
    blocks.iter().map(|b| estimate_tokens(b.body())).sum()
}

/// Approximate token footprint of one history entry (content + overhead).
pub fn entry_tokens(e: &HistoryEntry) -> u64 {
    match e {
        HistoryEntry::User { text } | HistoryEntry::Injected { text } => estimate_tokens(text) + 4,
        HistoryEntry::Assistant { text, tool_calls, thinking, .. } => {
            let mut t = estimate_tokens(text) + 4 + thinking_tokens(thinking);
            for tc in tool_calls {
                t += estimate_tokens(&tc.id)
                    + estimate_tokens(&tc.name)
                    + estimate_tokens(&tc.arguments.to_string())
                    + 8;
            }
            t
        }
        HistoryEntry::ToolResult {
            tool_call_id,
            content,
            ..
        } => estimate_tokens(tool_call_id) + estimate_tokens(content) + 6,
    }
}

/// Split entries into turns: a new turn starts at each `User` entry that does
/// not directly follow another one (D-198: one turn may hold several messages).
/// Returns (start, end) index pairs covering the whole slice.
fn turn_boundaries(entries: &[HistoryEntry]) -> Vec<(usize, usize)> {
    let mut turns = Vec::new();
    if entries.is_empty() {
        return turns;
    }
    let mut start = 0;
    for (i, e) in entries.iter().enumerate().skip(1) {
        if matches!(e, HistoryEntry::User { .. }) && !matches!(entries[i - 1], HistoryEntry::User { .. }) {
            turns.push((start, i));
            start = i;
        }
    }
    turns.push((start, entries.len()));
    turns
}

/// Result of truncating a history to fit the token budget.
#[derive(Debug, Clone, PartialEq)]
pub struct TruncationOutcome {
    /// The entries to inject (oldest dropped first, whole turns).
    pub kept: Vec<HistoryEntry>,
    /// Number of entries dropped from the front.
    pub dropped_messages: usize,
    /// Estimated tokens dropped from the front.
    pub dropped_tokens: u64,
    /// Whether any truncation happened.
    pub truncated: bool,
}

/// Drop the oldest whole turns until the total fits `budget`.
///
/// Guarantees:
/// - tool_use/tool_result pairs are never split (turns are atomic);
/// - the kept prefix always starts at a `User` entry when any User entry is
///   kept (an orphaned leading ToolResult is also dropped);
/// - at least the newest turn is kept even if it exceeds the budget.
pub fn truncate_to_budget(entries: &[HistoryEntry], budget: u64) -> TruncationOutcome {
    let total: u64 = entries.iter().map(entry_tokens).sum();
    if total <= budget {
        return TruncationOutcome {
            kept: entries.to_vec(),
            dropped_messages: 0,
            dropped_tokens: 0,
            truncated: false,
        };
    }

    let turns = turn_boundaries(entries);
    let mut kept_from = entries.len();
    let mut acc: u64 = 0;
    for &(start, end) in turns.iter().rev() {
        let turn_tokens: u64 = entries[start..end].iter().map(entry_tokens).sum();
        if acc > 0 && acc.saturating_add(turn_tokens) > budget {
            break;
        }
        acc = acc.saturating_add(turn_tokens);
        kept_from = start;
    }

    // Never start mid-tool-group: advance to the next User boundary.
    let mut start = kept_from;
    while start < entries.len() && !matches!(entries[start], HistoryEntry::User { .. }) {
        start += 1;
    }

    let kept = entries[start..].to_vec();
    let kept_tokens: u64 = kept.iter().map(entry_tokens).sum();
    TruncationOutcome {
        kept,
        dropped_messages: start,
        dropped_tokens: total.saturating_sub(kept_tokens),
        truncated: start > 0,
    }
}

/// 同 [`truncate_to_budget`]，但開頭 `pinned` 筆（先前壓縮的摘要）一律保留，其大小計入預算（REQ-310 裁決 6）。
pub fn truncate_to_budget_pinned(entries: &[HistoryEntry], pinned: usize, budget: u64) -> TruncationOutcome {
    let pinned = pinned.min(entries.len());
    let pinned_tokens: u64 = entries[..pinned].iter().map(entry_tokens).sum();
    let rest = truncate_to_budget(&entries[pinned..], budget.saturating_sub(pinned_tokens));
    let mut kept = entries[..pinned].to_vec();
    kept.extend(rest.kept);
    TruncationOutcome {
        kept,
        dropped_messages: rest.dropped_messages,
        dropped_tokens: rest.dropped_tokens,
        truncated: rest.truncated,
    }
}

/// Resolve the injection budget from the environment.
///
/// `OMMD_HISTORY_BUDGET` (legacy `OMD_HISTORY_BUDGET` honored with a warning):
/// - unset / empty / `0` → unlimited (u64::MAX)
/// - integer → that value
/// - anything else → unlimited + stderr warning ("不限制歷史")
pub fn resolve_history_budget() -> u64 {
    match oh_my_moda_config::env::lookup_env("OMMD_HISTORY_BUDGET") {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return u64::MAX;
            }
            match trimmed.parse::<u64>() {
                Ok(0) => u64::MAX,
                Ok(n) => n,
                Err(_) => {
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "ommd: OMMD_HISTORY_BUDGET='{}' 不是有效的整數；不限制歷史",
                        raw
                    ));
                    u64::MAX
                }
            }
        }
        None => u64::MAX,
    }
}

/// Build the truncation marker generation (system role after translation).
pub fn truncation_marker(dropped_messages: usize, dropped_tokens: u64) -> Generation {
    Generation {
        thinking: Vec::new(), usage: None,
        text: format!(
            "{}[ommd] Earlier conversation truncated: {} earlier message(s) (~{} tokens) omitted to fit the history budget.",
            TRUNCATION_MARKER_PREFIX, dropped_messages, dropped_tokens
        ),
        tool_calls: Vec::new(),
    }
}

/// Appends entries to `<session-id>.messages.jsonl` and keeps an in-memory
/// snapshot for injection. Cheap to clone (shares the buffer).
#[derive(Clone)]
pub struct HistoryRecorder {
    path: PathBuf,
    entries: Arc<Mutex<Vec<HistoryEntry>>>,
    /// 進行中回合尚未寫入的內容（D-217）。
    live: Arc<Mutex<live_turn::LiveTurn>>,
    /// 最近一次壓縮時的紀錄筆數（D-243）。
    compacted_at: Arc<AtomicUsize>,
    /// 目前有效的壓縮（摘要、起點、用量）；沒有壓縮時為預設值（REQ-310 裁決 6）。
    compaction: Arc<Mutex<CompactionState>>,
    /// 本會話內 Edit/Write 累計的增刪行數（接回會話時設回先前的累計）。
    lines: Arc<Mutex<(u64, u64)>>,
    file_ok: bool,
    record_keeper: Option<session_record::RecordKeeper>,
    /// 檔案快照（SA-199）；沒有啟用時為 `None`。
    checkpoints: Option<Arc<Mutex<crate::checkpoint::Checkpoints>>>,
    /// 還原點與壓縮（SA-199）。
    marks: Arc<Mutex<Vec<Mark>>>,
}

/// 建立 sessions 目錄並設為 0700（REQ-201 NFR-201-01：transcript 含貼上全文，不得給其他使用者讀取）。
/// 目錄已存在時也收緊權限；Windows 無 POSIX 權限位元，略過。
fn create_private_dir(dir: &std::path::Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// transcript 檔的開啟選項：新建時 0600（append）。所有會話檔寫入都經此或 [`private_write_options`]。
pub(crate) fn private_file_options() -> OpenOptions {
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    set_private_mode(&mut opts);
    opts
}

/// 覆寫整個會話檔的開啟選項（`copy_conversation_lines`）：新建時 0600。
pub(crate) fn private_write_options() -> OpenOptions {
    let mut opts = OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    set_private_mode(&mut opts);
    opts
}

fn set_private_mode(opts: &mut OpenOptions) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = opts;
}

impl HistoryRecorder {
    /// Open (or create) the history file at `path`, seeding the in-memory
    /// buffer with `initial` (the entries read at resume time). Tool calls
    /// without a result get one in memory only; the file is not rewritten (D-217).
    pub fn open(path: PathBuf, initial: Vec<HistoryEntry>) -> Self {
        let file_ok = path
            .parent()
            .map(|p| create_private_dir(p).is_ok())
            .unwrap_or(false);
        Self {
            path,
            entries: Arc::new(Mutex::new(repair::fill_missing_results(initial))),
            live: Arc::default(),
            compacted_at: Arc::default(),
            compaction: Arc::default(),
            lines: Arc::default(),
            file_ok,
            record_keeper: None,
            checkpoints: None,
            marks: Arc::default(),
        }
    }

    /// 只存在記憶體的紀錄器（D-316）：`--no-session-persistence` 的會話用，對話保留在記憶體、結束即丟棄。
    /// `file_ok` 為 false，所以不建立任何目錄、不寫任何檔案（寫檔函式與 `transcript_path` 皆依它判斷）。
    pub fn in_memory() -> Self {
        Self {
            path: PathBuf::new(),
            entries: Arc::default(),
            live: Arc::default(),
            compacted_at: Arc::default(),
            compaction: Arc::default(),
            lines: Arc::default(),
            file_ok: false,
            record_keeper: None,
            checkpoints: None,
            marks: Arc::default(),
        }
    }

    /// Recreate the session record if it is gone when a line is appended (FR-069-12 (e)).
    pub fn with_record_keeper(mut self, keeper: session_record::RecordKeeper) -> Self {
        self.record_keeper = Some(keeper);
        self
    }

    /// Append one line to the file (best effort).
    fn append_line(&self, line: &str) {
        if !self.file_ok {
            return;
        }
        if let Some(keeper) = &self.record_keeper {
            keeper.ensure();
        }
        // 0600：`append_payload` 新建檔案時套用 `private_file_options`（SA-303 續做，AC-201-08）。
        let _ = compaction::append_payload(&self.path, &format!("{line}\n"));
    }

    /// 送給模型的歷史：有壓縮時為 `[摘要] + 有效起點之後的原文`，否則與 `full_snapshot` 相同。
    pub fn snapshot(&self) -> Vec<HistoryEntry> {
        let entries = self.full_snapshot();
        let state = self.compaction.lock().map(|g| g.clone()).unwrap_or_default();
        match state.summary {
            Some(text) => {
                let mut out = Vec::with_capacity(entries.len().saturating_sub(state.start) + 1);
                out.push(HistoryEntry::Injected { text });
                out.extend(entries.into_iter().skip(state.start));
                out
            }
            None => entries,
        }
    }

    /// 全部原文（壓縮後仍保留；統計、累計花費、`/copy` 使用）。
    pub fn full_snapshot(&self) -> Vec<HistoryEntry> {
        self.entries.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// Append one entry to the file and the in-memory buffer.
    pub fn record(&self, entry: HistoryEntry) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.push(entry.clone());
        }
        if let Ok(line) = serde_json::to_string(&entry) {
            self.append_line(&timestamp::stamp(&line));
        }
        self.live().recorded(&entry);
    }

    /// 只寫入檔案、不進對話緩衝的附加行（例：REQ-091 goal 事件）。
    /// `read_history` 會略過非 `HistoryEntry` 的行，所以不影響對話注入。
    pub fn record_raw(&self, value: &serde_json::Value) {
        self.append_line(&value.to_string());
    }

    /// 記錄一筆助手回應（D-048）：檔案中的 assistant 行另附 `stop_reason` 與
    /// `usage`（輸入、快取與輸出 token），對齊 Claude Code transcript 的
    /// `message.stop_reason`／`message.usage`；讀回時 serde 忽略這些欄位。
    pub fn record_assistant(&self, generation: &Generation) {
        let entry = HistoryEntry::Assistant {
            thinking: generation.thinking.clone(),
            text: generation.text.clone(),
            usage: generation.usage,
            tool_calls: generation
                .tool_calls
                .iter()
                .map(|tc| HistoryToolCall {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    arguments: tc.args.clone(),
                })
                .collect(),
        };
        if let Ok(mut guard) = self.entries.lock() {
            guard.push(entry.clone());
        }
        self.live().recorded(&entry);
        let Ok(mut value) = serde_json::to_value(&entry) else {
            return;
        };
        if let Some(u) = generation.usage {
            value["stop_reason"] = u.stop_reason.map(|r| r.as_str()).into();
            value["usage"] = u.to_api_json();
        }
        self.append_line(&timestamp::stamp(&value.to_string()));
    }
}

/// 會話檔逐行（位元組切分，不合法的 UTF-8 轉成替代字元，不讓半個中文字害整份紀錄讀不到）。
/// 檔案不存在 → 空。
pub(crate) fn read_lines_lossy(path: &Path) -> io::Result<Vec<String>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(path)?;
    Ok(bytes.split(|b| *b == b'\n').map(|l| String::from_utf8_lossy(l).into_owned()).collect())
}

/// Read a history JSONL file. Missing file → empty history. Corrupt lines
/// are skipped (best effort).
pub fn read_history(path: &Path) -> io::Result<Vec<HistoryEntry>> {
    let mut out = Vec::new();
    for line in read_lines_lossy(path)? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match serde_json::from_str::<HistoryEntry>(trimmed) {
            Ok(e) => out.push(e),
            Err(_) => continue,
        }
    }
    Ok(out)
}

/// Format a unix timestamp as `YYYY-MM-DD HH:MM:SS UTC` (for the picker).
pub fn format_unix_utc(secs: u64) -> String {
    const SECS_PER_DAY: u64 = 86_400;
    let days = (secs / SECS_PER_DAY) as i64;
    let sod = secs % SECS_PER_DAY;
    let (h, mi, s) = (sod / 3600, (sod % 3600) / 60, sod % 60);
    // Howard Hinnant's civil_from_days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 {
        z.div_euclid(146_097)
    } else {
        (z - 146_096).div_euclid(146_097)
    };
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", y, m, d, h, mi, s)
}

#[cfg(test)]
mod tests;
