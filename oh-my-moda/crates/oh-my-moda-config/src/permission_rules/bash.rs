//! D-219（REQ-153 B-1 節）：Bash 權限規則逐段比對。
//!
//! 命令由 `bash_script` 解析，deny、ask 與 allow 各有獨立的判定，看不懂的寫法都往嚴的方向走：
//! - `restrict`（deny、ask）：任一段符合就生效，盡量多比對。
//! - `allow`：白名單，每一段都要有規則，寫入的檔案另需核准。
//! - `evaluated`：bash 會再計算一次的引數，以及不需要規則的測試式。
//! - `segment`：切段、粗略切段與語法是否完整；`prefix`：`timeout`、`env` 等前綴，兩種判定各一份清單。
//! - `inner`：`bash -c`、`eval`、`find -exec` 等執行的命令；`variants`：開頭的字詞可能為空或由變數指定時，實際執行的命令。
//! - `external`：段落是否確定由外部程式執行；之後的唯讀段落才能免規則（D-172）。
//! - `targets`：`tee`、`<` 存取的檔案與 acceptEdits 的檔案命令。
//! - `typed`：使用者在核准選單輸入的規則。
//! - `writes`：重新導向的寫入目標；`advice`：啟動警告。
//!
//! 以實際執行的 shell 解讀（REQ-320 FR-320-08）：選用 bash 時只用 bash；退回 `sh` 時可能是 dash 或 bash，
//! 解讀不同的寫法兩種都算。

mod advice;
mod allow;
mod evaluated;
mod external;
mod inner;
mod prefix;
mod restrict;
mod segment;
pub mod suggest;
mod targets;
mod typed;
pub(crate) mod variants;
mod writes;

pub use advice::compound_allow_note;
pub(crate) use restrict::{hidden, runs_text, Hidden};
pub use typed::typed_rule;
pub use writes::Place;

use std::cell::OnceCell;

use super::{check_rule, is_open_allow, param, parse_rule_parts, pattern_matches, RuleDecision, RuleList};
use crate::bash_script::ShellKind;
use crate::shell::{bashrc_snapshot, current};
use crate::tool_names;

/// 一條 Bash 規則。
struct Pattern<'r> {
    rule: &'r str,
    /// `None`：不帶範圍（`Bash`、`Bash(*)`、`Bash(**)`）。
    text: Option<String>,
}

impl Pattern<'_> {
    fn matches(&self, text: &str) -> bool {
        self.text.as_ref().is_none_or(|p| pattern_matches(p, text))
    }
}

/// 清單中的 Bash 規則；無法解析的規則不生效。
fn patterns(rules: &[String], list: RuleList) -> Vec<Pattern<'_>> {
    let parsed = rules.iter().filter(|rule| !is_open_allow(rule, list)).filter_map(|rule| {
        let (_, text) = parse_rule_parts(rule).filter(|(tool, _)| tool_names::matches(tool, "bash"))?;
        check_rule(rule).ok()?;
        let text = text.filter(|p| p != "*" && p != "**");
        // 參數規則（REQ-401）不是命令樣式。
        if list != RuleList::Allow && text.as_deref().is_some_and(|p| param::replaces_content("bash", p)) {
            return None;
        }
        // 先換成 ` *`，逐段比對時不必每次轉換
        let text = text.map(|p| p.strip_suffix(":*").map(|base| format!("{base} *")).unwrap_or(p));
        Some(Pattern { rule, text })
    });
    parsed.collect()
}

/// 判定結果與說明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judgement {
    pub decision: RuleDecision,
    /// 給使用者與模型看的理由：命中的那一段，或不能放行的原因。控制字元已改為看得見的寫法。
    pub note: Option<String>,
}

