//! 按鍵路徑解析器 (REQ-078 FR-078-05／07／08、NFR-078-01／03)。
//!
//! UI 每收到一個擊鍵就呼叫 [`KeyResolver::feed`]，傳入目前作用中的 context（最具體者在前）。
//! - 保留鍵一律回 [`Resolution::Reserved`]，使用者檔案無法覆寫（Ctrl+C 仍為中斷）。
//! - 文字欄位聚焦時，無 Ctrl/Alt/Cmd 的可列印字元回 [`Resolution::TextInput`]；chord 第二擊例外。
//! - chord：第一擊為任一作用中 context 的前綴時進入等待；各擊間隔上限 [`CHORD_TIMEOUT`]，
//!   逾時取消並留下提示（[`KeyResolver::take_notice`]）。
//! 每次查詢皆為雜湊查表，與綁定數量無關。

use super::defaults::EffectiveBindings;
use super::keys::{is_printable_unmodified, normalize_key, reserved_in};
use super::Action;
use std::time::{Duration, Instant};

/// chord 相鄰擊鍵的最長間隔 (FR-078-07)。
pub const CHORD_TIMEOUT: Duration = Duration::from_secs(3);

/// 一次擊鍵的解析結果。
#[derive(Debug, Clone, PartialEq)]
pub enum Resolution {
    /// 保留鍵（如 `ctrl+c`），由 UI 以硬編碼行為處理。
    Reserved(String),
    /// 觸發綁定的動作。
    Action(Action),
    /// chord 進行中，等待下一擊。
    Pending,
    /// 文字欄位聚焦，按鍵應作為文字輸入。
    TextInput,
    /// 沒有綁定（主提示列中應作為一般輸入）。
    Unhandled,
}

/// 進行中的 chord。
#[derive(Debug, Clone)]
struct PendingChord {
    keys: String,
    at: Instant,
}

/// 持有有效綁定與 chord 狀態的解析器。
#[derive(Debug, Clone, Default)]
pub struct KeyResolver {
    bindings: EffectiveBindings,
    pending: Option<PendingChord>,
    notice: Option<String>,
}

impl KeyResolver {
    /// 以有效綁定建立解析器。
    pub fn new(bindings: EffectiveBindings) -> Self {
        Self { bindings, pending: None, notice: None }
    }

    /// 熱載入後替換綁定；進行中的 chord 一併取消。
    pub fn set_bindings(&mut self, bindings: EffectiveBindings) {
        self.bindings = bindings;
        self.pending = None;
    }

    /// 目前的有效綁定。
    pub fn bindings(&self) -> &EffectiveBindings {
        &self.bindings
    }

    /// 是否有 chord 等待中。
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// 取出（並清除）待顯示的提示，例如 chord 逾時取消。
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    /// 計時檢查：chord 逾時則取消並留下提示，回傳 `true`。UI 可在閒置時定期呼叫。
    pub fn tick(&mut self, now: Instant) -> bool {
        let expired = match &self.pending {
            Some(p) => now.duration_since(p.at) > CHORD_TIMEOUT,
            None => false,
        };
        if expired {
            let p = self.pending.take().expect("pending checked above");
            self.notice = Some(format!(
                "chord '{}' cancelled: no key pressed within {}s",
                p.keys,
                CHORD_TIMEOUT.as_secs()
            ));
        }
        expired
    }

    /// 解析一次擊鍵。`contexts` 依優先序排列（最具體者在前）。
    pub fn feed(&mut self, key: &str, contexts: &[&str], text_field: bool, now: Instant) -> Resolution {
        let Ok(key) = normalize_key(key) else {
            return Resolution::Unhandled;
        };
        self.tick(now);
        if let Some(p) = self.pending.take() {
            return self.continue_chord(&format!("{} {key}", p.keys), contexts, now);
        }
        if let Some(r) = reserved_in(&key) {
            return Resolution::Reserved(r.to_string());
        }
        if text_field && is_printable_unmodified(&key) {
            return Resolution::TextInput;
        }
        // 任一作用中 context 的 chord 前綴優先於單鍵綁定。
        if contexts.iter().any(|c| self.bindings.is_prefix(c, &key)) {
            self.pending = Some(PendingChord { keys: key, at: now });
            return Resolution::Pending;
        }
        self.lookup(&key, contexts)
    }

    /// chord 第二擊以後：完整符合則觸發，仍為前綴則繼續等待，否則取消。
    fn continue_chord(&mut self, seq: &str, contexts: &[&str], now: Instant) -> Resolution {
        if let Resolution::Action(a) = self.lookup(seq, contexts) {
            return Resolution::Action(a);
        }
        if contexts.iter().any(|c| self.bindings.is_prefix(c, seq)) {
            self.pending = Some(PendingChord { keys: seq.to_string(), at: now });
            return Resolution::Pending;
        }
        self.notice = Some(format!("chord '{seq}' is not bound"));
        Resolution::Unhandled
    }

    fn lookup(&self, key: &str, contexts: &[&str]) -> Resolution {
        contexts
            .iter()
            .find_map(|c| self.bindings.get(c, key))
            .map(|a| Resolution::Action(a.clone()))
            .unwrap_or(Resolution::Unhandled)
    }
}

#[cfg(test)]
mod tests;
