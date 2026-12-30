//! 一條帶路徑的規則在各來源中的比對方式（SA-322）。
//!
//! 同一段文字可能出現在多個來源，起點與例外各不相同；每個來源各產生一個 [`Use`]，任一個符合就算符合。

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::links::{matches_split, through_links, DirCache};
use super::matcher::{Anchor, PathPattern};
use super::parse::{parsed, Form};
use super::{AccessKind, Roots};
use crate::permission_rules::RuleList;
use crate::settings::PermissionsSettings;

/// 規則在一個來源中的比對方式。
#[derive(Debug)]
pub(super) struct Use {
    form: Arc<Form>,
    /// 單一斜線的起點不是會話起始目錄時，改用這一組起點。
    roots: Option<Vec<Roots>>,
    /// 同一來源中排在後面的 `!` 規則。
    exceptions: Vec<Arc<Form>>,
    /// 疑似絕對路徑的 deny、ask：另以檔案系統根目錄為起點，並保留文字比對（FR-298-12）。
    absolute: Option<PathPattern>,
}

impl Use {
    fn plain(form: &Arc<Form>) -> Self {
        Self { form: form.clone(), roots: None, exceptions: Vec::new(), absolute: None }
    }

    fn pattern(&self) -> Option<&PathPattern> {
        if let Form::Path { pattern, .. } = &*self.form { pattern.as_ref() } else { None }
    }

    /// 要沿用的改版前文字比對（FR-298-06、12）；`!` 不能排除它命中的檔案。
    pub(super) fn text(&self) -> Option<&str> {
        let Form::Path { pattern, text, .. } = &*self.form else { return None };
        text.as_deref().filter(|_| pattern.is_none() || self.absolute.is_some())
    }

    fn roots<'a>(&'a self, session: &'a [Roots]) -> &'a [Roots] {
        self.roots.as_deref().unwrap_or(session)
    }

    fn exceptions(&self) -> Vec<&PathPattern> {
        self.exceptions.iter().filter_map(|f| if let Form::Exception { pattern, .. } = &**f { Some(pattern) } else { None }).collect()
    }

    /// 路徑（各層名稱 `names`）是否符合；不含規則經過連結後的位置與文字比對。
    pub(super) fn hits(&self, names: &[Cow<str>], session: &[Roots], list: RuleList, kind: AccessKind) -> bool {
        let absolute = |p: &PathPattern| matches_split(p, names, session, list, kind);
        self.absolute.as_ref().is_some_and(absolute) || self.pattern().is_some_and(|p| self.from_source(p, names, session, list, kind))
    }

    fn from_source(&self, pattern: &PathPattern, names: &[Cow<str>], session: &[Roots], list: RuleList, kind: AccessKind) -> bool {
        let roots = self.roots(session);
        if self.exceptions.is_empty() {
            return matches_split(pattern, names, roots, list, kind);
        }
        let exceptions = self.exceptions();
        if list == RuleList::Allow {
            // allow 取較窄的一邊：例外以 deny 的範圍比對，排除整個目錄也算
            let excepted = |e: &&PathPattern| matches_split(e, names, session, RuleList::Deny, kind);
            return matches_split(pattern, names, roots, list, kind) && !exceptions.iter().any(excepted);
        }
        roots.iter().any(|r| pattern.matches_except(&exceptions, names, r))
    }

    /// 規則開頭經過連結時，以實際位置為起點的規則（FR-298-07）。
    pub(super) fn moved(&self, session: &[Roots], dirs: &DirCache, wanted: impl Fn(&Path) -> bool) -> Vec<PathPattern> {
        let mut found = self.pattern().map_or_else(Vec::new, |p| through_links(p, self.roots(session), dirs, &wanted));
        found.extend(self.absolute.iter().flat_map(|p| through_links(p, session, dirs, &wanted)));
        found
    }

