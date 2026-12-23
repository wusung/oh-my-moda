//! 以同一組 deny、ask 規則判定多個檔案（SA-323）。

use std::path::Path;
use std::sync::Arc;

use super::links::{matches_split, through_links, DirCache, Places};
use super::matcher::{names, PathPattern};
use super::parse::{parsed, Form, Subject};
use super::{path_hits, AccessKind, FileAccess, Roots};
use crate::permission_rules::{RuleDecision, RuleList};
use crate::settings::PermissionsSettings;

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
