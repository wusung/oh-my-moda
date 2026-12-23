//! 清單各列的文字：過濾、描述組合、跳脫與單筆上限。

use crate::skill_catalog::{SkillEntry, SkillSource};
use oh_my_moda_config::settings::SkillOverride;

const ELLIPSIS: char = '…';

/// 清單的一列；文字都已跳脫。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Row {
    pub name: String,
    pub description: Option<String>,
    pub builtin: bool,
}

/// 可由模型呼叫的技能，順序同目錄（FR-291-05、06）。
pub(super) fn rows(entries: &[SkillEntry], max_desc: usize) -> Vec<Row> {
    entries
        .iter()
        .filter(|e| !e.disable_model_invocation && e.skill_override.model_invocable())
        .map(|e| Row {
            name: escape(&e.display_name(), usize::MAX),
            description: description(e).map(|d| escape(&d, max_desc)).filter(|d| !d.is_empty()),
            builtin: e.source == SkillSource::Builtin,
        })
        .collect()
}

/// `<描述> - <when_to_use>`；沒有 `description` 時用內文第一個非空行（FR-291-04）。
fn description(entry: &SkillEntry) -> Option<String> {
    if entry.skill_override == SkillOverride::NameOnly {
        return None;
    }
    let first_line = || entry.body.lines().map(str::trim).find(|l| !l.is_empty());
    let parts = [entry.description.as_deref().or_else(first_line), entry.when_to_use.as_deref()];
    Some(parts.into_iter().flatten().collect::<Vec<_>>().join(" - "))
}

/// 轉義角括號、移除控制字元，結果不超過 `max` 字元；超過時以 `…` 結尾，不會切開 `&lt;`。
///
/// 換行等空白併成一個空格：技能描述是外部文字，不得在清單中偽造新的一列，也不讓前後兩字相連。
fn escape(text: &str, max: usize) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let mut len = 0;
    // 還放得下 `…` 的最後位置（位元組）。
    let mut cut = 0;
    for c in clean.chars().filter(|c| !c.is_control()) {
        let width = match c {
            '<' | '>' => 4,
            _ => 1,
        };
        if len + width > max {
            out.truncate(cut);
            out.push(ELLIPSIS);
            return out;
        }
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
        len += width;
        if len < max {
            cut = out.len();
        }
    }
    out
}

#[cfg(test)]
mod tests;
