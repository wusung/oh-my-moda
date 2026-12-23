//! 把 Bash 命令拆成各段簡單命令、子 shell 與重新導向（D-135）。
//!
//! 用途是「找出會執行的命令」，不是判斷能否放行：看不懂的部分以 [`UNKNOWN`] 表示，由呼叫端
//! 從嚴處理。單一簡單命令能否自動放行仍以 `bash_words::split_words` 判斷。
//! `accepted_programs::command_programs` 不理會引號、子 shell 與 heredoc，不能用在這裡。

mod expansion;
mod word;

pub use expansion::{Form, Source};
pub use word::{Ch, ShellWord, UNKNOWN};

/// 命令之間的連接方式。`;`、換行、`;;` 都是 `Seq`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Seq,
    Background,
    And,
    Or,
    Pipe,
}

/// 一個簡單命令；開頭的保留字（`if`、`then`、`{`…）已去掉。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Simple {
    pub words: Vec<ShellWord>,
    /// 會寫入的重新導向目標。
    pub writes: Vec<ShellWord>,
    /// 命令替換、行程替換與 heredoc 內的命令；在本命令之前執行。
    pub subs: Vec<Vec<Item>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Command(Simple),
    /// `( … )`：目錄變更不影響後面。
    Group(Vec<Item>),
    Op(Op),
    /// `if`、`while`、`for`、`case` 開始：之後的命令不一定執行。
    Open,
    /// 換到另一個分支（`else`、`elif`、`case` 的下一個樣式）。
    Branch,
    /// `fi`、`done`、`esac`。
    Close,
    /// 函式定義：之後的內容何時執行無法確定。
    Function,
}

/// 命令語法不完整或無法解析。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Broken;

/// 巢狀上限；超過視為無法解析。
const MAX_NEST: usize = 40;

/// 解析整個命令。回傳已解析的部分；`Err` 時後面還有看不懂的內容。
pub fn parse(command: &str) -> (Vec<Item>, Result<(), Broken>) {
    let mut items = Vec::new();
    let result = Parser::new(command, 0).script(&mut items, false);
    (items, result)
}

struct Heredoc {
    end: String,
    quoted: bool,
    strip_tabs: bool,
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    nest: usize,
    heredocs: Vec<Heredoc>,
}

impl Parser {
    fn new(text: &str, nest: usize) -> Self {
        Self { chars: text.chars().collect(), pos: 0, nest, heredocs: Vec::new() }
    }

    fn at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn eat(&mut self, text: &str) -> bool {
        let found = text.chars().enumerate().all(|(i, c)| self.at(i) == Some(c));
        if found {
            self.pos += text.chars().count();
        }
        found
    }

    fn skip_blanks(&mut self) {
        while matches!(self.at(0), Some(' ' | '\t')) || (self.at(0) == Some('\\') && self.at(1) == Some('\n')) {
            self.pos += if self.at(0) == Some('\\') { 2 } else { 1 };
        }
    }

    /// 解析到結尾；`nested` 時到對應的 `)`。
    fn script(&mut self, out: &mut Vec<Item>, nested: bool) -> Result<(), Broken> {
        let (mut cmd, mut cases) = (Simple::default(), 0usize);
        loop {
            self.skip_blanks();
            let Some(c) = self.at(0) else {
                finish(out, &mut cmd, &mut cases);
                return if nested || !self.heredocs.is_empty() { Err(Broken) } else { Ok(()) };
            };
            match c {
                '#' => {
                    while self.at(0).is_some_and(|c| c != '\n') {
                        self.pos += 1;
                    }
                }
                '\n' => {
                    self.pos += 1;
                    let continues = cmd == Simple::default() && matches!(out.last(), Some(Item::Op(Op::And | Op::Or | Op::Pipe)));
                    finish(out, &mut cmd, &mut cases);
                    self.heredoc_bodies(out)?;
                    if !continues {
                        out.push(Item::Op(Op::Seq));
                    }
                }
                ')' => {
                    self.pos += 1;
                    finish(out, &mut cmd, &mut cases);
                    if cases > 0 {
                        out.push(Item::Branch);
                    } else if nested {
                        return Ok(());
                    } else {
                        out.push(Item::Op(Op::Seq));
                    }
                }
                '(' => self.paren(out, &mut cmd, &mut cases)?,
                ';' | '|' => self.operator(out, &mut cmd, &mut cases),
                '&' if self.at(1) != Some('>') => self.operator(out, &mut cmd, &mut cases),
                '&' | '<' | '>' if self.at(1) != Some('(') => {
                    let done = self.redirect(&mut cmd);
                    self.keep(out, &mut cmd, &mut cases, done)?;
                }
                _ => {
                    let word = self.word(&mut cmd.subs);
                    let word = self.keep(out, &mut cmd, &mut cases, word)?;
                    // `2>x`、`{fd}>x` 的開頭是檔案描述子，不是引數
                    if !(matches!(self.at(0), Some('<' | '>')) && word.is_fd()) {
                        cmd.words.push(word);
                    }
                }
            }
        }
    }

