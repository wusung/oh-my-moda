//! 規則文字 → 規則形式（FR-298-02、04～06）。

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};

use super::matcher::{Anchor, PathPattern};
use crate::permission_rules::{check_rule, is_open_allow, parse_rule_parts, RuleList};
use crate::tool_names::canonical;

/// 帶路徑的規則所屬的類別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Subject {
    Read,
    Edit,
}

#[derive(Debug)]
pub(super) enum Form {
    /// 只寫工具名，或 `工具(*)`。
    Bare(String),
    /// `Read(路徑)`、`Edit(路徑)`；`text` 為另外保留的字串比對（只有 deny、ask 會有）。
    Path { subject: Subject, pattern: Option<PathPattern>, text: Option<String> },
    /// 不比對路徑的寫法：整條規則沿用改版前的比對（只有 deny、ask 會有）。
    OwnText,
    /// 不生效。
    Inert,
}

/// CC 不比對路徑的工具寫法（FR-298-05）。`fs` 工具已移除（D-182），保留名稱以便對舊規則提出改寫建議。
pub(super) const TEXT_ONLY_TOOLS: [&str; 5] = ["write", "notebookedit", "grep", "glob", "fs"];

/// 路徑中有 `..` 這一層（CC C10：不生效）。
pub(super) fn has_parent_dir(pattern: &str) -> bool {
    pattern.split('/').any(|s| s == "..")
}

/// 單一斜線開頭的絕對路徑（CC C5）。
pub(super) fn is_single_slash(pattern: &str) -> bool {
    pattern.starts_with('/') && !pattern.starts_with("//")
}

type Parsed = RwLock<HashMap<String, Arc<Form>>>;

/// 同 `parse`，保留解析過的規則（NFR-298-03）。結果只取決於規則文字與清單，不含檔案系統狀態。
pub(super) fn parsed(rule: &str, list: RuleList) -> Arc<Form> {
    /// 規則來自設定檔，數量有限；超過時清空，避免長時間執行時持續增加。
    const LIMIT: usize = 4096;
    static KNOWN: LazyLock<[Parsed; 3]> = LazyLock::new(Default::default);
    let known = &KNOWN[match list {
        RuleList::Deny => 0,
        RuleList::Ask => 1,
        RuleList::Allow => 2,
    }];
    if let Some(form) = known.read().unwrap_or_else(|e| e.into_inner()).get(rule) {
        return form.clone();
    }
    let form = Arc::new(parse(rule, list));
    let mut known = known.write().unwrap_or_else(|e| e.into_inner());
    if known.len() >= LIMIT {
        known.clear();
    }
    known.insert(rule.to_string(), form.clone());
    form
}

pub(super) fn parse(rule: &str, list: RuleList) -> Form {
    if check_rule(rule).is_err() || is_open_allow(rule, list) {
        return Form::Inert;
    }
    let Some((tool, pattern)) = parse_rule_parts(rule) else { return Form::Inert };
    let tool = canonical(&tool);
    let Some(pattern) = pattern.filter(|p| p != "*") else { return Form::Bare(tool) };
    let strict = list != RuleList::Allow;
    let subject = match tool.as_str() {
        "read" => Subject::Read,
        "edit" => Subject::Edit,
        _ if strict => return Form::OwnText,
        _ => return Form::Inert,
    };
    if pattern.starts_with('!') {
        return Form::Inert; // 階段 C（SA-322）
    }
    let compiled = if has_parent_dir(&pattern) { None } else { path_pattern(&pattern) };
    let keep_text = compiled.is_none() || is_single_slash(&pattern);
    match (compiled, strict) {
        (None, false) => Form::Inert,
        (pattern_or_none, _) => Form::Path { subject, pattern: pattern_or_none, text: (strict && keep_text).then_some(pattern) },
    }
}

/// 編譯路徑；寫法無法解析時回 `None`。
fn path_pattern(pattern: &str) -> Option<PathPattern> {
    if let Some(rest) = pattern.strip_prefix("//") {
        return PathPattern::new(Anchor::Filesystem, rest);
    }
    if pattern == "~" {
        return PathPattern::new(Anchor::Home, "");
    }
    if let Some(rest) = pattern.strip_prefix("~/") {
        return PathPattern::new(Anchor::Home, rest);
    }
    match pattern.strip_prefix('/') {
        Some(rest) => PathPattern::new(Anchor::Filesystem, rest),
        None => PathPattern::new(Anchor::Roots, pattern),
    }
}

#[cfg(test)]
mod tests;
