//! 接受的語法（FR-304-03～05、07、08）：只有 dash 與 `bash --posix` 讀法相同的寫法。
//!
//! 結構取自 `bash_script`。它的用途是找出命令，看不懂的部分會略過，所以這裡再核對兩件事：
//! 原文的每個字元都有對應的解析結果，而且每個字詞以 `bash_words` 嚴格斷詞的結果相同。

use super::Checked;
use crate::bash_script::{self, Ch, Form, Item, Op, Redirect, ShellWord, Simple, Source as Origin, Token, UNKNOWN};
use crate::bash_words::{self, Quote};

/// 一個簡單命令；環境變數設定與重新導向已去掉。
#[derive(Debug, Default)]
pub(super) struct Stage {
    pub words: Vec<ShellWord>,
    /// `<` 讀取的檔案。
    pub inputs: Vec<ShellWord>,
    /// 標準輸入有任何重新導向，包含 `/dev/null` 與 here-document；此時不會讀到管線。
    pub stdin_redirected: bool,
}

impl Stage {
    /// 最後一個可能是 `cd` 的名稱：略過 `command`。
    pub fn name(&self) -> String {
        self.words.iter().map(ShellWord::text).find(|w| w != "command").unwrap_or_default()
    }
}

/// 一條管線與前面命令的關係。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Join {
    /// 開頭，或接在 `;`、換行之後。
    Always,
    /// 接在 `&&`、`||` 之後，不一定執行。
    Maybe,
}

#[derive(Debug)]
pub(super) struct Pipeline {
    pub join: Join,
    pub stages: Vec<Stage>,
}

/// 把命令拆成各條管線。`home` 是 `$HOME` 與 `~` 的值；無法使用時為 `None`。
pub(super) fn pipelines(command: &str, home: Option<&str>) -> Checked<Vec<Pipeline>> {
    if command.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        return Err("control character".to_string());
    }
    let (items, parsed) = bash_script::parse(command);
    if parsed.is_err() {
        return Err("cannot be parsed".to_string());
    }
    let mut source = Source { rest: command, heredocs: Vec::new() };
    let mut out: Vec<Pipeline> = Vec::new();
    let mut last: Option<Op> = None; // 前一個運算子；`None` 表示前一項是命令
    let mut join = Some(Join::Always); // 下一個命令開始新管線的方式；`None` 表示接在 `|` 之後
    let mut started = false;
    for item in &items {
        match item {
            Item::Command(cmd) => {
                if started && last.is_none() {
                    return Err("unexpected structure".to_string());
                }
                if matches!(last, Some(Op::And | Op::Or | Op::Pipe)) {
                    source.newlines()?;
                }
                let stage = source.command(cmd, home)?;
                match (join.take(), out.last_mut()) {
                    (None, Some(pipeline)) => pipeline.stages.push(stage),
                    (join, _) => out.push(Pipeline { join: join.unwrap_or(Join::Always), stages: vec![stage] }),
                }
                (started, last) = (true, None);
            }
            Item::Op(op) => {
                let after_command = started && last.is_none();
                source.operator(*op, after_command)?;
                if !after_command && matches!(last, Some(Op::And | Op::Or | Op::Pipe)) {
                    return Err("operator without a command".to_string());
                }
                join = match op {
                    Op::Seq => Some(Join::Always),
                    Op::And | Op::Or => Some(Join::Maybe),
                    Op::Pipe => None,
                    Op::Background => return Err("background command".to_string()),
                };
                (started, last) = (true, Some(*op));
            }
            _ => return Err("compound command".to_string()),
        }
    }
    source.end()?;
    if out.is_empty() || matches!(last, Some(Op::And | Op::Or | Op::Pipe)) {
        return Err("incomplete command".to_string());
    }
    Ok(out)
}

/// 尚未核對的原文。
struct Source<'a> {
    rest: &'a str,
    /// 下一個換行之後要略過的 here-document 結尾。
    heredocs: Vec<String>,
}

