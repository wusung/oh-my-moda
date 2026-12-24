//! 以同一組 deny、ask 規則判定多個檔案（SA-323）。

use std::path::Path;
use std::sync::Arc;

use super::links::{matches_split, through_links, DirCache, Places};
use super::matcher::{names, PathPattern};
use super::parse::{parsed, Form, Subject};
use super::{path_hits, AccessKind, FileAccess, Roots};
use crate::permission_rules::{RuleDecision, RuleList};
use crate::settings::PermissionsSettings;
use crate::tool_names;

/// Bash 命令對一個檔案的用途，決定適用哪一種規則（FR-298-10「規則對應」，D-223）。
/// 與檔案工具不同：deny `Read(路徑)` 不擋只寫入的目標。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandUse {
    /// 只比對 `Read(路徑)`。
    Read,
    /// 只寫入或刪除：只比對 `Edit(路徑)`。
    Write,
    /// 兩種規則都比對：`cp`、`mv` 的來源，`sed -i` 的目標。
    Both,
}

impl CommandUse {
    pub fn obeys_read(self) -> bool {
        self != CommandUse::Write
    }

    pub fn obeys_edit(self) -> bool {
        self != CommandUse::Read
    }
}

/// deny、ask 中的 `Read(路徑)`、`Edit(路徑)`；只寫工具名的規則與 allow 不適用（CC C24）。
///
/// 路徑比對的結果與 `path_rules::evaluate` 相同，但起點與規則經過的連結只解析一次（NFR-298-03）。只供單次判定使用，
/// 不得保留，因為連結可能改變。
pub struct Restrictions {
    /// deny 在前；最後一項是規則經過連結後的實際位置。
    rules: Vec<(RuleList, String, Arc<Form>, Vec<PathPattern>)>,
    roots: Vec<Roots>,
}

impl Restrictions {
    /// 沒有這類規則時回 `None`，也不呼叫 `roots`。
    pub fn new(permissions: &PermissionsSettings, roots: impl FnOnce() -> Roots) -> Option<Self> {
        let lists = [(RuleList::Deny, &permissions.deny), (RuleList::Ask, &permissions.ask)];
        let all = lists.into_iter().flat_map(|(list, rules)| rules.iter().map(move |r| (list, r)));
        let paths = all.map(|(list, rule)| (list, rule, parsed(rule, list))).filter(|(_, _, form)| matches!(**form, Form::Path { .. }));
        let paths: Vec<_> = paths.collect();
        if paths.is_empty() {
            return None;
        }
        let (roots, dirs) = (roots().views(), DirCache::default());
        let moved = |form: &Form| match form {
            Form::Path { pattern: Some(pattern), .. } => through_links(pattern, &roots, &dirs, |_| true),
            _ => Vec::new(),
        };
        let rules = paths.into_iter().map(|(list, rule, form)| {
            let moved = moved(&form);
            (list, rule.clone(), form, moved)
        });
        Some(Self { rules: rules.collect(), roots })
    }

    /// Bash 命令中的一個檔案命中的規則：`Deny`、`Ask` 或 `Unmatched`。`raw` 是命令中的寫法。
    pub fn for_command(&self, usage: CommandUse, raw: &str, path: &Path) -> RuleDecision {
        // 規則是否適用由 `usage` 決定；`kind` 在路徑比對中只區分是否為搜尋
        let access = FileAccess { kind: AccessKind::Read, raw, path };
        self.first(&access, |subject, _| match subject {
            Subject::Read => usage.obeys_read(),
            Subject::Edit => usage.obeys_edit(),
        })
    }

    /// 是否有 `Read(路徑)` 規則可能涵蓋 `dir` 之下的檔案（REQ-304 FR-304-19）；無法確定時算有。
    pub fn may_read_below(&self, dir: &Path) -> bool {
        let (dirs, resolved) = Places::locate(dir);
        let below = |pattern: &PathPattern| dirs.iter().any(|d| self.roots.iter().any(|r| pattern.may_reach_below(&names(d), r)));
        !resolved
            || self.rules.iter().any(|(_, _, form, moved)| match &**form {
                Form::Path { subject: Subject::Read, pattern, text } => {
                    pattern.as_ref().is_none_or(below)
                        || moved.iter().any(below)
                        || text.as_ref().is_some_and(|t| dirs.iter().any(|d| text_may_reach(t, d)))
                }
                _ => false,
            })
    }

    /// 以檔案工具的對應判定，供測試確認路徑比對與 `path_rules::evaluate` 一致。
    #[cfg(test)]
    pub(crate) fn evaluate(&self, tool: &str, access: &FileAccess) -> RuleDecision {
        self.first(access, |subject, list| super::subject_applies(subject, list, tool, access.kind))
    }

    /// 第一條適用且符合路徑的規則。
    fn first(&self, access: &FileAccess, applies: impl Fn(Subject, RuleList) -> bool) -> RuleDecision {
        let (paths, _) = Places::locate(access.path);
        let paths: Vec<_> = paths.iter().map(|p| names(p)).collect();
        let found = self.rules.iter().find(|(list, _, form, moved)| {
            let one = |pattern: &PathPattern| paths.iter().any(|p| matches_split(pattern, p, &self.roots, *list, access.kind));
            matches!(**form, Form::Path { subject, .. } if applies(subject, *list))
                && path_hits(form, access, |pattern| one(pattern) || moved.iter().any(one))
        });
        match found {
            Some((RuleList::Deny, rule, ..)) => RuleDecision::Deny(rule.clone()),
            Some((_, rule, ..)) => RuleDecision::Ask(rule.clone()),
            None => RuleDecision::Unmatched,
        }
    }
}

/// 是否寫成 `Read(…)`，包含別名與含 `*` 的名稱（`ReadTool(…)`、`Re*(…)`）；不論內容是否有效。
pub fn is_read_rule(rule: &str) -> bool {
    rule.split_once('(').is_some_and(|(tool, _)| tool_names::matches(tool, "read"))
}

/// deny、ask 中是否有看不懂的 `Read(…)` 規則；它的範圍無法確定（REQ-304 FR-304-19）。
pub fn has_unclear_read_rule(permissions: &PermissionsSettings) -> bool {
    if permissions.unclear_read_rule {
        return true;
    }
    let lists = [(RuleList::Deny, &permissions.deny), (RuleList::Ask, &permissions.ask)];
    let mut rules = lists.into_iter().flat_map(|(list, rules)| rules.iter().map(move |r| (list, r)));
    rules.any(|(list, rule)| is_read_rule(rule) && matches!(*parsed(rule, list), Form::Inert))
}

/// 字串比對的規則（`*` 可跨越 `/`）是否可能符合 `dir` 之下的檔案：看第一個萬用字元之前的部分。
fn text_may_reach(text: &str, dir: &Path) -> bool {
    let fixed = text.split(['*', '?', '[', '\\']).next().unwrap_or_default().to_lowercase();
    let dir = dir.to_string_lossy().to_lowercase();
    fixed.starts_with(&dir) || dir.starts_with(&fixed)
}
