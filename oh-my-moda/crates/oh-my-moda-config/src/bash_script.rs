//! 把 Bash 命令拆成各段簡單命令、子 shell 與重新導向（D-135）。
//!
//! 用途是「找出會執行的命令」，不是判斷能否放行：看不懂的部分以 [`UNKNOWN`] 表示，由呼叫端
//! 從嚴處理。單一簡單命令能否自動放行仍以 `bash_words::split_words` 判斷。
//! `accepted_programs::command_programs` 不理會引號、子 shell 與 heredoc，不能用在這裡。

mod ansi;
mod condition;
mod expansion;
mod invocation;
mod leading;
mod marks;
mod reading;
mod scan;
mod word;
mod written;

pub(crate) use ansi::ansi;
pub use expansion::{Form, Source};
pub use invocation::{invocation, is_shell, Invocation};
pub(crate) use marks::{is_mark, FIRST_MARK, LAST_MARK};
pub use reading::{readings, Dialect, Reading, ShellKind};
pub use scan::{first_commands, heredoc_bodies, scan, Scan};
pub use word::{Ch, ShellWord, UNKNOWN};
pub use written::{assignment, Heading, Redirect, Token, Written};

use leading::{Indexes, Lead};
use reading::Syntax;
use word::Mode;

/// 命令之間的連接方式。`;`、換行、`;;` 都是 `Seq`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    Seq,
    Background,
    And,
    Or,
    Pipe,
}

/// 一個簡單命令；開頭的保留字（`if`、`then`、`{`…）已去掉。
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Simple {
    pub words: Vec<ShellWord>,
    /// 會讀取的重新導向目標（`<`、`<>`）。
    pub reads: Vec<ShellWord>,
    /// 會寫入的重新導向目標。
    pub writes: Vec<ShellWord>,
    /// 命令替換、行程替換與 heredoc 內的命令；在本命令之前執行。
    pub subs: Vec<Vec<Item>>,
    /// 命令中的寫法（D-219）；依文字比對時使用。
    pub written: Written,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Item {
    Command(Simple),
    /// `( … )`，或 `coproc` 之後的簡單命令：目錄與變數的變更不影響後面。
    Group(Vec<Item>),
    Op(Op),
    /// `if`、`while`、`for`、`case` 開始：之後的命令不一定執行。
    Open,
    /// `{` 開始：前面的 `&&`、`||` 與後面的 `|`、`&` 套用到整個群組。
    Brace,
    /// 換到另一個分支（`else`、`elif`、`case` 的下一個樣式）。
    Branch,
    /// `fi`、`done`、`esac`、`}`；與 `Open`、`Brace` 成對。
    Close,
    /// `coproc`：在子 shell 執行；shell 會設定並在結束後移除同名的變數。
    Coproc,
    /// 函式定義：之後的內容何時執行無法確定。
    Function,
}

/// 命令語法不完整或無法解析。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Broken;

/// 巢狀上限；超過視為無法解析。
const MAX_NEST: usize = 40;

/// 以 bash 的文法解析整個命令。回傳已解析的部分；`Err` 時後面還有看不懂的內容。
///
/// 只有一種讀法，不能用來判定權限或沙箱；判定一律用 [`readings`]。
pub fn parse(command: &str) -> (Vec<Item>, Result<(), Broken>) {
    parse_as(command, Dialect::Bash.into())
}

/// 同 [`parse`]，指定語法。
fn parse_as(command: &str, syntax: Syntax) -> (Vec<Item>, Result<(), Broken>) {
    let mut items = Vec::new();
    let result = Parser::new(command, 0, syntax).script(&mut items, End::Text);
    (items, if has_extended_patterns(command) { Err(Broken) } else { result })
}

/// 啟用 `extglob` 後，`@( #)` 括號內的 `#`、換行與 `;` 不再是註解與分隔；這裡不解析，視為看不懂。
fn has_extended_patterns(command: &str) -> bool {
    command.contains("extglob") && ["@(", "!(", "?(", "*(", "+("].iter().any(|start| command.contains(start))
}

/// 只找出 `text` 中會執行的命令，不理會引號：bash 把文字當成算式計算時，單引號內的命令替換也會執行。
/// 包含陣列索引的各種讀法。
pub fn substitutions(text: &str) -> (Vec<Vec<Item>>, Result<(), Broken>) {
    in_every_reading(text, |syntax, subs| word::evaluated(text, 0, syntax, subs))
}

/// `text` 中的陣列索引有幾種讀法；計算解析總量時使用。
pub fn index_readings(text: &str) -> usize {
    leading::indexes(text).len()
}

/// 以陣列索引的各種讀法各找一次，合併結果；與第一種相同的不重複列出。
fn in_every_reading(text: &str, find: impl Fn(Syntax, &mut word::Subs) -> Result<(), Broken>) -> (Vec<Vec<Item>>, Result<(), Broken>) {
    let (mut all, mut done) = (Vec::new(), Ok(()));
    let mut first = 0;
    for (i, indexes) in leading::indexes(text).iter().enumerate() {
        let mut subs = Vec::new();
        done = done.and(find(Syntax { dialect: Dialect::Bash, indexes: *indexes }, &mut subs));
        if i == 0 {
            first = subs.len();
        }
        if i == 0 || subs[..] != all[..first] {
            all.append(&mut subs);
        }
    }
    (all, done)
}

/// `text` 從頭開始是否為 bash 5.3 的命令替換：`${ 命令; }`、`${| 命令; }`。
pub fn is_brace_substitution(text: &str) -> bool {
    text.strip_prefix("${").is_some_and(|rest| rest.starts_with([' ', '\t', '\n', '|']))
}

/// 一段命令到哪裡結束。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Text,
    /// 對應的 `)`。
    Paren,
    /// `${ … }` 的 `}`；必須在命令開頭的位置。
    Brace,
    /// 第一個命令。
    First,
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
    dialect: Dialect,
    indexes: Indexes,
    /// 目前這個字詞中各段展開的位置。
    marks: Vec<(usize, usize)>,
    /// 已讀過的 heredoc 內文長度；回溯時會重複讀取，以此限制總量。
    heredoc_work: usize,
    /// 為了找結尾的括號而另外讀過的字元數。
    counted: usize,
}

