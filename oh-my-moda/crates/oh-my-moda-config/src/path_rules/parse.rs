//! 規則文字 → 規則形式（FR-298-02、04～06）。

use super::matcher::{Anchor, PathPattern};
use crate::permission_rules::{check_rule, parse_rule_parts, RuleList};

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

pub(super) fn parse(rule: &str, list: RuleList) -> Form {
    if check_rule(rule).is_err() {
        return Form::Inert;
    }
    let Some((tool, pattern)) = parse_rule_parts(rule) else { return Form::Inert };
    let tool = tool.to_ascii_lowercase();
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
