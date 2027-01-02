//! D-217：進行中回合的狀態，以及回合被使用者中斷後的收尾。
//!
//! 中斷時回合的 future 直接被丟棄，因此還沒寫入歷史的內容放在 [`HistoryRecorder`]（各複本共用），
//! 丟棄之後由 [`HistoryRecorder::finish_interrupted`] 一次補齊：缺少的工具結果、已收到的回覆文字、
//! 已載入但還沒送出的技能內容，最後是一則中斷說明。
//!
//! 只有使用者中斷會保留收到一半的文字；連線中斷而放棄的文字不進歷史（D-109），
//! 模型呼叫失敗時立即由 [`HistoryRecorder::reply_finished`] 清掉。

use super::{HistoryEntry, HistoryRecorder};
use crate::tool::skill::{self, SkillLaunch};
use oh_my_moda_model::thinking::ThinkingBlock;
use oh_my_moda_model::traits::Generation;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{MutexGuard, PoisonError};

/// 中斷說明，文字與 Claude Code 相同。
pub const INTERRUPTED: &str = "[Request interrupted by user]";
pub const INTERRUPTED_TOOL_USE: &str = "[Request interrupted by user for tool use]";
const RUNNING: &str = "Interrupted: the turn was stopped while this tool was running. Its output was lost and it may have taken partial or full effect; check the current state before retrying.";
const SKIPPED: &str = "This tool call was not executed: the turn was interrupted before it started.";

#[derive(Debug, Default)]
pub(super) struct LiveTurn {
    /// 回合開始時的歷史筆數與使用者訊息；沒有進行中的回合時為 `None`。
    turn: Option<(usize, Vec<String>)>,
    /// 目前這次模型回覆已收到、尚未寫入歷史的內容。
    text: String,
    /// 依 content block 編號；`true` 為已收完。
    thinking: BTreeMap<u64, (ThinkingBlock, bool)>,
    /// 已開始但尚未產出結果的工具呼叫 id（並行時可能多個；依序執行時至多一個）。
    running: HashSet<String>,
    /// 已完成但尚未寫入歷史的工具結果：id → (內容, 是否錯誤)。
    finished: HashMap<String, (String, bool)>,
    skills: Vec<SkillLaunch>,
    /// 正在回合開始的自動壓縮：這個回合的訊息還沒寫入歷史，也沒有送給模型。
    compacting_at_start: bool,
}

impl LiveTurn {
    fn clear_reply(&mut self) {
        self.text.clear();
        self.thinking.clear();
    }

    /// 歷史寫入一筆之後，對應的進行中狀態已不需要。
    pub(super) fn recorded(&mut self, entry: &HistoryEntry) {
        match entry {
            HistoryEntry::Assistant { .. } => self.clear_reply(),
            HistoryEntry::ToolResult { tool_call_id, .. } => {
                self.running.remove(tool_call_id);
                self.finished.remove(tool_call_id);
            }
            HistoryEntry::User { .. } | HistoryEntry::Injected { .. } => {}
        }
    }

    /// 累積一個 Anthropic SSE 事件。工具呼叫不累積：回覆收完之前都不會執行。
    fn observe(&mut self, event: &Value) {
        let index = event["index"].as_u64().unwrap_or(0);
        match event["type"].as_str() {
            Some("message_start") => self.clear_reply(), // 重試會重新開始一則訊息
            // 連線中斷即將重送：放棄已收到的部分文字，不得進入歷史（D-109）。
            Some("_internal_retrying") => self.clear_reply(),
            Some("content_block_start") => {
                if let Some(block) = ThinkingBlock::from_content_block(&event["content_block"]) {
                    self.thinking.insert(index, (block, false));
                }
            }
            Some("content_block_delta") => {
                let delta = &event["delta"];
                if delta["type"] == "text_delta" {
                    self.text.push_str(delta["text"].as_str().unwrap_or(""));
                } else if let Some((block, _)) = self.thinking.get_mut(&index) {
                    block.push_delta(delta);
                }
            }
            Some("content_block_stop") => {
                if let Some((_, done)) = self.thinking.get_mut(&index) {
                    *done = true;
                }
            }
            _ => {}
        }
    }

    /// 取出已收到的回覆；沒有文字時為 `None`。thinking 只留收完且可回送的（D-089）。
    fn take_reply(&mut self) -> Option<Generation> {
        let text = std::mem::take(&mut self.text);
        let thinking = std::mem::take(&mut self.thinking);
        if text.trim().is_empty() {
            return None;
        }
        let thinking = thinking.into_values().filter(|(b, done)| *done && b.is_replayable()).map(|(b, _)| b).collect();
        Some(Generation { thinking, text, ..Default::default() })
    }
}

