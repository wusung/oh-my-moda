//! 技能內文的內嵌命令（REQ-302 FR-302-01、02）：行內 `` !`命令` `` 與 ` ```! ` 區塊。
//!
//! 先在原文中找出命令，再代入參數與變數。參數值、變數值與命令的輸出都不再掃描，
//! 所以只有技能檔裡寫的命令會執行。這裡只切分與組回內文；權限判定與執行在 `loop_::skill_shell`。

use super::arguments::{Expander, Names};
use super::messages;
use crate::skill_catalog::SkillEntry;
use oh_my_moda_config::permission_rules::{check_rule_in, RuleList};

/// 一個內嵌命令，已代入參數與變數。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShellCommand {
    /// 含標記的寫法，用於錯誤訊息。
    pub pattern: String,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Text(String),
    Command(ShellCommand),
}

/// 送給模型的全文；命令的位置還沒有填入輸出。
pub(crate) struct Launch(Vec<Part>);

impl Launch {
    pub(crate) fn new(skill: &SkillEntry, args: &str) -> Self {
        let names = Names { arguments: &skill.arguments, variables: &skill.variables };
        let mut expander = Expander::new(args, names);
        let mut parts = vec![Part::Text(messages::skill_content(&skill.dir, ""))];
        for piece in split(&skill.body) {
            parts.push(match piece {
                Piece::Text(text) => Part::Text(expander.expand(text)),
                Piece::Inline(text) => {
                    let command = expander.expand(text);
                    Part::Command(ShellCommand { pattern: format!("!`{command}`"), command })
                }
                Piece::Block(text) => {
                    let command = expander.expand(text.trim_end()).replace("\r\n", "\n");
                    Part::Command(ShellCommand { pattern: format!("```!\n{command}\n```"), command })
                }
            });
        }
        parts.extend(expander.unused_arguments().map(Part::Text));
        Self(parts)
    }

    pub(crate) fn commands(&self) -> Vec<&ShellCommand> {
        self.0.iter().filter_map(|p| if let Part::Command(c) = p { Some(c) } else { None }).collect()
    }

    /// 每個命令依序換成 `output` 的回傳值。
    pub(crate) fn fill(&self, mut output: impl FnMut(&ShellCommand) -> String) -> String {
        let text = |part: &Part| match part {
            Part::Text(text) => text.clone(),
            Part::Command(command) => output(command),
        };
        self.0.iter().map(text).collect()
    }

    /// 命令保留原文。
    pub(crate) fn literal(&self) -> String {
        self.fill(|command| command.pattern.clone())
    }
}

/// 技能 `allowed-tools` 中有效的規則，已代入變數（FR-302-04、08）。
pub(crate) fn allow_rules(skill: &SkillEntry) -> Vec<String> {
    let rules = skill.allowed_tools.iter().filter_map(|rule| with_variables(rule, &skill.variables));
    rules.filter(|rule| check_rule_in(rule, RuleList::Allow).is_ok()).collect()
}

/// 值含有在規則中有意義的字元時不採用整條規則：目錄名稱裡的 `*` 會讓規則放行別的命令。
fn with_variables(rule: &str, variables: &[(&'static str, String)]) -> Option<String> {
    let mut out = rule.to_string();
    for (name, value) in variables {
        let token = format!("${{{name}}}");
        if out.contains(&token) {
            if value.contains(['*', '?', '[', '(', ')', '\\', '$']) {
                return None;
            }
            out = out.replace(&token, value);
        }
    }
    Some(out)
}

#[derive(Debug, PartialEq, Eq)]
enum Piece<'a> {
    Text(&'a str),
    Inline(&'a str),
    Block(&'a str),
}

/// 切分技能原文；不符合語法的寫法留在文字中。
fn split(body: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let (mut text, mut line) = (0, 0); // 尚未輸出的文字、目前這一行的起點
    while line < body.len() {
        let end = line_end(body, line);
        if body[line..end].trim() == "```!"
            && let Some((close, after)) = closing_fence(body, end)
        {
            out.extend([Piece::Text(&body[text..line]), Piece::Block(&body[end..close])]);
            (text, line) = (after, after);
            continue;
        }
        let mut at = line;
        while let Some(bang) = body[at..end].find("!`").map(|i| at + i) {
            let start = bang + 2;
            let allowed = body[line..bang].chars().next_back().is_none_or(char::is_whitespace);
            let len = body[start..end].find('`').filter(|n| allowed && !body[start..start + n].trim().is_empty());
            at = start;
            if let Some(len) = len {
                out.extend([Piece::Text(&body[text..bang]), Piece::Inline(&body[start..start + len])]);
                (text, at) = (start + len + 1, start + len + 1);
            }
        }
        line = end;
    }
    out.push(Piece::Text(&body[text..]));
    out.retain(|piece| *piece != Piece::Text(""));
    out
}

/// 從 `from` 開始的一行的結尾（含換行）。
fn line_end(body: &str, from: usize) -> usize {
    body[from..].find('\n').map_or(body.len(), |i| from + i + 1)
}

/// 結束圍欄的（行首, 圍欄之後）；沒有結束圍欄或區塊是空的時為 `None`。圍欄後的換行留給後面的文字。
fn closing_fence(body: &str, from: usize) -> Option<(usize, usize)> {
    let mut line = from;
    while line < body.len() {
        let end = line_end(body, line);
        if body[line..end].trim() == "```" {
            let after = line + body[line..end].trim_end().len();
            return (!body[from..line].trim().is_empty()).then_some((line, after));
        }
        line = end;
    }
    None
}

#[cfg(test)]
mod tests;
