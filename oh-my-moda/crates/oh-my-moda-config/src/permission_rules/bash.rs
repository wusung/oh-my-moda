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
use std::collections::HashSet;

use super::{check_rule, is_open_allow, param, parse_rule_parts, pattern_matches, RuleDecision, RuleList};
use crate::bash_script::{Item, ShellKind, Simple};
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
    // FR-320-12：單一遍歷每個簡單命令。別名展開後命中 deny → Deny；函式呼叫或
    // 無法正確解析/展開 → Ask（deny 看不到函式內容，eval 目標可能用到別名或函式）。
    if shell_is_bash {
        if let Some(verdict) = alias_function_traverse(&deny, &ask, command, shell) {
            return match verdict {
                AliasFuncVerdict::Deny(rule, seg) => done(RuleDecision::Deny(rule), seg.as_ref().map(|s| format!("命中的部分：「{}」", short(s)))),
                AliasFuncVerdict::Ask(rule, note) => done(RuleDecision::Ask(rule), note),
            };
        }
    }
    if let Some((rule, segment)) = texts.first_hit(&ask) {
        return done(RuleDecision::Ask(rule.to_string()), segment.map(|s| format!("命中的部分：「{}」", short(s))));
    }
    // FR-320-12：ask 另比對每個簡單命令別名展開後的命令名。
    if shell_is_bash {
        if let Some((rule, segment)) = alias_expanded_hits(&ask, command, shell) {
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
        // FR-320-12：Bash 命令無適用規則時回 Unmatched，由 deny_instead_of_prompting
        // 與各模式的 decide_unmatched 統一處理；不得以變更預設判定的方式擋別名／函式。
        // 別名展開後命中 deny/ask 已在上面的 traverse 處理；此處不再因別名或函式本身
        // 改變預設判定。
        return done(RuleDecision::Unmatched, None);
    }
    match allow::permits(command, shell, readings(), &allow, place) {
        Ok(rule) => done(RuleDecision::Allow(rule.to_string()), None),
        Err(reason) => done(RuleDecision::Unmatched, Some(reason)),
    }
}

/// 單一遍歷結果。
#[derive(Clone, Debug)]
enum AliasFuncVerdict {
    /// 別名展開後命中 deny 規則。
    Deny(String, Option<String>),
    /// 函式呼叫、無法解析或無法正確展開，改為詢問。
    Ask(String, Option<String>),
}