impl Source<'_> {
    fn eat(&mut self, text: &str) -> Checked {
        self.rest = self.rest.strip_prefix(text).filter(|_| !text.is_empty()).ok_or("unsupported syntax")?;
        Ok(())
    }

    /// 空白與註解。
    fn blanks(&mut self) -> Checked {
        self.rest = self.rest.trim_start_matches([' ', '\t']);
        if self.rest.starts_with('#') {
            let end = self.rest.find('\n').unwrap_or(self.rest.len());
            if self.rest[..end].ends_with('\\') {
                return Err("comment ending with a backslash".to_string());
            }
            self.rest = &self.rest[end..];
        }
        Ok(())
    }

    /// 一個換行，以及接在後面的 here-document 內文。
    fn newline(&mut self) -> Checked {
        self.eat("\n")?;
        for end in std::mem::take(&mut self.heredocs) {
            loop {
                let (line, rest) = self.rest.split_once('\n').unwrap_or((self.rest, ""));
                if self.rest.is_empty() {
                    return Err("unfinished here-document".to_string());
                }
                self.rest = rest;
                if line == end {
                    break;
                }
            }
        }
        Ok(())
    }

    /// 運算子之後、下一個命令之前的換行。
    fn newlines(&mut self) -> Checked {
        self.blanks()?;
        while self.rest.starts_with('\n') {
            self.newline()?;
            self.blanks()?;
        }
        Ok(())
    }

    fn operator(&mut self, op: Op, after_command: bool) -> Checked {
        self.blanks()?;
        match op {
            Op::Seq if self.rest.starts_with('\n') => self.newline(),
            _ if !after_command => Err("operator without a command".to_string()),
            Op::Seq => self.eat(";"),
            Op::And => self.eat("&&"),
            Op::Or => self.eat("||"),
            Op::Pipe => self.eat("|"),
            Op::Background => Err("background command".to_string()),
        }
    }

    fn end(&mut self) -> Checked {
        self.blanks()?;
        if self.rest.is_empty() && self.heredocs.is_empty() { Ok(()) } else { Err("unsupported syntax".to_string()) }
    }

    fn command(&mut self, cmd: &Simple, home: Option<&str>) -> Checked<Stage> {
        let written = &cmd.written;
        if written.heading.is_some() || !cmd.subs.is_empty() || written.words.len() != cmd.words.len() {
            return Err("command substitution or compound command".to_string());
        }
        let mut stage = Stage::default();
        let mut redirects = written.redirects.iter().peekable();
        let mut reads = cmd.reads.iter();
        for i in 0..=cmd.words.len() {
            while let Some(redirect) = redirects.next_if(|r| r.at <= i) {
                self.blanks()?;
                self.eat(&redirect.raw)?;
                stage.stdin_redirected |= redirect.op.starts_with('<');
                stage.inputs.extend(self.redirect(redirect, &mut reads, home)?);
            }
            let (Some(token), Some(word)) = (written.words.get(i), cmd.words.get(i)) else { continue };
            self.blanks()?;
            self.eat(&token.raw)?;
            if !(stage.words.is_empty() && is_harmless_variable(&token.raw)) {
                stage.words.push(plain_word(token, word, home)?);
            }
        }
        if stage.words.is_empty() { Err("no command name".to_string()) } else { Ok(stage) }
    }

    /// 核對一個重新導向；`< 檔案` 時回傳該檔案。
    fn redirect<'w>(&mut self, r: &Redirect, reads: &mut impl Iterator<Item = &'w ShellWord>, home: Option<&str>) -> Checked<Option<ShellWord>> {
        let gap = r.raw.strip_prefix(&format!("{}{}", r.fd, r.op)).and_then(|rest| rest.strip_suffix(&r.target.raw));
        if !gap.is_some_and(|gap| gap.chars().all(|c| matches!(c, ' ' | '\t'))) {
            return Err("unsupported redirection".to_string());
        }
        let target = r.target.raw.as_str();
        match (r.op, r.fd.as_str()) {
            (">" | ">>", "" | "1" | "2") if target == "/dev/null" => Ok(None),
            (">&", "" | "1" | "2") if matches!(target, "1" | "2") => Ok(None),
            ("<", "" | "0") => {
                let word = reads.next().ok_or("unsupported redirection")?;
                let word = plain_word(&r.target, word, home)?;
                if word.is_wild() {
                    return Err("redirection with a wildcard".to_string());
                }
                Ok(Some(word).filter(|_| target != "/dev/null"))
            }
            ("<<", "" | "0") => {
                let quoted = |q: char| target.strip_prefix(q).and_then(|t| t.strip_suffix(q));
                let end = quoted('\'').or_else(|| quoted('"')).filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
                self.heredocs.push(end.ok_or("here-document without a quoted delimiter")?.to_string());
                Ok(None)
            }
            _ => Err(format!("redirection {}", r.raw)),
        }
    }
}

/// 命令前只接受 `LANG=…`、`NO_COLOR=…`，值必須是純文字（FR-304-07）。
fn is_harmless_variable(raw: &str) -> bool {
    let value = raw.strip_prefix("LANG=").or_else(|| raw.strip_prefix("NO_COLOR="));
    value.is_some_and(|v| v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '@' | '-')))
}

/// 去掉引號、展開 `$HOME` 與開頭的 `~`；兩種斷詞的結果不同就拒絕。
fn plain_word(token: &Token, parsed: &ShellWord, home: Option<&str>) -> Checked<ShellWord> {
    let strict = bash_words::home_word(&token.raw, home.unwrap_or("\0")).map_err(|e| e.0.to_string())?;
    let strict: Vec<(char, bool)> =
        strict.segments.iter().flat_map(|s| s.text.chars().map(|c| (c, s.quote == Quote::None))).collect();
    // 留下來源，`builtins` 才分得出固定文字
    let from_home = |home: &str| -> Vec<Ch> {
        let source = Origin::Variable { name: "HOME".to_string(), form: Form::Plain };
        home.chars().map(|c| Ch { source: Some(source.clone()), ..Ch::new(c, false) }).collect()
    };
    let mut chars: Vec<Ch> = Vec::with_capacity(strict.len());
    for ch in &parsed.0 {
        match (ch.c, home) {
            (UNKNOWN, Some(home)) => chars.extend(from_home(home)),
            (UNKNOWN, None) => return Err("$HOME cannot be used".to_string()),
            (c, _) => chars.push(Ch::new(c, ch.bare)),
        }
    }
    if !chars.iter().map(|ch| (ch.c, ch.bare)).eq(strict) {
        return Err("ambiguous quoting".to_string());
    }
    if chars.iter().any(|ch| ch.bare && !ch.c.is_ascii() && ch.c.is_whitespace()) {
        return Err("unusual white space".to_string());
    }
    let tilde = |ch: &Ch| ch.c == '~' && ch.bare;
    if chars.windows(2).any(|w| matches!(w[0].c, '=' | ':') && tilde(&w[1])) {
        return Err("~ inside a word".to_string());
    }
    if chars.first().is_some_and(tilde) {
        if !chars.get(1).is_none_or(|ch| ch.c == '/' && ch.bare) {
            return Err("~ other than ~/".to_string());
        }
        chars.splice(..1, from_home(home.ok_or("~ cannot be used")?));
    }
    Ok(ShellWord(chars))
}
