//! 規則文字 → 規則形式（FR-298-02、04～06）。

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};

use super::matcher::{Anchor, PathPattern};
use crate::permission_rules::{check_rule, is_open_allow, param, parse_rule_parts, RuleList};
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
    /// `Read(路徑)`、`Edit(路徑)`；`text` 為改版前的字串比對（只有 deny、ask 會有），
    /// 單一斜線的規則只在疑似絕對路徑時使用（FR-298-12，見 `uses`）。
    Path { subject: Subject, pattern: Option<PathPattern>, text: Option<String> },
    /// `Read(!路徑)`、`Edit(!路徑)`：排除同一來源中排在前面的規則（FR-298-09）；本身不比對。
    Exception { subject: Subject, pattern: PathPattern },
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

/// 單一斜線開頭：起點由規則來源決定（FR-298-08）。
pub(super) fn is_single_slash(pattern: &str) -> bool {
    pattern.starts_with('/') && !pattern.starts_with("//")
}

/// `Read(/路徑)`、`Edit(/路徑)` 的路徑；其他寫法與含 `..` 者回 `None`。
pub(super) fn slash_path(rule: &str) -> Option<String> {
    let (tool, pattern) = parse_rule_parts(rule)?;
    let is_path_rule = matches!(canonical(&tool).as_str(), "read" | "edit");
    pattern.filter(|p| is_path_rule && is_single_slash(p) && !has_parent_dir(p))
}

type Parsed = RwLock<HashMap<String, Arc<Form>>>;

/// 同 `parse`，保留解析過的規則（NFR-298-03）。結果只取決於規則文字與清單，
/// 不含檔案系統狀態，也不含規則來源的起點與例外。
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
    // 參數規則（REQ-401）不比對路徑。
    if strict && param::replaces_content(&tool, &pattern) {
        return Form::Inert;
    }
    let subject = match tool.as_str() {
        "read" => Subject::Read,
        "edit" => Subject::Edit,
        _ if strict => return Form::OwnText,
        _ => return Form::Inert,
    };
    if let Some(rest) = pattern.strip_prefix('!') {
        return exception(subject, rest);
    }
    let compiled = if has_parent_dir(&pattern) { None } else { path_pattern(&pattern) };
    let keep_text = compiled.is_none() || is_single_slash(&pattern);
    match (compiled, strict) {
        (None, false) => Form::Inert,
        (pattern_or_none, _) => Form::Path { subject, pattern: pattern_or_none, text: (strict && keep_text).then_some(pattern) },
    }
}

/// `!` 之後的路徑。`/`、`//`、`~/` 開頭也以會話起始目錄為起點（FR-298-09）。
fn exception(subject: Subject, path: &str) -> Form {
    let anchor = if path.starts_with('/') { Anchor::Source } else { Anchor::Roots };
    let pattern = if has_parent_dir(path) { None } else { PathPattern::new(anchor, path) };
    pattern.map_or(Form::Inert, |pattern| Form::Exception { subject, pattern })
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
        Some(rest) => PathPattern::new(Anchor::Source, rest),
        None => PathPattern::new(Anchor::Roots, pattern),
    }
}

#[cfg(test)]
mod tests;
