//! D-148／REQ-298：檔案路徑的權限規則。`Read(路徑)`、`Edit(路徑)` 比對實際檔案，不是模型寫的字串。
//!
//! deny、ask、allow 與所有檔案工具共用這一份：
//! - `parse`：規則文字 → 規則形式；`normalize`：路徑與起點；`matcher`：gitignore 比對。
//! - `legacy`：改版前的字串比對，只給 deny、ask 使用（FR-298-06）。
//! - `advice`：啟動警告、建議寫法與規則來源。

use std::path::Path;

use crate::permission::protected::names::{is_protected, Worktrees};
use crate::permission_rules::{evaluate_rules, RuleDecision, RuleList};
use crate::settings::PermissionsSettings;

pub mod advice;
mod legacy;
mod matcher;
pub mod normalize;
mod parse;

pub use normalize::{set_session_root, Roots};
use parse::{Form, Subject};

/// 工具對路徑做的事。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessKind {
    /// 讀單一檔案。
    Read,
    /// 在檔案或目錄下搜尋（Grep、Glob）。
    Search,
    /// 列出目錄。
    List,
    /// 建立或修改檔案。
    Write,
}

/// 一次檔案存取：`raw` 是模型寫的路徑，`path` 是正規化後、工具實際開啟的絕對路徑。
#[derive(Debug, Clone, Copy)]
pub struct FileAccess<'a> {
    pub kind: AccessKind,
    pub raw: &'a str,
    pub path: &'a Path,
}

/// 依 deny > ask > allow 判定一次檔案存取；`tool` 為 Claude Code 工具名（`fs` 除外）。
pub fn evaluate(permissions: &PermissionsSettings, tool: &str, access: &FileAccess, roots: &Roots) -> RuleDecision {
    let find = |rules: &[String], list| rules.iter().find(|r| rule_applies(r, list, tool, access, roots)).cloned();
    if let Some(r) = find(&permissions.deny, RuleList::Deny) {
        return RuleDecision::Deny(r);
    }
    if let Some(r) = find(&permissions.ask, RuleList::Ask) {
        return RuleDecision::Ask(r);
    }
    find(&permissions.allow, RuleList::Allow).map_or(RuleDecision::Unmatched, RuleDecision::Allow)
}

/// 沒有路徑可比對的呼叫（非檔案工具，或檔案工具缺路徑參數）：沿用一般規則。
pub fn evaluate_without_path(permissions: &PermissionsSettings, tool: &str, arg: Option<&str>) -> RuleDecision {
    evaluate_rules(&permissions.allow, &permissions.ask, &permissions.deny, tool, arg)
}

fn rule_applies(rule: &str, list: RuleList, tool: &str, access: &FileAccess, roots: &Roots) -> bool {
    match parse::parse(rule, list) {
        Form::Bare(name) => bare_applies(&name, list, tool, access.kind),
        Form::Path { subject, pattern, text } => {
            if !subject_applies(subject, list, tool, access.kind) {
                return false;
            }
            let by_text = || text.as_deref().is_some_and(|t| legacy::text_matches(t, access));
            let by_path = || {
                let pattern = pattern.as_ref();
                normalize::candidates(access.path).iter().any(|p| pattern.is_some_and(|m| m.matches(p, roots, list, access.kind)))
            };
            (by_path() || by_text()) && !newly_allows_protected(rule, list, tool, access)
        }
        Form::OwnText => legacy::rule_matches_as_before(rule, tool, access),
        Form::Inert => false,
    }
}

/// 帶路徑的規則適用哪些存取（FR-298-03）。
fn subject_applies(subject: Subject, list: RuleList, tool: &str, kind: AccessKind) -> bool {
    match (subject, kind) {
        (Subject::Edit, AccessKind::Write) => true,
        (Subject::Edit, _) => false,
        // deny `Read(路徑)` 也擋寫入，但不含 NotebookEdit（CC C21）。
        (Subject::Read, AccessKind::Write) => list == RuleList::Deny && !tool.eq_ignore_ascii_case("notebookedit"),
        (Subject::Read, _) => true,
    }
}

/// 只寫工具名的規則（FR-298-04、CC C24）。
fn bare_applies(name: &str, list: RuleList, tool: &str, kind: AccessKind) -> bool {
    if name.eq_ignore_ascii_case(tool) {
        return true;
    }
    if list == RuleList::Allow {
        return false; // allow `Read`／`Edit`／`Write` 不放行其他工具
    }
    let is_fs = tool.eq_ignore_ascii_case("fs");
    match (name.to_ascii_lowercase().as_str(), kind) {
        ("read", AccessKind::Read | AccessKind::List) => is_fs,
        ("read", AccessKind::Write) => list == RuleList::Deny && !tool.eq_ignore_ascii_case("notebookedit"),
        ("edit" | "write", AccessKind::Write) => is_fs,
        _ => false,
    }
}

/// 受保護路徑只有在改版前就會放行時才由 allow 放行，不因新比對變寬（NFR-298-02、AC-298-21）。
fn newly_allows_protected(rule: &str, list: RuleList, tool: &str, access: &FileAccess) -> bool {
    list == RuleList::Allow
        && access.kind == AccessKind::Write
        && is_protected(access.path, Worktrees::Exempt)
        && !legacy::rule_matches_as_before(rule, tool, access)
}

/// 搜尋與列出時要略過的檔案：命中 deny `Read(路徑)` 者。只編譯一次，逐檔比對。
#[derive(Debug, Default)]
pub struct HiddenPaths {
    rules: Vec<(Option<matcher::PathPattern>, Option<String>)>,
    roots: Roots,
}

impl HiddenPaths {
    pub fn new(permissions: &PermissionsSettings, roots: &Roots) -> Self {
        let rules = permissions.deny.iter().filter_map(|r| match parse::parse(r, RuleList::Deny) {
            Form::Path { subject: Subject::Read, pattern, text } => Some((pattern, text)),
            _ => None,
        });
        Self { rules: rules.collect(), roots: roots.clone() }
    }

    /// `path`（絕對路徑）不得出現在結果中。呼叫端必須在開啟檔案之前檢查。
    pub fn hides(&self, path: &Path) -> bool {
        if self.rules.is_empty() {
            return false;
        }
        let path = normalize::absolute(&path.to_string_lossy(), &self.roots.start, None);
        let raw = path.to_string_lossy();
        let access = FileAccess { kind: AccessKind::Read, raw: &raw, path: &path };
        let candidates = normalize::candidates(&path);
        self.rules.iter().any(|(pattern, text)| {
            let hit = |p: &std::path::PathBuf| pattern.as_ref().is_some_and(|m| m.matches(p, &self.roots, RuleList::Deny, AccessKind::Read));
            candidates.iter().any(hit) || text.as_deref().is_some_and(|t| legacy::text_matches(t, &access))
        })
    }
}

#[cfg(test)]
mod tests;
