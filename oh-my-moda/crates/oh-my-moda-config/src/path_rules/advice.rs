//! 規則寫法的警告、建議寫法與來源（FR-298-05、06、12，NFR-298-05）。

use std::path::Path;
use std::sync::OnceLock;

use super::normalize;
use super::sources::{known_suspect, suspect_in_file};
use super::parse::{has_parent_dir, is_single_slash, parse, Form, TEXT_ONLY_TOOLS};
use crate::permission_rules::{bash::compound_allow_note, parse_rule_parts, RuleDecision, RuleList};
use crate::tool_names::canonical;

/// CC 不會比對的寫法 → 建議的寫法；CC 有定義的寫法回 `None`。
pub fn suggestion(rule: &str) -> Option<String> {
    let (tool, pattern) = parse_rule_parts(rule)?;
    let pattern = pattern.filter(|p| p != "*")?;
    let path = comparable(&pattern);
    match canonical(&tool).as_str() {
        "write" | "notebookedit" => Some(format!("Edit({path})")),
        "grep" | "glob" => Some(format!("Read({path})")),
        "fs" => Some(format!("Read({path})（讀取、列出）或 Edit({path})（寫入）")),
        "read" | "edit" if path != pattern => Some(format!("{tool}({path})")),
        _ => None,
    }
}

/// 單一斜線與含 `..` 的路徑改寫成 `//` 絕對路徑，其餘照原樣。
fn comparable(pattern: &str) -> String {
    if pattern.starts_with('!') {
        return pattern.to_string();
    }
    if has_parent_dir(pattern) {
        let cwd = std::env::current_dir().unwrap_or_default();
        let home = dirs::home_dir();
        let start = normalize::Roots::current(&cwd, home.as_deref()).start;
        let pattern = pattern.strip_prefix('/').filter(|p| p.starts_with('/')).unwrap_or(pattern);
        return format!("/{}", normalize::absolute(pattern, &start, home.as_deref()).display());
    }
    if is_single_slash(pattern) {
        return format!("/{pattern}");
    }
    pattern.to_string()
}

/// 規則在 `list` 中永遠不會生效的原因（語法正確的前提下）；會生效時回 `None`。
pub(crate) fn inert_reason(rule: &str, list: RuleList) -> Option<String> {
    let (tool, pattern) = parse_rule_parts(rule)?;
    let pattern = pattern.filter(|p| p != "*")?;
    let tool = canonical(&tool);
    let is_path_rule = matches!(tool.as_str(), "read" | "edit");
    let hint = suggestion(rule).map(|s| format!("；請改用 {s}")).unwrap_or_default();
    if TEXT_ONLY_TOOLS.contains(&tool.as_str()) {
        // Grep、Glob、fs 改版前只有 `**` 會生效；Write、NotebookEdit 的 deny、ask 保留字串比對。
        let kept = list != RuleList::Allow && (pattern == "**" || matches!(tool.as_str(), "write" | "notebookedit"));
        return (!kept).then(|| format!("permissions.{list} 的這種寫法不比對路徑{hint}"));
    }
    (is_path_rule && matches!(parse(rule, list), Form::Inert))
        .then(|| format!("permissions.{list} 無法比對這個路徑（含 '..' 或寫法無法解析）{hint}"))
}

/// deny、ask 仍以改版前的字串比對生效時的提醒。
pub fn text_only_note(rule: &str, list: RuleList) -> Option<String> {
    if list == RuleList::Allow || inert_reason(rule, list).is_some() {
        return None;
    }
    let tool = canonical(&parse_rule_parts(rule)?.0);
    match parse(rule, list) {
        Form::OwnText if TEXT_ONLY_TOOLS.contains(&tool.as_str()) => {}
        Form::Path { pattern: None, text: Some(_), .. } => {}
        _ => return None, // 含 Bash、Skill 等本來就比對文字的工具
    }
    let hint = suggestion(rule).map(|s| format!("；請改用 {s}")).unwrap_or_default();
    Some(format!("只比對文字，換一種路徑寫法可能擋不住{hint}"))
}