impl Parser {
    fn new(text: &str, nest: usize, Syntax { dialect, indexes }: Syntax) -> Self {
        Self { chars: text.chars().collect(), pos: 0, nest, heredocs: Vec::new(), dialect, indexes, marks: Vec::new(), heredoc_work: 0, counted: 0 }
    }

    /// 內層文字用相同的語法解析。
    fn syntax(&self) -> Syntax {
        Syntax { dialect: self.dialect, indexes: self.indexes }
    }

    /// 命令中下一個字詞的種類。
    fn next_mode(&self, lead: Lead, in_case: bool) -> Mode {
        let joins = match self.indexes {
            Indexes::Grammar => lead.joins(),
            Indexes::Split => false,
            Indexes::Joined => true,
        };
        match joins {
            true if in_case => Mode::LeadingInCase,
            true => Mode::Leading,
            false => Mode::Plain,
        }
    }

    /// `from` 到目前位置的原文。
    fn text_since(&self, from: usize) -> String {
        let to = self.pos.min(self.chars.len()); // 結尾是單獨的反斜線時，位置會超過長度
        self.chars[from.min(to)..to].iter().collect()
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

    /// 解析到 `end`。
    fn script(&mut self, out: &mut Vec<Item>, end: End) -> Result<(), Broken> {
        let (mut cmd, mut open) = (Simple::default(), Vec::new());
        let mut fd = String::new(); // 緊接在前的檔案描述子
        let mut lead = Lead::Start;
        loop {
            if end == End::First && !out.is_empty() {
                return Ok(());
            }
            self.skip_blanks();
            if cmd == Simple::default() {
                lead = Lead::Start;
            }
            let Some(c) = self.at(0) else {
                finish(out, &mut cmd, &mut open);
                return if end != End::Text || !self.heredocs.is_empty() { Err(Broken) } else { Ok(()) };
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
                    finish(out, &mut cmd, &mut open);
                    self.heredoc_bodies(out)?;
                    if !continues {
                        out.push(Item::Op(Op::Seq));
                    }
                }
                ')' => {
                    self.pos += 1;
                    finish(out, &mut cmd, &mut open);
                    if open.contains(&"esac") {
                        out.push(Item::Branch);
                    } else if end == End::Paren {
                        return Ok(());
                    } else {
                        out.push(Item::Op(Op::Seq));
                    }
                }
                '(' => self.paren(out, &mut cmd, &mut open)?,
                ';' | '|' => self.operator(out, &mut cmd, &mut open),
                '&' if self.at(1) != Some('>') => self.operator(out, &mut cmd, &mut open),
                '&' | '<' | '>' if self.at(1) != Some('(') => {
                    let done = self.redirect(&mut cmd, std::mem::take(&mut fd));
                    self.keep(out, &mut cmd, &mut open, done)?;
                    lead = lead.redirect();
                }
                '}' if end == End::Brace && closes_substitution(out, &mut cmd, &mut open) => {
                    self.pos += 1;
                    return Ok(());
                }
                '[' if self.at_condition(&cmd) => {
                    let done = self.condition(&mut cmd);
                    self.keep(out, &mut cmd, &mut open, done)?;
                }
                _ => {
                    let mode = self.next_mode(lead, open.contains(&"esac"));
                    let word = self.word_as(&mut cmd.subs, mode);
                    let (word, token) = self.keep(out, &mut cmd, &mut open, word)?;
                    // `2>x`、`{fd}>x` 的開頭是檔案描述子，不是引數
                    if matches!(self.at(0), Some('<' | '>')) && self.at(1) != Some('(') && word.is_fd() {
                        fd = token.raw;
                    } else {
                        if cmd.written.heading == Some(Heading::Condition) {
                            finish(out, &mut cmd, &mut open); // `if [[ a ]] then b`：不必有分號
                            lead = Lead::Start;
                        }
                        if lead != Lead::Closed {
                            lead = lead.word(&keyword(&word), &token.raw);
                        }
                        cmd.words.push(word);
                        cmd.written.words.push(token);
                    }
                }
            }
        }
    }

