//! 對話壓縮的紀錄（REQ-310 裁決 6～8）。
//!
//! 記憶體保留全部原文（`full_snapshot`），另存「目前有效的壓縮」：摘要文字、有效起點、
//! 各次摘要請求的用量。送給模型的 `snapshot()` 為 `[摘要] + entries[起點..]`。
//! 會話檔只追加 `compact_boundary` 與 `compact_summary` 兩行，原行不刪不改。

use super::repair::fill_missing_results;
use super::request_usage::{self, SessionUsage};
use super::line_changes;
use super::rewind::{self, Mark};
use super::{read_lines_lossy, HistoryEntry, HistoryRecorder};
use crate::request_cost;
use oh_my_moda_model::traits::Usage;
use serde_json::Value;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::Ordering;

/// 以追加方式寫入 `payload`（共用於會話紀錄的所有追加）。
/// 檔案非空且最後一個位元組不是換行時，先補一個換行，讓之前寫到一半的行不會連到新行上（裁決 4）。
/// 寫入失敗時把檔案截回寫入前的長度。
pub(crate) fn append_payload(path: &Path, payload: &str) -> io::Result<()> {
    let mut file = super::private_file_options().read(true).open(path)?;
    let before = file.metadata()?.len();
    let mut text = String::new();
    if before > 0 {
        file.seek(SeekFrom::End(-1))?;
        let mut last = [0u8; 1];
        file.read_exact(&mut last)?;
        if last[0] != b'\n' {
            text.push('\n');
        }
    }
    text.push_str(payload);
    if let Err(e) = file.write_all(text.as_bytes()) {
        let _ = file.set_len(before);
        return Err(e);
    }
    Ok(())
}

/// 目前有效的壓縮狀態；`summary` 為 `None` 表示沒有壓縮。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompactionState {
    /// 有效摘要（對應 `compact_summary` 行的 `text`）。
    pub summary: Option<String>,
    /// 有效的原文起點（`entries` 的索引）。
    pub start: usize,
    /// 各次成功壓縮的摘要請求用量（計入會話成本）。
    pub usages: Vec<Usage>,
}

/// 會話檔的讀取結果（REQ-310 FR-310-28）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActiveHistory {
    /// 全部原文（不含 compact 兩行）。
    pub entries: Vec<HistoryEntry>,
    pub compaction: CompactionState,
    /// 每次請求記下的用量，含子代理等不在 `entries` 的請求（SA-034）。
    pub requests: SessionUsage,
    /// 本會話內 Edit/Write 累計的增刪行數（會話檔 `line_changes` 行）。
    pub lines: (u64, u64),
    /// 還原點與壓縮（SA-199）。
    pub marks: Vec<Mark>,
}

impl HistoryRecorder {
    /// 壓縮成功：先寫入 `boundary` 與摘要兩行（一次 `write_all`），成功後才換掉有效狀態（FR-310-23）。
    /// 寫檔失敗回傳錯誤，記憶體狀態不變。未保存會話時略過寫檔。
    /// `keep`：紀錄末端保留、不進入摘要的筆數；有效起點＝筆數－keep（saturating_sub）。
    pub fn commit_compaction(&self, summary: String, boundary: Value, keep: usize) -> io::Result<()> {
        if self.file_ok {
            if let Some(keeper) = &self.record_keeper {
                keeper.ensure();
            }
            let summary_line = serde_json::json!({"type": "compact_summary", "isCompactSummary": true, "text": summary});
            // boundary 與 summary 兩行各自蓋戳（D-334），boundary 本身不改，下方仍用它取用量。
            let payload = format!(
                "{}\n{}\n",
                super::timestamp::stamp(&boundary.to_string()),
                super::timestamp::stamp(&summary_line.to_string()),
            );
            append_payload(&self.path, &payload)?;
        }
        let usage = boundary.get("usage").and_then(|u| serde_json::from_value::<Usage>(u.clone()).ok());
        let start = self.entries.lock().map(|g| g.len()).unwrap_or(0).saturating_sub(keep);
        let at = self.full_snapshot().len();
        self.push_mark(Mark::Compaction { at, summary: summary.clone(), start });
        if let Ok(mut state) = self.compaction.lock() {
            state.summary = Some(summary);
            state.start = start;
            state.usages.extend(usage);
        }
        self.compacted_at.store(1, Ordering::SeqCst);
        Ok(())
    }

    /// 開啟時帶入會話檔的有效壓縮狀態（恢復）。
    pub fn restore_compaction(&self, state: CompactionState) {
        let compacted = state.summary.is_some();
        if let Ok(mut current) = self.compaction.lock() {
            *current = state;
        }
        if compacted {
            self.compacted_at.store(1, Ordering::SeqCst);
        }
    }

    /// 會話檔的絕對路徑；未保存會話為 `None`（摘要內容會列出此路徑）。
    pub fn transcript_path(&self) -> Option<std::path::PathBuf> {
        self.file_ok.then(|| self.path.clone())
    }

