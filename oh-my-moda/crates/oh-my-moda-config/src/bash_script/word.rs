//! 單一字詞：引號、跳脫與展開。

use super::{Broken, Dialect, Item, Parser, Source, Token, MAX_NEST};

/// 代表一段展開（變數、命令替換…）的字元；命令列引數不可能含 NUL。
pub const UNKNOWN: char = '\0';

/// 字詞中的一個字元；`bare` 表示未加引號也未跳脫，仍有特殊意義。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ch {
    pub c: char,
    pub bare: bool,
    /// [`UNKNOWN`] 的來源；`None` 表示不是變數或命令替換，但看不出內容（例如 `$'…'`）。
    pub source: Option<Source>,
}

impl Ch {
    pub const fn new(c: char, bare: bool) -> Self {
        Self { c, bare, source: None }
    }
}

/// 去掉引號後的字詞；展開的部分是 [`UNKNOWN`]。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShellWord(pub Vec<Ch>);

impl ShellWord {
    pub fn text(&self) -> String {
        self.0.iter().map(|c| c.c).collect()
    }

    /// 是否含執行前無法得知的內容。
    pub fn is_unknown(&self) -> bool {
        self.0.iter().any(|c| c.c == UNKNOWN)
    }

    /// 是否含未加引號的萬用字元。
    pub fn is_wild(&self) -> bool {
        self.0.iter().any(|c| c.bare && matches!(c.c, '*' | '?' | '['))
    }

    /// 從第 `i` 個字元開始的部分。
    pub fn from(&self, i: usize) -> Self {
        Self(self.0[i.min(self.0.len())..].to_vec())
    }

    /// 單一個 `/`。
    pub fn slash() -> Self {
        Self(vec![Ch::new('/', false)])
    }

    pub(super) fn is_fd(&self) -> bool {
        let text = self.text();
        let named = text.starts_with('{') && text.ends_with('}');
        !text.is_empty() && self.0.iter().all(|c| c.bare) && (named || text.chars().all(|c| c.is_ascii_digit()))
    }

    fn push(&mut self, c: char, bare: bool) {
        self.0.push(Ch::new(c, bare));
    }

    fn push_unknown(&mut self, bare: bool, source: Option<Source>) {
        self.0.push(Ch { c: UNKNOWN, bare, source });
    }
}

type Subs = Vec<Vec<Item>>;

impl Parser {
    /// 讀一個字詞與它的寫法，停在空白或運算子。
    pub(super) fn word(&mut self, subs: &mut Subs) -> Result<(ShellWord, Token), Broken> {
        let start = self.pos;
        let outer = std::mem::take(&mut self.marks);
        let word = self.word_parts(subs);
        let marks = std::mem::replace(&mut self.marks, outer);
        let word = word?;
        let expansions = marks.iter().map(|(from, to)| self.chars[*from..(*to).min(self.chars.len())].iter().collect()).collect();
        let token = Token::new(self.text_since(start), &word, expansions);
        Ok((word, token))
    }

    /// 記下從 `from` 到目前位置的展開；巢狀在其中的不另外記。
    fn mark(&mut self, known: usize, from: usize) {
        self.marks.truncate(known);
        self.marks.push((from, self.pos));
    }

    fn word_parts(&mut self, subs: &mut Subs) -> Result<ShellWord, Broken> {
        let mut word = ShellWord::default();
        while let Some(c) = self.at(0) {
            match c {
                ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' => break,
                '<' | '>' if self.at(1) != Some('(') => break,
                '<' | '>' => {
                    let (known, from) = (self.marks.len(), self.pos);
                    self.pos += 2;
                    self.substitution(subs)?;
                    self.mark(known, from);
                    word.push_unknown(false, Some(Source::Command { prints_dir: false }));
                }
                '\\' => {
                    match self.at(1) {
                        Some('\n') => {}
                        Some(c) => word.push(c, false),
                        None => word.push('\\', false),
                    }
                    self.pos += 2;
                }
                '\'' => {
                    self.pos += 1;
                    loop {
                        let c = self.at(0).ok_or(Broken)?;
                        self.pos += 1;
                        if c == '\'' {
                            break;
                        }
                        word.push(c, false);
                    }
                }
                '"' => {
                    self.pos += 1;
                    self.double_quoted(&mut word, subs)?;
                }
                '$' => self.dollar(&mut word, subs, true)?,
                '`' => self.backquote(&mut word, subs)?,
                c => {
                    self.pos += 1;
                    word.push(c, true);
                }
            }
        }
        Ok(word)
    }

    fn double_quoted(&mut self, word: &mut ShellWord, subs: &mut Subs) -> Result<(), Broken> {
        loop {
            match self.at(0).ok_or(Broken)? {
                '"' => {
                    self.pos += 1;
                    return Ok(());
                }
                '\\' => {
                    match self.at(1).ok_or(Broken)? {
                        '\n' => {}
                        c @ ('$' | '`' | '"' | '\\') => word.push(c, false),
                        c => {
                            word.push('\\', false);
                            word.push(c, false);
                        }
                    }
                    self.pos += 2;
                }
                '$' => self.dollar(word, subs, false)?,
                '`' => self.backquote(word, subs)?,
                c => {
                    self.pos += 1;
                    word.push(c, false);
                }
            }
        }
    }

