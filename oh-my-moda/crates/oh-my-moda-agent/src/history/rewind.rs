//! 檢查點與會話紀錄的接點（SA-199）。

use super::compaction::{CompactionState, append_payload};
use super::{HistoryEntry, HistoryRecorder, timestamp};
use crate::checkpoint::Checkpoints;
use crate::loop_::MID_TURN_NOTE;
use serde_json::Value;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};
use uuid::Uuid;

/// 還原點與壓縮，依發生順序排列；`at` 是當時的紀錄筆數。
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    Checkpoint { at: usize, id: Uuid, prompt: Option<String> },
    Compaction { at: usize, summary: String, start: usize },
}

/// 清單的一項：一則或連續多則使用者訊息。
#[derive(Debug, Clone, PartialEq)]
pub struct Prompt {
    pub index: usize,
    pub checkpoint: Option<Uuid>,
    pub text: String,
    /// 工作中送來的訊息。
    pub mid_turn: bool,
}

/// 保留前 `keep` 筆；`id` 找得到時以該檢查點的位置為準。壓縮狀態回到該處之前的最後一次，花費不還原。
pub(super) fn cut(entries: &mut Vec<HistoryEntry>, marks: &mut Vec<Mark>, state: &mut CompactionState, keep: usize, id: Option<Uuid>) {
    let target = id.and_then(|id| marks.iter().position(|m| matches!(m, Mark::Checkpoint { id: found, .. } if *found == id)));
    let (keep, end) = match target.map(|at| (at, &marks[at])) {
        Some((end, Mark::Checkpoint { at, .. })) => (*at, end),
        _ => {
            let later = |m: &Mark| matches!(m, Mark::Checkpoint { at, .. } | Mark::Compaction { at, .. } if *at > keep);
            (keep, marks.iter().position(later).unwrap_or(marks.len()))
        }
    };
    entries.truncate(keep);
    marks.truncate(end);
    let compaction = marks.iter().rev().find_map(|m| match m {
        Mark::Compaction { summary, start, .. } => Some((summary.clone(), *start)),
        Mark::Checkpoint { .. } => None,
    });
    state.start = compaction.as_ref().map_or(0, |(_, start)| *start);
    state.summary = compaction.map(|(summary, _)| summary);
}

/// `checkpoint` 行。
pub(super) fn parse_checkpoint(line: &Value, at: usize) -> Option<Mark> {
    let id = Uuid::parse_str(line["id"].as_str()?).ok()?;
    (line["type"] == "checkpoint").then(|| Mark::Checkpoint { at, id, prompt: line["prompt"].as_str().map(String::from) })
}

/// `rewind` 行：(保留筆數、檢查點)。
pub(super) fn parse_rewind(line: &Value) -> Option<(usize, Option<Uuid>)> {
    if line["type"] != "rewind" {
        return None;
    }
    let id = line["checkpoint"].as_str().and_then(|id| Uuid::parse_str(id).ok());
    Some((usize::try_from(line["keep"].as_u64()?).ok()?, id))
}

impl HistoryRecorder {
    /// 開啟時帶入會話檔的還原點（恢復）。沒有呼叫時無法還原到壓縮之前。
    pub fn restore_marks(&self, marks: Vec<Mark>) {
        *self.marks.lock().unwrap_or_else(PoisonError::into_inner) = marks;
    }

    pub(super) fn push_mark(&self, mark: Mark) {
        self.marks.lock().unwrap_or_else(PoisonError::into_inner).push(mark);
    }

