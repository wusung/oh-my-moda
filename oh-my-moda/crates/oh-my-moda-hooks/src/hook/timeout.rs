//! hook 逾時：預設值查表與有效值（D-112；REQ-004 FR-004-06，對標 Claude Code）。
use oh_my_moda_config::settings::{HookCommand, HookTimeout};
use std::time::Duration;

/// 事件專屬預設（秒），優先於 [`TYPE_DEFAULTS`]。依字母序。
const EVENT_DEFAULTS: &[(&str, u64)] = &[
    ("Interrupt", 30),
    ("PreSkillShellCommand", 30),
    ("UserPromptSubmit", 30),
];

/// hook 類型預設（秒）。依字母序；新增類型只加一筆。
const TYPE_DEFAULTS: &[(&str, u64)] = &[
    ("command", 600),
    ("http", 600),
];

/// 表中沒有的類型。
const FALLBACK_SECS: u64 = 600;

fn default_timeout(event: &str, kind: &str) -> Duration {
    let find = |table: &[(&str, u64)], key: &str| table.iter().find(|(k, _)| *k == key).map(|(_, secs)| *secs);
    let secs = find(EVENT_DEFAULTS, event).or_else(|| find(TYPE_DEFAULTS, kind)).unwrap_or(FALLBACK_SECS);
    Duration::from_secs(secs)
}

/// 此 hook 的有效逾時：合法的 `timeout` 欄位優先，否則查預設值。
pub(crate) fn effective_timeout(event: &str, hook: &HookCommand) -> Duration {
    match hook.timeout {
        HookTimeout::After(limit) => limit,
        HookTimeout::Unset | HookTimeout::Invalid(_) => default_timeout(event, &hook.kind),
    }
}

#[cfg(test)]
mod tests;
