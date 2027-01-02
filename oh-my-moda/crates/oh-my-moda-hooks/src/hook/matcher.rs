//! 一組 hook 的 `matcher` 是否符合（REQ-309 FR-309-02，同 Claude Code）；各事件比對的對象不同，規則相同：
//! - 省略、空白、`*`：全部符合；
//! - 只含英數、`_`、`-`、空白、`,`、`|`：名稱清單，須完整相符並區分大小寫；
//! - 其他：不錨定的正規表示式。無效時該組不執行，每個行程只警告一次。
use oh_my_moda_config::settings::{hook_events, tool_matcher};

/// `target` 是工具事件的工具名稱、`Interrupt` 的中斷來源、`PreCompact` 的 trigger、
/// `SessionStart` 的 source、`SessionEnd` 的 reason、`PreModelSwitch`／`PostModelSwitch` 的
/// to_model，或 `SubagentStop` 的代理類型；其他事件不套用 matcher。
pub(super) fn applies(event: &str, matcher: &str, target: &str) -> bool {
    match event {
        event if tool_matcher::is_tool_event(event) => matches(event, matcher, target, tool_matcher::is_tool),
        "Interrupt" => matches(event, matcher, target, |name, source| name == source),
        "PreCompact" => matches(event, matcher, target, |name, trigger| name == trigger),
        "PreModelSwitch" => matches(event, matcher, target, |name, to_model| name == to_model),
        "PostModelSwitch" => matches(event, matcher, target, |name, to_model| name == to_model),
        "SessionEnd" => matches(event, matcher, target, |name, reason| name == reason),
        "SessionStart" => matches(event, matcher, target, |name, source| name == source),
        "SubagentStop" => matches(event, matcher, target, |name, kind| name == kind),
        _ => true,
    }
}

fn matches(event: &str, matcher: &str, target: &str, same: fn(&str, &str) -> bool) -> bool {
    let matcher = matcher.trim();
    if matcher.is_empty() || matcher == "*" {
        return true;
    }
    if let Some(names) = tool_matcher::names(matcher) {
        return names.iter().any(|name| same(name, target));
    }
    match regex::Regex::new(matcher) {
        Ok(regex) => regex.is_match(target),
        Err(_) => {
            let shown = hook_events::display_name(matcher);
            crate::http::warn_once(format!("invalid {event} hook matcher \"{shown}\"; its hooks will not run"));
            false
        }
    }
}

#[cfg(test)]
mod tests;