    /// 有效壓縮的摘要與用量（統計用）。
    pub fn compaction_state(&self) -> CompactionState {
        self.compaction.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

impl ActiveHistory {
    /// 送給模型的歷史（與 `HistoryRecorder::snapshot` 相同的規則）。
    pub fn sent(&self) -> Vec<HistoryEntry> {
        match &self.compaction.summary {
            Some(text) => {
                let mut out = vec![HistoryEntry::Injected { text: text.clone() }];
                out.extend(self.entries.iter().skip(self.compaction.start).cloned());
                out
            }
            None => self.entries.clone(),
        }
    }
}

/// 讀會話檔並解析出有效歷史（REQ-310 FR-310-28）。
/// 只採用完整的「`compact_boundary` 行＋緊接的 `compact_summary` 行」；最後一組不完整（寫到一半中斷）
/// 則忽略，改用前一組。沒有任何完整組 → 與 `read_history` 相同。
pub fn read_active_history(path: &Path) -> io::Result<ActiveHistory> {
    let mut out = ActiveHistory::default();
    // 緊接在上一行的 boundary（其用量與保留筆數）；任何其他行都會清掉它。
    let mut pending: Option<(Option<Usage>, usize)> = None;
    for line in read_lines_lossy(path)? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: Option<Value> = serde_json::from_str(trimmed).ok();
        if let Some(v) = &value {
            if v["type"] == "system" && v["subtype"] == "compact_boundary" {
                let usage = v.get("usage").and_then(|u| serde_json::from_value::<Usage>(u.clone()).ok());
                let preserved = v.get("preserved").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                pending = Some((usage, preserved));
                continue;
            }
            if v["type"] == "compact_summary" && v["isCompactSummary"] == true {
                if let (Some((usage, preserved)), Some(text)) = (pending.take(), v["text"].as_str()) {
                    // 補上缺少的工具結果後再記起點（與 HistoryRecorder::open 的補結果順序一致，裁決 2）。
                    out.entries = fill_missing_results(std::mem::take(&mut out.entries));
                    out.compaction.summary = Some(text.to_string());
                    out.compaction.start = out.entries.len().saturating_sub(preserved);
                    out.compaction.usages.extend(usage);
                    let (at, start) = (out.entries.len(), out.compaction.start);
                    out.marks.push(Mark::Compaction { at, summary: text.to_string(), start });
                }
                continue;
            }
        }
        pending = None;
        if value.as_ref().is_some_and(|v| v["type"] == "checkpoint" || v["type"] == "rewind") {
            // 位置以補上缺少的工具結果後為準，與 `HistoryRecorder::open` 一致。
            out.entries = fill_missing_results(std::mem::take(&mut out.entries));
            let v = value.as_ref().unwrap_or(&Value::Null);
            if let Some((keep, id)) = rewind::parse_rewind(v) {
                rewind::cut(&mut out.entries, &mut out.marks, &mut out.compaction, keep, id);
            } else {
                out.marks.extend(rewind::parse_checkpoint(v, out.entries.len()));
            }
            continue;
        }
        if let Some((model, usage)) = value.as_ref().and_then(request_usage::parse) {
            out.requests.entry(model).or_default().add_request(&request_cost::request_usage(&usage));
            continue;
        }
        if let Some(v) = &value {
            if let Some((added, removed)) = line_changes::parse(v) {
                out.lines.0 += added;
                out.lines.1 += removed;
                continue;
            }
        }
        if let Ok(entry) = serde_json::from_str::<HistoryEntry>(trimmed) {
            out.entries.push(entry);
        }
    }
    Ok(out)
}

/// `--fork-session`：只複製能解析成 `HistoryEntry` 的行，以及 `compact_boundary`、`compact_summary`、`request_usage`、`checkpoint`、`rewind` 等行，原文照抄
/// （裁決 3；不帶入 goal 等其他行）。來源不變。
pub fn copy_conversation_lines(src: &Path, dst: &Path) -> io::Result<()> {
    let mut out = String::new();
    for line in super::read_lines_lossy(src)? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let keep = serde_json::from_str::<HistoryEntry>(trimmed).is_ok()
            || serde_json::from_str::<Value>(trimmed)
                .map(|v| {
                    (v["type"] == "system" && v["subtype"] == "compact_boundary")
                        || (v["type"] == "compact_summary" && v["isCompactSummary"] == true)
                        || request_usage::parse(&v).is_some()
                        || line_changes::parse(&v).is_some()
                        || v["type"] == "checkpoint"
                        || v["type"] == "rewind"
                })
                .unwrap_or(false);
        if keep {
            out.push_str(trimmed);
            out.push('\n');
        }
    }
    let mut file = super::private_write_options().open(dst)?;
    file.write_all(out.as_bytes())
}

/// `compact_boundary` 行（FR-310-27）：觸發方式（`manual`／`auto`）、壓縮前後 token、耗時與摘要用量。
/// `keep`：紀錄末端保留、不進入摘要的筆數；大於 0 時寫入 `preserved` 欄位。
pub fn boundary_line(pre_tokens: u64, post_tokens: u64, duration_ms: u64, usage: Option<Usage>, trigger: &str, keep: usize) -> Value {
    let mut v = serde_json::json!({
        "type": "system",
        "subtype": "compact_boundary",
        "trigger": trigger,
        "pre_tokens": pre_tokens,
        "post_tokens": post_tokens,
        "duration_ms": duration_ms,
    });
    if let Some(u) = usage {
        v["usage"] = serde_json::to_value(u).unwrap_or(Value::Null);
    }
    if keep > 0 {
        v["preserved"] = Value::from(keep);
    }
    v
}

impl HistoryRecorder {
    /// 最近一次壓縮時的紀錄筆數（以 `snapshot()` 的索引計）；沒有壓縮過為 0。
    pub fn compacted_at(&self) -> usize {
        self.compacted_at.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests;
