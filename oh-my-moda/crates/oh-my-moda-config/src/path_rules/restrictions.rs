//! 以同一組 deny、ask 規則判定多個檔案（SA-323）。

use std::sync::Arc;

use super::links::{matches_split, through_links, DirCache, Places};
use super::matcher::{names, PathPattern};
use super::parse::{parsed, Form};
use super::{path_rule_hits, FileAccess, Roots};
use crate::permission_rules::{RuleDecision, RuleList};
use crate::settings::PermissionsSettings;

/// deny、ask 中的 `Read(路徑)`、`Edit(路徑)`；只寫工具名的規則與 allow 不適用（CC C24）。
///
/// 結果與 `evaluate` 相同，但起點與規則經過的連結只解析一次（NFR-298-03）。只供單次判定使用，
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

    /// 命中的規則：`Deny`、`Ask` 或 `Unmatched`。
    pub fn evaluate(&self, tool: &str, access: &FileAccess) -> RuleDecision {
        let (paths, _) = Places::locate(access.path);
        let paths: Vec<_> = paths.iter().map(|p| names(p)).collect();
        let found = self.rules.iter().find(|(list, _, form, moved)| {
            let one = |pattern: &PathPattern| paths.iter().any(|p| matches_split(pattern, p, &self.roots, *list, access.kind));
            path_rule_hits(form, *list, tool, access, |pattern| one(pattern) || moved.iter().any(one))
        });
        match found {
            Some((RuleList::Deny, rule, ..)) => RuleDecision::Deny(rule.clone()),
            Some((_, rule, ..)) => RuleDecision::Ask(rule.clone()),
            None => RuleDecision::Unmatched,
        }
    }
}