    /// 可以還原到的訊息，由舊到新。
    pub fn prompts(&self) -> Vec<Prompt> {
        let entries = self.full_snapshot();
        let marks = self.marks.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let mut out = Vec::new();
        // 上一組訊息之後的位置：檢查點可能與訊息之間隔著代送的內容。
        let (mut index, mut since) = (0, 0);
        while index < entries.len() {
            let texts: Vec<&str> = entries[index..]
                .iter()
                .map_while(|e| match e {
                    HistoryEntry::User { text } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            if texts.is_empty() {
                index += 1;
                continue;
            }
            // 兩個檢查點之間沒有訊息時，以較晚的為準。
            let checkpoint = marks.iter().rev().find_map(|m| match m {
                Mark::Checkpoint { at, id, prompt } if (since..=index).contains(at) => Some((*id, prompt.clone())),
                _ => None,
            });
            let mid_turn = texts[0].starts_with(MID_TURN_NOTE);
            let typed = checkpoint.as_ref().and_then(|(_, prompt)| prompt.clone());
            let text = typed.unwrap_or_else(|| {
                let shown: Vec<&str> = texts.iter().map(|t| t.strip_prefix(MID_TURN_NOTE).map_or(*t, str::trim_start)).collect();
                shown.join("\n")
            });
            out.push(Prompt { index, checkpoint: checkpoint.map(|(id, _)| id), text, mid_turn });
            index += texts.len();
            since = index;
        }
        out
    }

    /// 對話回到送出 `to` 之前。先寫會話檔，成功後才改記憶體；原本的行不刪。
    pub fn rewind(&self, to: &Prompt) -> io::Result<()> {
        let mut marks = self.marks.lock().unwrap_or_else(PoisonError::into_inner);
        let at = to.checkpoint.and_then(|id| {
            marks.iter().find_map(|m| match m {
                Mark::Checkpoint { at, id: found, .. } if *found == id => Some(*at),
                _ => None,
            })
        });
        let keep = at.unwrap_or(to.index);
        if self.file_ok {
            if let Some(keeper) = &self.record_keeper {
                keeper.ensure();
            }
            let line = serde_json::json!({"type": "rewind", "keep": keep, "checkpoint": to.checkpoint});
            append_payload(&self.path, &format!("{}\n", timestamp::stamp(&line.to_string())))?;
        }
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let mut state = self.compaction.lock().unwrap_or_else(PoisonError::into_inner);
        cut(&mut entries, &mut marks, &mut state, keep, to.checkpoint);
        self.compacted_at.store(usize::from(state.summary.is_some()), Ordering::SeqCst);
        Ok(())
    }

    /// 啟用檔案快照；`dir` 是 `<sessions>/<session-id>/checkpoints`。不保存的會話不啟用。
    pub fn with_checkpoints(mut self, dir: PathBuf) -> Self {
        if self.file_ok {
            self.checkpoints = Some(Arc::new(Mutex::new(Checkpoints::open(dir))));
        }
        self
    }

    /// 回合的第一則訊息之前呼叫。`typed` 是輸入列原文，與送出的 `sent` 不同時才寫進紀錄。
    /// 快照失敗只警告，回合照常進行。
    pub fn mark_checkpoint(&self, typed: &str, sent: &str) {
        if self.checkpoints.is_none() {
            return;
        }
        let id = Uuid::new_v4();
        let mut line = serde_json::json!({"type": "checkpoint", "id": id});
        if typed != sent {
            line["prompt"] = typed.into();
        }
        self.append_line(&timestamp::stamp(&line.to_string()));
        let at = self.full_snapshot().len();
        self.push_mark(Mark::Checkpoint { at, id, prompt: (typed != sent).then(|| typed.to_string()) });
        self.checkpointing(|points| points.begin(id));
    }

    /// 編輯 `path` 之前保存目前版本。
    pub(crate) fn checkpoint_before_edit(&self, path: &Path) {
        self.checkpointing(|points| points.before_edit(path));
    }

    fn checkpointing(&self, run: impl FnOnce(&mut Checkpoints) -> io::Result<()>) {
        let Some(shared) = &self.checkpoints else { return };
        let mut points = shared.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(e) = run(&mut points) {
            if points.warn_once() {
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: file checkpoint not saved: {e}"));
            }
        }
    }
}