    /// 出錯時先把已解析的命令留下來。
    fn keep<T>(&self, out: &mut Vec<Item>, cmd: &mut Simple, open: &mut Vec<&'static str>, r: Result<T, Broken>) -> Result<T, Broken> {
        if r.is_err() {
            finish(out, cmd, open);
        }
        r
    }

    fn operator(&mut self, out: &mut Vec<Item>, cmd: &mut Simple, open: &mut Vec<&'static str>) {
        finish(out, cmd, open);
        let op = [("&&", Op::And), ("||", Op::Or), ("|&", Op::Pipe), ("|", Op::Pipe), (";;&", Op::Seq), (";&", Op::Seq), (";", Op::Seq), ("&", Op::Background)]
            .into_iter()
            .find(|(text, _)| self.eat(text));
        out.extend(op.map(|(_, op)| Item::Op(op)));
    }

    fn paren(&mut self, out: &mut Vec<Item>, cmd: &mut Simple, open: &mut Vec<&'static str>) -> Result<(), Broken> {
        if self.dialect == Dialect::Bash && self.at(1) == Some('(') {
            finish(out, cmd, open);
            let mut math = Simple::default();
            let done = self.double_paren(0, &mut math.subs);
            out.push(Item::Group(vec![Item::Command(math)]));
            return done;
        }
        self.pos += 1;
        self.skip_blanks();
        if !cmd.words.is_empty() && self.eat(")") {
            *cmd = Simple::default();
            out.push(Item::Function);
            return Ok(());
        }
        finish(out, cmd, open);
        let mut inner = Vec::new();
        let done = self.nested(&mut inner, End::Paren);
        out.push(Item::Group(inner));
        done
    }

    /// 解析到對應的結尾（開頭的括號已讀過）。
    fn nested(&mut self, inner: &mut Vec<Item>, end: End) -> Result<(), Broken> {
        self.nest += 1;
        if self.nest > MAX_NEST {
            return Err(Broken);
        }
        self.script(inner, end)?;
        self.nest -= 1;
        Ok(())
    }