/// FR-320-12：單一遍歷命令中的每個簡單命令（沿用 `segment::readings`，含群組、子 shell、
/// `$()`，略過指派前綴與引號包圍）。
/// - 函式呼叫 → Ask（deny 看不到函式內容，即使有 allow 也詢問）
/// - 別名展開後命中 deny → Deny
/// - `eval` 且其引數可能用到別名或函式 → Ask
/// - 無法解析或無法正確展開（尾端空白別名、`'\''` 引號、多行別名）且有 scoped 規則 → Ask
fn alias_function_traverse(
    deny: &[Pattern<'_>],
    ask: &[Pattern<'_>],
    command: &str,
    shell: ShellKind,
) -> Option<AliasFuncVerdict> {
    let snapshot = bashrc_snapshot(current());
    let aliases = snapshot.as_ref().map(|s| s.aliases()).unwrap_or(&[]);
    let functions = snapshot.as_ref().map(|s| s.functions()).unwrap_or(&[]);
    if aliases.is_empty() && functions.is_empty() {
        return None;
    }
    // 有帶範圍的 deny/ask 規則時，無法解析或無法展開才往嚴的方向（Ask）。
    let scoped_ask = ask.iter().find(|p| p.text.is_some()).map(|p| p.rule.to_string());
    let scoped_deny = deny.iter().find(|p| p.text.is_some()).map(|p| p.rule.to_string());
    let scoped = scoped_ask.as_ref().or(scoped_deny.as_ref());
    for reading in segment::readings(command, ShellKind::Bash) {
        if reading.parsed.is_err() {
            if let Some(rule) = scoped {
                return Some(AliasFuncVerdict::Ask(rule.clone(), Some("無法解析這個命令，不能確認是否命中規則；請檢查引號、括號是否成對".to_string())));
            }
            continue;
        }
        if let Some(v) = check_items(&reading.items, aliases, functions, deny, shell, &scoped_ask, &scoped_deny) {
            return Some(v);
        }
    }
    None
}

/// 遞迴檢查 `Item` 陣列，回傳第一個 AliasFuncVerdict。
fn check_items(
    items: &[Item],
    aliases: &[(String, String)],
    functions: &[String],
    deny: &[Pattern<'_>],
    shell: ShellKind,
    scoped_ask: &Option<String>,
    scoped_deny: &Option<String>,
) -> Option<AliasFuncVerdict> {
    for item in items {
        match item {
            Item::Command(cmd) => {
                if let Some(v) = check_command(cmd, aliases, functions, deny, shell, scoped_ask, scoped_deny) {
                    return Some(v);
                }
                for sub in &cmd.subs {
                    if let Some(v) = check_items(sub, aliases, functions, deny, shell, scoped_ask, scoped_deny) {
                        return Some(v);
                    }
                }
            }
            Item::Group(inner) => {
                if let Some(v) = check_items(inner, aliases, functions, deny, shell, scoped_ask, scoped_deny) {
                    return Some(v);
                }
            }
            Item::Coproc | Item::Function | Item::Op(_) | Item::Open | Item::Brace
            | Item::Branch | Item::Close => {}
        }
    }
    None
}

/// 檢查單一簡單命令。
fn check_command(
    cmd: &Simple,
    aliases: &[(String, String)],
    functions: &[String],
    deny: &[Pattern<'_>],
    shell: ShellKind,
    scoped_ask: &Option<String>,
    scoped_deny: &Option<String>,
) -> Option<AliasFuncVerdict> {
    let Some(first) = cmd.written.words.first() else { return None };
    let name = first.plain.trim_matches(|c| c == '\'' || c == '"');
    if name.is_empty() || name.contains([' ', '\t']) {
        return None;
    }
    // 函式呼叫：deny 看不到函式內容，但只有在有 scoped deny/ask 規則時才改為詢問。
    // 沒有 scoped 規則時不得自行改變預設判定（交給正常的 allow/Unmatched 流程），否則
    // `allow: ["Bash"]` 時函式會被誤判為 ask 並被非互動預設拒絕（AC-320-15）。
    if functions.iter().any(|n| n == name) {
        if scoped_ask.is_none() && scoped_deny.is_none() {
            return None;
        }
        let rule = scoped_ask.as_deref().or(scoped_deny.as_deref()).unwrap_or("Bash");
        return Some(AliasFuncVerdict::Ask(rule.to_string(), Some(format!("函式呼叫 `{name}` 的內容無法靜態比對，一律詢問"))));
    }
    // 別名：展開後比對 deny；展開後若仍是別名（鏈未解開）或無法展開，且有 scoped 規則 → Ask。
    let expanded = expand_alias_chain(name, aliases);
    if expanded != name {
        let rd = segment::readings(&expanded, shell);
        let texts = restrict::texts(&expanded, &rd, shell);
        if let Some((rule, segment)) = texts.first_hit(deny) {
            return Some(AliasFuncVerdict::Deny(rule.to_string(), segment.map(|s| s.to_string())));
        }
        // 單純別名照展開後命令判定：展開後未命中 deny，不自動 Ask（交給後續 ask/allow 處理）。
        return None;
    }
    // 不是別名也不是函式：普通命名，不在此處處理。
    None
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

/// FR-320-12：將命令中每個簡單命令的命令名（若為別名）都展開後，再比對 restrict 規則。
/// 無法解析或展開後語法不明確時，由 `texts.unclear` 往嚴的方向處理（呼叫端改為詢問）。
fn alias_expanded_hits(patterns: &[Pattern<'_>], command: &str, shell: ShellKind) -> Option<(String, Option<String>)> {
    let snapshot = bashrc_snapshot(current());
    let aliases = snapshot.as_ref().map(|s| s.aliases()).unwrap_or(&[]);
    if aliases.is_empty() {
        return None;
    }
    for cand in alias_expanded_candidates(command, aliases) {
        let rd = segment::readings(&cand, shell);
        let texts = restrict::texts(&cand, &rd, shell);
        if let Some((rule, segment)) = texts.first_hit(patterns) {
            return Some((rule.to_string(), segment.map(|s| s.to_string())));
        }
    }
    None
}

/// 產生以每個簡單命令別名展開後取代命令名的候選命令文字（支援別名鏈，有上限）。
fn alias_expanded_candidates(command: &str, aliases: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for reading in segment::readings(command, ShellKind::Bash) {
        for item in &reading.items {
            if let Item::Command(cmd) = item {
                let Some(first) = cmd.written.words.first() else { continue };
                let name = first.plain.trim_matches(|c| c == '\'' || c == '"');
                let expanded = expand_alias_chain(name, aliases);
                if expanded == name {
                    continue;
                }
                let rest = segment::text_from(cmd, 1);
                out.push(if rest.is_empty() { expanded } else { format!("{expanded} {rest}") });
            }
        }
    }
    out
}

/// 將命令名沿別名鏈展開（最多 10 層，避免迴圈；別名值以空白結尾時，繼續展開下一詞）。
fn expand_alias_chain(name: &str, aliases: &[(String, String)]) -> String {
    let mut cur = name.to_string();
    let mut seen = HashSet::new();
    for _ in 0..10 {
        let first = cur.split_whitespace().next().unwrap_or("");
        let n = first.trim_matches(|c| c == '\'' || c == '"');
        let Some((_, value)) = aliases.iter().find(|(a, _)| a == n) else { break };
        if !seen.insert(n.to_string()) {
            break;
        }
        let rest = cur[first.len()..].trim_start();
        cur = if value.ends_with(' ') {
            format!("{value}{rest}")
        } else if rest.is_empty() {
            value.clone()
        } else {
            format!("{} {}", value.trim_end(), rest)
        };
    }
    cur
}

/// 命令中的任一簡單命令名稱是否為別名或函式。
/// 遍歷 `;` `&&` `|` 換行、群組與子 shell（沿用 `segment::readings`），略過指派前綴與引號包圍；
/// 無法解析時視為 `true`，由呼叫端改為詢問。不只看第一個詞，避免 `true; 別名` 這類繞過。
pub(crate) fn command_uses_alias_or_function(command: &str) -> bool {
    command_uses_alias_or_function_inner(command)
}

fn command_uses_alias_or_function_inner(command: &str) -> bool {
    let shell = current();
    let Some(snapshot) = bashrc_snapshot(shell) else {
        return false;
    };
    let (aliases, functions) = (snapshot.aliases(), snapshot.functions());
    for reading in segment::readings(command, ShellKind::Bash) {
        if reading.parsed.is_err() {
            return true;
        }
        if collect_alias_or_function(&reading.items, aliases, functions) {
            return true;
        }
    }
    false
}

/// 遞迴走訪 `Item`，標記任何簡單命令的命名為別名或函式。
fn collect_alias_or_function(
    items: &[Item],
    aliases: &[(String, String)],
    functions: &[String],
) -> bool {
    for item in items {
        match item {
            Item::Command(cmd) => {
                if let Some(first) = cmd.written.words.first() {
                    let name = first.plain.trim_matches(|c| c == '\'' || c == '"');
                    if aliases.iter().any(|(n, _)| n == name) || functions.iter().any(|n| n == name) {
                        return true;
                    }
                }
                for sub in &cmd.subs {
                    if collect_alias_or_function(sub, aliases, functions) {
                        return true;
                    }
                }
            }
            Item::Group(inner) => {
                if collect_alias_or_function(inner, aliases, functions) {
                    return true;
                }
            }
            Item::Coproc | Item::Function | Item::Op(_) | Item::Open | Item::Brace
            | Item::Branch | Item::Close => {}
        }
    }
    false
}

#[cfg(test)]
mod tests;