/// 疑似絕對路徑的單一斜線規則（FR-298-12）：說明實際的起點 `start` 與改寫方式。
pub(crate) fn suspect_note(rule: &str, list: RuleList, start: &Path) -> String {
    let hint = suggestion(rule).unwrap_or_default();
    let kept = if list == RuleList::Allow { "，不放行該絕對路徑" } else { "；目前也擋該絕對路徑" };
    format!("單一斜線以 {} 為起點{kept}。要指絕對路徑，請改用 {hint}", start.display())
}

/// 規則 → 設定檔；啟動時建立一次。
static SOURCES: OnceLock<Vec<(RuleList, String, String)>> = OnceLock::new();

/// 啟動時呼叫：記下每條規則的設定檔，並回傳沿用字串比對、疑似絕對路徑等規則的警告（每條一行）。
pub fn startup_warnings() -> Vec<String> {
    let cwd = std::env::current_dir().unwrap_or_default();
    let rules = crate::settings::inspect_permission_rules().rules;
    let locate = |source: &str| cwd.join(Path::new(source)).display().to_string();
    let mut lines: Vec<String> = Vec::new();
    for r in rules.iter().filter(|r| r.error.is_none()) {
        let text_only = text_only_note(&r.rule, r.list).map(|note| ("matches text only", note));
        let compound = || compound_allow_note(&r.rule, r.list).map(|note| ("allows nothing", note));
        let suspect = || {
            let start = suspect_in_file(r.list, &r.rule, &r.layer, Path::new(&r.source))?;
            Some(("may be an absolute path", suspect_note(&r.rule, r.list, &start)))
        };
        let Some((problem, note)) = text_only.or_else(suspect).or_else(compound) else { continue };
        let line = format!(
            "warning: permission rule {problem}: '{}' (permissions.{}, layer: {}, source: {}): {note}",
            r.rule, r.list, r.layer, locate(&r.source)
        );
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    let sources = rules.iter().map(|r| (r.list, r.rule.clone(), locate(&r.source)));
    if SOURCES.set(sources.collect()).is_err() {
        return Vec::new(); // 同一行程只警告一次
    }
    lines
}

/// 規則寫在哪個設定檔；啟動時沒有記錄規則時為 `None`。
fn origin(list: RuleList, rule: &str) -> Option<String> {
    let source = SOURCES.get()?.iter().find(|(l, r, _)| *l == list && r == rule).map(|(_, _, s)| s.as_str());
    Some(format!("來源：{}", source.unwrap_or("--disallowed-tools／disallowedTools")))
}

/// 附在詢問原因後：命中的 ask 規則寫在哪裡（FR-316-11）。
pub fn ask_origin(decision: &RuleDecision) -> String {
    let RuleDecision::Ask(rule) = decision else { return String::new() };
    origin(RuleList::Ask, rule).map_or_else(String::new, |origin| format!("（{origin}）"))
}

/// 附在拒絕訊息後：命中規則的設定檔，以及只靠字串比對時的建議寫法（NFR-298-05）。
pub fn explain(decision: &RuleDecision) -> String {
    let (list, rule) = match decision {
        RuleDecision::Deny(r) => (RuleList::Deny, r),
        RuleDecision::Ask(r) => (RuleList::Ask, r),
        _ => return String::new(),
    };
    let mut parts = Vec::new();
    if list == RuleList::Ask {
        parts.push("此操作需要核准（needs approval）".to_string());
    }
    parts.extend(origin(list, rule));
    if text_only_note(rule, list).is_some() {
        parts.extend(suggestion(rule).map(|s| format!("這條規則只比對文字，請改用 {s}")));
    } else if known_suspect(rule) {
        parts.extend(suggestion(rule).map(|s| format!("這條規則可能是絕對路徑，請改用 {s}")));
    }
    if parts.is_empty() { String::new() } else { format!("（{}）", parts.join("；")) }
}

#[cfg(test)]
mod tests;