    /// 只找出文字中的展開（heredoc 內文）。
    pub(super) fn expansions(&mut self, subs: &mut Subs) -> Result<(), Broken> {
        let mut ignored = ShellWord::default();
        while let Some(c) = self.at(0) {
            match c {
                '\\' => self.pos += 2,
                '$' => self.dollar(&mut ignored, subs, false)?,
                '`' => self.backquote(&mut ignored, subs)?,
                _ => self.pos += 1,
            }
        }
        Ok(())
    }

    /// 開頭的括號已讀過；解析其中的命令。
    fn substitution(&mut self, subs: &mut Subs) -> Result<(), Broken> {
        let mut inner = Vec::new();
        let done = self.nested(&mut inner);
        subs.push(inner);
        done
    }

    /// `$` 開頭的展開；`bare` 表示不在雙引號內。
    fn dollar(&mut self, word: &mut ShellWord, subs: &mut Subs, bare: bool) -> Result<(), Broken> {
        let (known, from) = (self.marks.len(), self.pos);
        let next = self.at(1);
        let source = match next {
            Some('(') if self.at(2) == Some('(') => {
                self.double_paren(subs)?;
                Some(Source::Command { prints_dir: false })
            }
            Some('(') => {
                self.pos += 2;
                self.substitution(subs)?;
                subs.last().map(|items| Source::command(items))
            }
            Some('{') => {
                self.pos += 2;
                let start = self.pos;
                self.braced(subs)?;
                let inner: String = self.chars[start..self.pos - 1].iter().collect();
                Some(Source::braced(&inner))
            }
            Some('\'') if bare && self.dialect == Dialect::Bash => {
                self.pos += 2;
                loop {
                    let c = self.at(0).ok_or(Broken)?;
                    self.pos += if c == '\\' { 2 } else { 1 };
                    if c == '\'' {
                        break;
                    }
                }
                None
            }
            Some('"') if bare => {
                self.pos += 1; // `$"…"` 等同雙引號
                return Ok(());
            }
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                self.pos += 1;
                let start = self.pos;
                while self.at(0).is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                    self.pos += 1;
                }
                Some(Source::plain(self.chars[start..self.pos].iter().collect::<String>()))
            }
            Some(c) if c.is_ascii_digit() || "@*#?-$!".contains(c) => {
                self.pos += 2;
                Some(Source::plain(c))
            }
            _ => {
                self.pos += 1;
                word.push('$', false);
                return Ok(());
            }
        };
        self.mark(known, from);
        word.push_unknown(bare, source);
        Ok(())
    }

    /// `$((…))` 是算術式或以子 shell 開頭的命令替換。先當成命令解析（只會多找出命令），
    /// 解析不了或把 `<<` 當成 heredoc 時才當算術式。
    fn double_paren(&mut self, subs: &mut Subs) -> Result<(), Broken> {
        let (start, nest, known, docs) = (self.pos, self.nest, subs.len(), self.heredocs.len());
        self.pos += 2;
        if self.substitution(subs).is_ok() && self.heredocs.len() == docs {
            return Ok(());
        }
        // 限制回溯的層數，避免巢狀時重複解析的次數成倍增加
        if nest > 3 {
            return Err(Broken);
        }
        (self.pos, self.nest) = (start + 3, nest);
        self.heredocs.truncate(docs);
        subs.truncate(known);
        let mut depth = 2;
        while depth > 0 {
            match self.at(0).ok_or(Broken)? {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            self.pos += 1;
        }
        let inner: String = self.chars[start + 3..self.pos - 1].iter().collect();
        Parser::new(&inner, nest + 1, self.dialect).expansions(subs)
    }

    /// `${…}`，開頭已讀過。
    fn braced(&mut self, subs: &mut Subs) -> Result<(), Broken> {
        self.nest += 1;
        if self.nest > MAX_NEST {
            return Err(Broken);
        }
        let mut ignored = ShellWord::default();
        loop {
            match self.at(0).ok_or(Broken)? {
                '}' => {
                    self.pos += 1;
                    self.nest -= 1;
                    return Ok(());
                }
                '\\' => self.pos += 2,
                '"' => {
                    self.pos += 1;
                    self.double_quoted(&mut ignored, subs)?;
                }
                '$' => self.dollar(&mut ignored, subs, false)?,
                '`' => self.backquote(&mut ignored, subs)?,
                _ => self.pos += 1,
            }
        }
    }

    fn backquote(&mut self, word: &mut ShellWord, subs: &mut Subs) -> Result<(), Broken> {
        let (known, from) = (self.marks.len(), self.pos);
        self.pos += 1;
        let mut inner = String::new();
        loop {
            let c = self.at(0).ok_or(Broken)?;
            self.pos += 1;
            match c {
                '`' => break,
                '\\' => {
                    let next = self.at(0).ok_or(Broken)?;
                    self.pos += 1;
                    if !matches!(next, '`' | '\\' | '$') {
                        inner.push('\\');
                    }
                    inner.push(next);
                }
                c => inner.push(c),
            }
        }
        if self.nest >= MAX_NEST {
            return Err(Broken);
        }
        let mut items = Vec::new();
        let done = Parser::new(&inner, self.nest + 1, self.dialect).script(&mut items, false);
        self.mark(known, from);
        word.push_unknown(false, Some(Source::command(&items)));
        subs.push(items);
        done
    }
}
