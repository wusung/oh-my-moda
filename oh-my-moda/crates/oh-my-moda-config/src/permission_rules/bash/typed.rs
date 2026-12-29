//! 使用者在核准選單輸入的 Bash 規則（REQ-316 FR-316-12、22）。

use super::super::{check_rule_in, parse_rule_parts, RuleList};
use crate::terminal_chars::is_hidden;

/// 把輸入的內容（`Bash(` 與 `)` 之間的文字）換成 allow 規則；不能存時為顯示給使用者的原因。
/// 規則必須就是畫面上的文字：不得有看不見的字元，也不得解析成其他工具或其他內容。
pub fn typed_rule(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.contains(is_hidden) {
        return Err("規則含有看不見的字元；請刪除後再送出".to_string());
    }
    let rule = format!("Bash({text})");
    check_rule_in(&rule, RuleList::Allow)?;
    match parse_rule_parts(&rule) {
        Some((tool, Some(content))) if tool == "Bash" && content == text => Ok(rule),
        _ => Err(format!("語法無法解析：'{rule}' 不是單一的 Bash 規則")),
    }
}

#[cfg(test)]
mod tests;