impl HistoryRecorder {
    pub(super) fn live(&self) -> MutexGuard<'_, LiveTurn> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 可中斷的回合開始之前呼叫；`prompts` 為這個回合的全部使用者訊息（D-198 可有多則）。
    pub fn begin_turn(&self, prompts: &[String]) {
        let start = self.snapshot().len();
        *self.live() = LiveTurn { turn: Some((start, prompts.to_vec())), ..Default::default() };
    }

    pub(crate) fn set_compacting_at_start(&self, on: bool) {
        self.live().compacting_at_start = on;
    }

    /// 進行中（或剛被中斷）的回合停在開始時的自動壓縮。
    pub fn compacting_at_start(&self) -> bool {
        let live = self.live();
        live.turn.is_some() && live.compacting_at_start
    }

    /// 放棄還沒寫入任何內容的回合，歷史不變；訊息由呼叫端放回輸入列（FR-310-25）。
    pub fn discard_turn(&self) {
        *self.live() = LiveTurn::default();
    }

    /// 模型呼叫期間的一個串流事件。
    pub(crate) fn observe_reply(&self, event: &Value) {
        self.live().observe(event);
    }

    /// 模型呼叫結束。成功時保留到寫入歷史為止（之後還有 Stop hook 等步驟可能被中斷）；失敗時丟棄。
    pub(crate) fn reply_finished(&self, reply: Option<&Generation>) {
        let mut live = self.live();
        live.clear_reply();
        if let Some(reply) = reply {
            live.text = reply.text.clone();
            live.thinking = (0..).zip(reply.thinking.iter().map(|b| (b.clone(), true))).collect();
        }
    }

    pub(crate) fn tool_started(&self, id: &str) {
        self.live().running.insert(id.to_string());
    }

    /// 工具呼叫產出結果（`run_group` 收到每個結果時呼叫；依序執行時由 `recorded` 移除）。
    pub(crate) fn tool_finished(&self, id: &str, text: &str, is_error: bool) {
        self.live().finished.insert(id.to_string(), (text.to_string(), is_error));
    }

    /// 技能已載入，內容等下一個請求才送出。
    pub(crate) fn skill_loaded(&self, launch: SkillLaunch) {
        self.live().skills.push(launch);
    }

    /// 暫存的技能內容已寫入歷史。
    pub(crate) fn skills_sent(&self) {
        self.live().skills.clear();
    }

    /// 回合被中斷、future 已丟棄之後呼叫：把歷史補到可以直接接下一個請求。返回時會話檔已寫完。
    /// 沒有進行中的回合時不做任何事，因此重複呼叫只有一則說明。
    pub fn finish_interrupted(&self) {
        let mut live = std::mem::take(&mut *self.live());
        let Some((start, prompts)) = live.turn.take() else { return };
        let entries = self.snapshot();
        let turn = entries.get(start..).unwrap_or_default();
        // 使用者訊息依序寫入，已寫入的必為前幾則。
        let recorded = turn.iter().filter(|e| matches!(e, HistoryEntry::User { .. })).count();
        for text in prompts.into_iter().skip(recorded) {
            self.record(HistoryEntry::User { text });
        }
        let missing = super::repair::missing_in_last_group(turn);
        let note = if missing.is_empty() { INTERRUPTED } else { INTERRUPTED_TOOL_USE };
        let mut first_running = true;
        for tool_call_id in missing {
            let entry = if let Some((text, is_error)) = live.finished.get(&tool_call_id) {
                // 已完成但尚未寫入歷史：保留真正的結果。
                HistoryEntry::ToolResult { tool_call_id: tool_call_id.clone(), content: text.clone(), is_error: *is_error }
            } else if live.running.contains(&tool_call_id) && first_running {
                // 第一個尚未完成的呼叫：執行到一半，輸出遺失。
                first_running = false;
                HistoryEntry::ToolResult { tool_call_id: tool_call_id.clone(), content: RUNNING.to_string(), is_error: true }
            } else {
                HistoryEntry::ToolResult { tool_call_id: tool_call_id.clone(), content: SKIPPED.to_string(), is_error: true }
            };
            self.record(entry);
        }
        if let Some(reply) = live.take_reply() {
            self.record_assistant(&reply);
        }
        for launch in live.skills {
            let loaded = |e: &HistoryEntry| matches!(e, HistoryEntry::Injected { text } if *text == launch.content);
            let text = if entries.iter().any(loaded) {
                skill::already_loaded(&launch.name, &launch.args)
            } else {
                launch.content
            };
            self.record(HistoryEntry::Injected { text });
        }
        self.record(HistoryEntry::Injected { text: note.to_string() });
    }
}

#[cfg(test)]
mod tests;