    /// 出錯時先把已解析的命令留下來。
    fn keep<T>(&self, out: &mut Vec<Item>, cmd: &mut Simple, cases: &mut usize, r: Result<T, Broken>) -> Result<T, Broken> {
        if r.is_err() {
            finish(out, cmd, cases);
        }
        r
    }

    fn operator(&mut self, out: &mut Vec<Item>, cmd: &mut Simple, cases: &mut usize) {
        finish(out, cmd, cases);
        let op = [("&&", Op::And), ("||", Op::Or), ("|&", Op::Pipe), ("|", Op::Pipe), (";;&", Op::Seq), (";&", Op::Seq), (";", Op::Seq), ("&", Op::Background)]
            .into_iter()
            .find(|(text, _)| self.eat(text));
        out.extend(op.map(|(_, op)| Item::Op(op)));
    }

    fn paren(&mut self, out: &mut Vec<Item>, cmd: &mut Simple, cases: &mut usize) -> Result<(), Broken> {
        self.pos += 1;
        self.skip_blanks();
        if !cmd.words.is_empty() && self.eat(")") {
            *cmd = Simple::default();
            out.push(Item::Function);
            return Ok(());
        }
        finish(out, cmd, cases);
        let mut inner = Vec::new();
        let done = self.nested(&mut inner);
        out.push(Item::Group(inner));
        done
    }

    /// 解析到對應的 `)`（開頭的括號已讀過）。
    fn nested(&mut self, inner: &mut Vec<Item>) -> Result<(), Broken> {
        self.nest += 1;
        if self.nest > MAX_NEST {
            return Err(Broken);
        }
        self.script(inner, true)?;
        self.nest -= 1;
        Ok(())
    }

    fn redirect(&mut self, cmd: &mut Simple) -> Result<(), Broken> {
        const OPERATORS: [&str; 12] = ["&>>", "&>", "<<<", "<<-", "<<", "<>", "<&", "<", ">>", ">|", ">&", ">"];
        let op = OPERATORS.into_iter().find(|op| self.eat(op)).ok_or(Broken)?;
        self.skip_blanks();
        let start = self.pos;
        let target = self.word(&mut cmd.subs)?;
        if self.pos == start {
            return Err(Broken);
        }
        match op {
            "<<" | "<<-" => {
                let quoted = target.0.iter().any(|c| !c.bare);
                self.heredocs.push(Heredoc { end: target.text(), quoted, strip_tabs: op == "<<-" });
            }
            // `2>&1`、`>&-` 只複製或關閉檔案描述子
            ">&" if target.text().trim_end_matches('-').chars().all(|c| c.is_ascii_digit()) => {}
            "&>>" | "&>" | "<>" | ">>" | ">|" | ">&" | ">" => cmd.writes.push(target),
            _ => {}
        }
        Ok(())
    }

    /// 換行之後略過 heredoc 內文；分隔字沒有引號時，內文中的命令替換仍會執行。
    fn heredoc_bodies(&mut self, out: &mut Vec<Item>) -> Result<(), Broken> {
        for doc in std::mem::take(&mut self.heredocs) {
            let mut body = String::new();
            loop {
                if self.at(0).is_none() {
                    return Err(Broken);
                }
                let rest = &self.chars[self.pos..];
                let len = rest.iter().position(|c| *c == '\n').unwrap_or(rest.len());
                let line: String = rest[..len].iter().collect();
                self.pos += (len + 1).min(rest.len());
                let shown = if doc.strip_tabs { line.trim_start_matches('\t') } else { &line };
                if shown == doc.end {
                    break;
                }
                body.push_str(&line);
                body.push('\n');
            }
            if !doc.quoted {
                let mut cmd = Simple::default();
                let done = Parser::new(&body, self.nest).expansions(&mut cmd.subs);
                out.push(Item::Command(cmd));
                done?;
            }
        }
        Ok(())
    }
}

/// 結束目前的簡單命令：處理開頭的保留字後放進 `out`。
fn finish(out: &mut Vec<Item>, cmd: &mut Simple, cases: &mut usize) {
    let mut cmd = std::mem::take(cmd);
    while let Some(first) = cmd.words.first() {
        let keyword = if first.0.iter().all(|c| c.bare) { first.text() } else { String::new() };
        match keyword.as_str() {
            "if" | "while" | "until" => out.push(Item::Open),
            "for" | "select" | "case" => {
                out.push(Item::Open);
                *cases += usize::from(keyword == "case");
                cmd.words.clear();
                break;
            }
            "else" | "elif" => out.push(Item::Branch),
            "fi" | "done" | "esac" => {
                out.push(Item::Close);
                *cases = cases.saturating_sub(usize::from(keyword == "esac"));
            }
            "function" => {
                out.push(Item::Function);
                cmd.words.drain(..2.min(cmd.words.len()));
                continue;
            }
            "then" | "do" | "!" | "{" | "}" | "coproc" => {}
            _ => break,
        }
        cmd.words.remove(0);
    }
    if cmd != Simple::default() {
        out.push(Item::Command(cmd));
    }
}

#[cfg(test)]
mod tests;