/// 依 deny > ask > allow 判定由 `shell` 執行的整個命令。沒有 `place` 時無法判定寫入目標與目錄，allow 一律不放行這類命令。
pub fn judge(
    shell: ShellKind,
    allow: &[String],
    ask: &[String],
    deny: &[String],
    command: &str,
    place: Option<&Place>,
) -> Judgement {
    let (deny, ask) = (patterns(deny, RuleList::Deny), patterns(ask, RuleList::Ask));
    let scoped = deny.iter().chain(&ask).find(|p| p.text.is_some());
    // 只解析一次；沒有帶範圍的規則時不需要解析
    let parsed = OnceCell::new();
    let readings = || parsed.get_or_init(|| segment::readings(command, shell)).as_slice();
    let texts = scoped.map(|_| restrict::texts(command, readings(), shell)).unwrap_or_default();
    let done = |decision: RuleDecision, note: Option<String>| Judgement { decision, note: note.map(|n| visible(&n)) };
    let shell_is_bash = matches!(shell, ShellKind::Bash);
    if let Some((rule, segment)) = texts.first_hit(&deny) {
        return done(RuleDecision::Deny(rule.to_string()), segment.map(|s| format!("命中的部分：「{}」", short(s))));
    }
    // FR-320-12：deny 另比對別名展開後的文字。
    if shell_is_bash {
        if let Some((rule, segment)) = alias_expanded_hit(&deny, command, shell) {
            return done(RuleDecision::Deny(rule), segment.map(|s| format!("命中的部分：「{}」", short(&s))));
        }
    }
    if let Some((rule, segment)) = texts.first_hit(&ask) {
        return done(RuleDecision::Ask(rule.to_string()), segment.map(|s| format!("命中的部分：「{}」", short(s))));
    }
    // FR-320-12：ask 另比對別名展開後的文字。
    if shell_is_bash {
        if let Some((rule, segment)) = alias_expanded_hit(&ask, command, shell) {
            return done(RuleDecision::Ask(rule), segment.map(|s| format!("命中的部分：「{}」", short(&s))));
        }
    }
    if let Some(rule) = scoped.filter(|_| texts.unclear) {
        let note = "無法解析這個命令，不能確認是否命中這條規則；請檢查引號、括號是否成對";
        return done(RuleDecision::Ask(rule.rule.to_string()), Some(note.to_string()));
    }
    let allow = patterns(allow, RuleList::Allow);
    if let Some(all) = allow.iter().find(|p| p.text.is_none()) {
        return done(RuleDecision::Allow(all.rule.to_string()), None);
    }
    // acceptEdits 的檔案命令相接時，沒有規則也可能放行（FR-153-36）
    if allow.is_empty() && !place.is_some_and(|p| p.accept_edits) {
        return done(RuleDecision::Unmatched, None);
    }
    match allow::permits(command, shell, readings(), &allow, place) {
        Ok(rule) => done(RuleDecision::Allow(rule.to_string()), None),
        Err(reason) => done(RuleDecision::Unmatched, Some(reason)),
    }
}

/// 訊息中的命令片段；太長時截斷。
fn short(text: &str) -> String {
    const MAX: usize = 120;
    let mut shown: String = text.chars().take(MAX).collect();
    if shown.len() < text.len() {
        shown.push('…');
    }
    shown
}

/// 控制字元與雙向控制字元改為看得見的寫法（同 D-180），命令內容才不能偽造訊息。
fn visible(text: &str) -> String {
    let hidden = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\0'..='\x7f' if hidden(c) => out.push_str(&format!("\\x{:02x}", c as u32)),
            _ if hidden(c) => out.extend(c.escape_unicode()),
            _ => out.push(c),
        }
    }
    out
}

/// FR-320-12：將命令的首詞以 `~/.bashrc` 別名展開後，再比對 restrict 規則。
fn alias_expanded_hit(patterns: &[Pattern<'_>], command: &str, shell: ShellKind) -> Option<(String, Option<String>)> {
    let snapshot = bashrc_snapshot(current());
    let aliases = snapshot.as_ref().map(|s| s.aliases.as_slice()).unwrap_or(&[]);
    if aliases.is_empty() {
        return None;
    }
    let expanded = expand_command_alias(command, aliases);
    if expanded == command {
        return None;
    }
    let rd = segment::readings(&expanded, shell);
    let texts = restrict::texts(&expanded, &rd, shell);
    texts.first_hit(patterns).map(|(rule, segment)| (rule.to_string(), segment.map(|s| s.to_string())))
}

/// 把命令的首詞（命名）替換為對應別名的展開值。
fn expand_command_alias(command: &str, aliases: &[(String, String)]) -> String {
    let (name, rest) = match command.find(char::is_whitespace) {
        Some(i) => (&command[..i], &command[i..]),
        None => (command, ""),
    };
    let name = name.trim_matches(|c| c == '\'' || c == '"');
    if let Some((_, value)) = aliases.iter().find(|(n, _)| n == name) {
        format!("{value}{rest}")
    } else {
        command.to_string()
    }
}

#[cfg(test)]
mod tests;
