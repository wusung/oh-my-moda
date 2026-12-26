//! `[[ … ]]`（D-225，REQ-320 FR-320-09）：其中的 `&&`、`||`、`( )`、`<`、`>` 是運算子，不是命令分隔。
//!
//! 依 bash 的文法解析，不符合時回 [`Broken`]：寧可當成看不懂，也不能把真正會執行的命令當成運算元。

use super::word::Mode;
use super::{keyword, Broken, Dialect, Heading, Parser, Redirect, ShellWord, Simple, Token, MAX_NEST};

const UNARY: &str = "abcdefghknoprstuvwxzGLNORS";
const BINARY: [&str; 13] = ["=", "==", "!=", "=~", "-nt", "-ot", "-ef", "-eq", "-ne", "-lt", "-le", "-gt", "-ge"];
/// 後面可以接 `[[` 的保留字。
const BEFORE: [&str; 11] = ["if", "while", "until", "then", "do", "else", "elif", "!", "{", "time", "coproc"];

fn is_unary(raw: &str) -> bool {
    raw.strip_prefix('-').is_some_and(|op| op.len() == 1 && UNARY.contains(op))
}

/// `[[` 之前的字詞是否都是保留字；`A=1 [[`、`>f [[` 的 `[[` 是一般命令名稱。
fn expects_command(words: &[ShellWord], redirects: &[Redirect]) -> bool {
    let names: Vec<String> = words.iter().map(keyword).collect();
    // `for x do …`：省略 `in`
    let looped = matches!(names.first().map(String::as_str), Some("for" | "select")) && names.get(2).is_some_and(|w| w == "do");
    let rest = if looped { &names[3..] } else { &names[..] };
    // `time [-p] [--]`：次序或次數不同時，`-p` 是一般命令
    let before = |i: usize, n: usize| i.checked_sub(n).map_or("", |at| rest[at].as_str());
    let option = |i: usize| match rest[i].as_str() {
        "-p" => before(i, 1) == "time",
        "--" => before(i, 1) == "time" || (before(i, 1) == "-p" && before(i, 2) == "time"),
        _ => false,
    };
    redirects.is_empty() && (0..rest.len()).all(|i| BEFORE.contains(&rest[i].as_str()) || option(i))
}

impl Parser {
    /// 目前位置是否為測試式的開頭。
    pub(super) fn at_condition(&self, cmd: &Simple) -> bool {
        self.dialect == Dialect::Bash
            && (self.at(0), self.at(1)) == (Some('['), Some('['))
            && matches!(self.at(2), Some(' ' | '\t' | '\n' | '(' | ')' | '<' | '>' | ';' | '&' | '|'))
            && expects_command(&cmd.words, &cmd.written.redirects)
    }

    /// 解析整個測試式，運算子也逐一放進 `cmd` 的字詞。
    pub(super) fn condition(&mut self, cmd: &mut Simple) -> Result<(), Broken> {
        cmd.written.heading = Some(Heading::Condition);
        self.symbol(cmd, "[[");
        self.any_of(cmd)?;
        let (word, token) = self.word(&mut cmd.subs)?;
        let closed = token.raw == "]]";
        cmd.words.push(word);
        cmd.written.words.push(token);
        if closed { Ok(()) } else { Err(Broken) }
    }

    fn symbol(&mut self, cmd: &mut Simple, text: &str) {
        self.pos += text.len();
        cmd.words.push(ShellWord::literal(text));
        cmd.written.words.push(Token { raw: text.to_string(), plain: text.to_string(), expansions: Vec::new() });
    }

    /// 空白與換行；換行後若有等待中的 heredoc，內容的位置難以判斷，視為看不懂。
    fn blank_lines(&mut self) -> Result<(), Broken> {
        self.skip_blanks();
        while self.at(0) == Some('\n') {
            if !self.heredocs.is_empty() {
                return Err(Broken);
            }
            self.pos += 1;
            self.skip_blanks();
        }
        Ok(())
    }

    /// 以 `&&`、`||` 連接的各項。
    fn any_of(&mut self, cmd: &mut Simple) -> Result<(), Broken> {
        loop {
            self.term(cmd)?;
            self.blank_lines()?;
            match (self.at(0), self.at(1)) {
                (Some('&'), Some('&')) => self.symbol(cmd, "&&"),
                (Some('|'), Some('|')) => self.symbol(cmd, "||"),
                _ => return Ok(()),
            }
        }
    }

    fn term(&mut self, cmd: &mut Simple) -> Result<(), Broken> {
        loop {
            self.blank_lines()?;
            if self.at(0) == Some('(') {
                self.nest += 1;
                if self.nest > MAX_NEST {
                    return Err(Broken);
                }
                self.symbol(cmd, "(");
                self.any_of(cmd)?;
                if self.at(0) != Some(')') {
                    return Err(Broken);
                }
                self.symbol(cmd, ")");
                self.nest -= 1;
                return Ok(());
            }
            let first = self.operand(cmd, Mode::Plain)?;
            if first == "!" {
                continue;
            }
            self.skip_blanks();
            if is_unary(&first) {
                self.operand(cmd, Mode::Plain)?;
                return Ok(());
            }
            return match self.at(0) {
                Some(c @ ('<' | '>')) if self.at(1) != Some('(') => {
                    self.symbol(cmd, if c == '<' { "<" } else { ">" });
                    self.right_side(cmd, Mode::Plain)
                }
                Some(')') => Ok(()),
                Some('&') if self.at(1) == Some('&') => Ok(()),
                Some('|') if self.at(1) == Some('|') => Ok(()),
                Some(']') if self.at_end_mark() => Ok(()),
                _ => {
                    let op = self.operand(cmd, Mode::Plain)?;
                    let mode = match op.as_str() {
                        "=" | "==" | "!=" => Mode::Pattern,
                        "=~" => Mode::Regex,
                        _ if BINARY.contains(&op.as_str()) => Mode::Plain,
                        _ => return Err(Broken),
                    };
                    self.right_side(cmd, mode)
                }
            };
        }
    }

    fn right_side(&mut self, cmd: &mut Simple, mode: Mode) -> Result<(), Broken> {
        self.skip_blanks();
        self.operand(cmd, mode).map(|_| ())
    }

    fn at_end_mark(&self) -> bool {
        self.at(1) == Some(']') && matches!(self.at(2), None | Some(' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>'))
    }

    /// 一個字詞的原文；`]]`、註解或空的都不是運算元。
    fn operand(&mut self, cmd: &mut Simple, mode: Mode) -> Result<String, Broken> {
        let start = self.pos;
        if self.at(0) == Some('#') {
            return Err(Broken);
        }
        let (word, token) = self.word_as(&mut cmd.subs, mode)?;
        if self.pos == start || token.raw == "]]" {
            return Err(Broken);
        }
        let raw = token.raw.clone();
        cmd.words.push(word);
        cmd.written.words.push(token);
        Ok(raw)
    }
}

#[cfg(test)]
mod tests;