    /// 是否可能符合目錄 `dir` 之下的檔案；不看例外，寧可多算。無法解析的寫法算可能。
    pub(super) fn may_reach_below(&self, dir: &[Cow<str>], session: &[Roots]) -> bool {
        let below = |p: &PathPattern, roots: &[Roots]| roots.iter().any(|r| p.may_reach_below(dir, r));
        self.pattern().is_none_or(|p| below(p, self.roots(session))) || self.absolute.as_ref().is_some_and(|p| below(p, session))
    }
}

/// 一個清單的規則與其來源。
pub(super) struct Uses<'a> {
    permissions: &'a PermissionsSettings,
    pub list: RuleList,
    pub rules: &'a [String],
    /// 任一來源有 `!` 規則；多數設定沒有，可以略過查找。
    has_exceptions: bool,
}

impl<'a> Uses<'a> {
    pub(super) fn new(permissions: &'a PermissionsSettings, list: RuleList) -> Self {
        let rules: &[String] = match list {
            RuleList::Allow => &permissions.allow,
            RuleList::Ask => &permissions.ask,
            RuleList::Deny => &permissions.deny,
        };
        Self { permissions, list, rules, has_exceptions: rules.iter().any(|r| r.contains('!')) }
    }

    /// `rule`（已解析為 `form`）在各來源中的比對方式；不是帶路徑的規則時為空。
    pub(super) fn of(&self, rule: &str, form: &Arc<Form>) -> Vec<Use> {
        let Form::Path { pattern, .. } = &**form else { return Vec::new() };
        match pattern {
            Some(p) if p.anchor() == Anchor::Source => self.from_start(rule, form, p),
            Some(p) if self.has_exceptions && p.can_be_excepted() => self.with_exceptions(rule, form),
            _ => vec![Use::plain(form)],
        }
    }

    /// 單一斜線：每個來源各自的起點。
    fn from_start(&self, rule: &str, form: &Arc<Form>, pattern: &PathPattern) -> Vec<Use> {
        let strict = self.list != RuleList::Allow;
        let make = |roots, suspect: bool| Use { roots, absolute: (strict && suspect).then(|| pattern.as_absolute()), ..Use::plain(form) };
        let views = |base: &PathBuf| Roots { start: base.clone(), ..Default::default() }.views();
        let sources = self.permissions.sources.iter();
        let found: Vec<Use> =
            sources.filter_map(|s| s.find(self.list, rule).map(|suspect| make(s.base.as_ref().map(views), suspect))).collect();
        // 來源不明：以會話起始目錄為起點；deny、ask 無法確定時兩種都擋
        if found.is_empty() { vec![make(None, true)] } else { found }
    }

    /// 相對規則：每個來源中排在它後面的例外。
    fn with_exceptions(&self, rule: &str, form: &Arc<Form>) -> Vec<Use> {
        let make = |later: Vec<&str>| Use {
            exceptions: later.into_iter().filter_map(|r| self.exception(r, form)).collect(),
            ..Use::plain(form)
        };
        let sources = || self.permissions.sources.iter();
        let found: Vec<Use> =
            sources().filter(|s| s.find(self.list, rule).is_some()).map(|s| make(s.after(self.list, rule).collect())).collect();
        if !found.is_empty() {
            return found;
        }
        // 來源不明的規則視為同一個來源（命令列、會話中新增）
        let at = self.rules.iter().rposition(|r| r == rule).map_or(self.rules.len(), |i| i + 1);
        let unknown = |r: &&str| sources().all(|s| s.find(self.list, r).is_none());
        vec![make(self.rules[at..].iter().map(String::as_str).filter(unknown).collect())]
    }

    /// `rule` 是與 `form` 同一種（Read 或 Edit）的例外時，回傳它。
    fn exception(&self, rule: &str, form: &Form) -> Option<Arc<Form>> {
        if !rule.contains('!') {
            return None;
        }
        let Form::Path { subject, .. } = form else { return None };
        let found = parsed(rule, self.list);
        matches!(&*found, Form::Exception { subject: s, .. } if s == subject).then_some(found)
    }
}

#[cfg(test)]
mod tests;