    fn redirect(&mut self, cmd: &mut Simple, fd: String) -> Result<(), Broken> {
        const OPERATORS: [&str; 12] = ["&>>", "&>", "<<<", "<<-", "<<", "<>", "<&", "<", ">>", ">|", ">&", ">"];
        let from = self.pos;
        let op = OPERATORS.into_iter().find(|op| self.eat(op)).ok_or(Broken)?;
        self.skip_blanks();
        let start = self.pos;
        let (target, token) = self.word(&mut cmd.subs)?;
        if self.pos == start {
            return Err(Broken);
        }
        let raw = format!("{fd}{}", self.text_since(from));
        cmd.written.redirects.push(Redirect { at: cmd.words.len(), op, fd, raw, target: token });
        match op {
            "<<" | "<<-" => {
                let quoted = target.0.iter().any(|c| !c.bare);
                self.heredocs.push(Heredoc { end: target.text(), quoted, strip_tabs: op == "<<-" });
            }
            // `2>&1`、`>&-` 只複製或關閉檔案描述子
            ">&" if target.text().trim_end_matches('-').chars().all(|c| c.is_ascii_digit()) => {}
            "<" => cmd.reads.push(target),
            "<>" => {
                cmd.reads.push(target.clone());
                cmd.writes.push(target);
            }
            "&>>" | "&>" | ">>" | ">|" | ">&" | ">" => cmd.writes.push(target),
            _ => {}
        }
        Ok(())
    }

    /// 換行之後略過 heredoc 內文；分隔字沒有引號時，內文中的命令替換仍會執行。
    fn heredoc_bodies(&mut self, out: &mut Vec<Item>) -> Result<(), Broken> {
        for doc in std::mem::take(&mut self.heredocs) {
            let mut body = String::new();
            // 前面各行以反斜線接續到這一行的內容
            let mut joined: Option<String> = None;
            loop {
                if self.at(0).is_none() {
                    return Err(Broken);
                }
                let rest = &self.chars[self.pos..];
                let len = rest.iter().position(|c| *c == '\n').unwrap_or(rest.len());
                let line: String = rest[..len].iter().collect();
                self.heredoc_work += len + 1;
                if self.heredoc_work > 8 * self.chars.len() {
                    return Err(Broken);
                }
                self.pos += (len + 1).min(rest.len());
                let ends = |line: &str| if doc.strip_tabs { line.trim_start_matches('\t') == doc.end } else { line == doc.end };
                if !doc.quoted {
                    // bash 先接續再比對分隔字，dash 相反；結尾的位置不同時視為看不懂
                    let whole = joined.as_deref().map(|before| format!("{before}{line}"));
                    if whole.as_deref().is_some_and(|whole| ends(whole) || ends(&line)) {
                        return Err(Broken);
                    }
                    let continues = line.chars().rev().take_while(|c| *c == '\\').count() % 2 == 1;
                    self.heredoc_work += whole.as_ref().map_or(0, String::len);
                    joined = continues.then(|| whole.unwrap_or_else(|| line.clone())).map(|mut whole| {
                        whole.pop();
                        whole
                    });
                }
                if ends(&line) {
                    break;
                }
                body.push_str(&line);
                body.push('\n');
            }
            if !doc.quoted {
                let mut cmd = Simple::default();
                cmd.written.heading = Some(Heading::Heredoc);
                let done = Parser::new(&body, self.nest, self.syntax()).expansions(&mut cmd.subs);
                out.push(Item::Command(cmd));
                done?;
            }
        }
        Ok(())
    }
}

/// 沒有引號的文字；有引號時不是保留字，回傳空字串。
fn keyword(word: &ShellWord) -> String {
    if word.0.iter().all(|c| c.bare) { word.text() } else { String::new() }
}

/// 複合命令開頭的保留字，以及對應的結尾。
fn closer(keyword: &str) -> Option<&'static str> {
    Some(match keyword {
        "if" => "fi",
        "while" | "until" | "for" | "select" => "done",
        "case" => "esac",
        "{" => "}",
        _ => return None,
    })
}

