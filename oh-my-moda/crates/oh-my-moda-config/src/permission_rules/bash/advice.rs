//! 不再生效的複合 allow 規則（REQ-153「既有的複合規則」）：啟動時提醒並建議寫法。

use super::segment::text_from;
use crate::bash_script::{parse, Item};
use crate::permission_rules::{parse_rule_parts, RuleList};
use crate::tool_names;

/// 不需要規則的內建命令，建議寫法中略過。
const NO_RULE: [&str; 6] = ["cd", "echo", "false", "printf", "pwd", "true"];

/// allow 規則含 `*` 與未加引號的分隔符號時的提醒；其他規則回 `None`。
pub fn compound_allow_note(rule: &str, list: RuleList) -> Option<String> {
    let (tool, pattern) = parse_rule_parts(rule).filter(|_| list == RuleList::Allow)?;
    let pattern = pattern.filter(|p| tool_names::matches(&tool, "bash") && p.contains('*'))?;
    let pattern = pattern.strip_suffix(":*").map(|base| format!("{base} *")).unwrap_or(pattern);
    let (items, _) = parse(&pattern);
    if !items.iter().any(|i| matches!(i, Item::Op(_))) {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    for item in &items {
        let Item::Command(cmd) = item else { continue };
        let name = cmd.written.words.first().map_or("", |w| w.raw.as_str());
        let part = format!("Bash({})", text_from(cmd, 0));
        // `Bash(*)` 會放行全部命令，不能當成建議
        if !name.is_empty() && !name.starts_with('*') && !NO_RULE.contains(&name) && !parts.contains(&part) {
            parts.push(part);
        }
    }
    let hint = if parts.is_empty() { "每個命令各寫一條規則".to_string() } else { parts.join("、") };
    Some(format!("命令改為逐段比對，含 '*' 與分隔符號的 allow 規則不會放行任何命令；請改用 {hint}"))
}