/// `time` 之後若是保留字，回傳它的位置；此時 `time` 只是前綴，不是一般指令。
fn timed_keyword(words: &[ShellWord], heading: Option<&Heading>) -> Option<usize> {
    let at = 1 + words.iter().skip(1).take_while(|w| matches!(keyword(w).as_str(), "-p" | "--")).count();
    let next = keyword(words.get(at)?);
    let test = heading == Some(&Heading::Condition) && words[at].text() == "[[";
    (closer(&next).is_some() || test || matches!(next.as_str(), "!" | "time" | "coproc")).then_some(at)
}

/// 目前的 `}` 是否結束 `${ …; }`；`fi`、`done`、`esac`、`}` 後面不需要分號。
fn closes_substitution(out: &mut Vec<Item>, cmd: &mut Simple, open: &mut Vec<&'static str>) -> bool {
    let closing = |w: &ShellWord| matches!(keyword(w).as_str(), "fi" | "done" | "esac" | "}");
    let closed = !cmd.words.is_empty() && cmd.words.iter().all(closing);
    if closed || cmd.written.heading == Some(Heading::Condition) {
        finish(out, cmd, open);
    }
    *cmd == Simple::default() && open.last() != Some(&"}")
}

/// 結束目前的簡單命令：處理開頭的保留字後放進 `out`。`open` 是尚未出現的結尾保留字；
/// 對不上的結尾（例如 `case` 的樣式 `fi)`）不算結束。
fn finish(out: &mut Vec<Item>, cmd: &mut Simple, open: &mut Vec<&'static str>) {
    let mut cmd = std::mem::take(cmd);
    let mut at = 0; // 已處理的保留字；最後一次去除，字詞很多時才不會重複搬移
    while let Some(first) = cmd.words.get(at) {
        let keyword = keyword(first);
        open.extend(closer(&keyword));
        match keyword.as_str() {
            "if" | "while" | "until" => out.push(Item::Open),
            "for" | "select" | "case" => {
                out.push(Item::Open);
                // `for x do …`：省略 `in` 時，命令可以接在同一段
                let body = keyword != "case" && cmd.words.get(at + 2).is_some_and(|w| self::keyword(w) == "do");
                let end = if body { at + 2 } else { cmd.words.len() };
                let heading = Some(Heading::named(&keyword, &cmd.written.words[at + 1..end]));
                if body {
                    out.push(Item::Command(Simple { written: Written { heading, ..Written::default() }, ..Simple::default() }));
                    at = end;
                    continue;
                }
                cmd.written.heading = heading;
                at = end;
                break;
            }
            "{" => out.push(Item::Brace),
            "else" | "elif" => out.push(Item::Branch),
            "fi" | "done" | "}" => {
                if open.last().is_some_and(|end| *end == keyword) {
                    open.pop();
                    out.push(Item::Close);
                }
            }
            "esac" => {
                // 樣式可以是 `if)`、`{)`，一併結束
                let from = open.iter().rposition(|end| *end == "esac").unwrap_or(open.len());
                out.extend(open.drain(from..).map(|_| Item::Close));
            }
            "time" => match timed_keyword(&cmd.words[at..], cmd.written.heading.as_ref()) {
                Some(skip) => {
                    at += skip;
                    continue;
                }
                None => break,
            },
            "coproc" => {
                out.push(Item::Coproc);
                at += 1;
                let compound = |w: Option<&ShellWord>| w.is_some_and(|w| closer(&self::keyword(w)).is_some());
                if !compound(cmd.words.get(at)) {
                    if !compound(cmd.words.get(at + 1)) {
                        cmd.drop_words(at);
                        if cmd != Simple::default() {
                            out.push(Item::Group(vec![Item::Command(cmd)]));
                        }
                        return;
                    }
                    at += 1; // `coproc NAME { …; }`
                }
                continue;
            }
            "function" => {
                out.push(Item::Function);
                at = (at + 2).min(cmd.words.len());
                continue;
            }
            "then" | "do" | "!" => {}
            _ => break,
        }
        at += 1;
    }
    cmd.drop_words(at);
    if cmd != Simple::default() {
        out.push(Item::Command(cmd));
    }
}

#[cfg(test)]
mod tests;
