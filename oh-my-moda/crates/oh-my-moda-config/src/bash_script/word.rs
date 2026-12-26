//! 單一字詞：引號、跳脫與展開。

use super::{ansi, is_brace_substitution, Broken, Dialect, End, Item, Parser, Source, Syntax, Token, MAX_NEST};

/// 代表一段展開（變數、命令替換…）的字元；命令列引數不可能含 NUL。
pub const UNKNOWN: char = '\0';

/// 字詞中的一個字元；`bare` 表示未加引號也未跳脫，仍有特殊意義。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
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

    /// 沒有特殊意義的文字。
    pub(super) fn literal(text: &str) -> Self {
        Self(text.chars().map(|c| Ch::new(c, false)).collect())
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

    /// 是否為未加引號的變數名稱。
    fn is_name(&self) -> bool {
        self.0.first().is_some_and(|c| !c.c.is_ascii_digit()) && self.0.iter().all(|c| c.bare && (c.c.is_ascii_alphanumeric() || c.c == '_'))
    }

    fn push(&mut self, c: char, bare: bool) {
        self.0.push(Ch::new(c, bare));
    }

    fn push_unknown(&mut self, bare: bool, source: Option<Source>) {
        self.0.push(Ch { c: UNKNOWN, bare, source });
    }
}

pub(super) type Subs = Vec<Vec<Item>>;

/// dash 把 `${X'…`、`${X:'…`、`${X:}` 中的這個字元當成運算子，不是引號的開頭或結尾。`after` 是 `${` 之後的文字。
pub(super) fn operator_is_swallowed(after: impl Iterator<Item = char>) -> bool {
    let mut rest = after.peekable();
    // 名稱：識別字，或一個特殊字元
    let named = |c: &char| c.is_ascii_alphanumeric() || *c == '_';
    if rest.next().is_some_and(|c| named(&c)) {
        while rest.next_if(named).is_some() {}
    }
    match rest.next() {
        Some(':') => matches!(rest.next(), Some('\'' | '"' | '\\' | '`' | '$' | '{' | '}')),
        next => matches!(next, Some('\'' | '"' | '\\' | '`' | '$' | '{')),
    }
}

/// 每個 `)` 之前都有對應的 `(`。
fn is_balanced(text: &str) -> bool {
    let mut depth = 0i64;
    text.chars().all(|c| {
        depth += i64::from(c == '(') - i64::from(c == ')');
        depth >= 0
    })
}

/// 找出 bash 計算 `text` 時會執行的命令，不理會引號；另外去掉反斜線再找一次。
pub(super) fn evaluated(text: &str, nest: usize, syntax: Syntax, subs: &mut Subs) -> Result<(), Broken> {
    let mut done = Parser::new(text, nest, syntax).expansions(subs);
    if text.contains("\\$") || text.contains("\\`") {
        let mut chars = text.chars().peekable();
        let mut plain = String::with_capacity(text.len());
        while let Some(c) = chars.next() {
            // 巢狀時有多層反斜線，一次去掉
            if c != '\\' || !chars.peek().is_some_and(|next| "$`\"\\".contains(*next)) {
                plain.push(c);
            }
        }
        done = done.and(Parser::new(&plain, nest, syntax).expansions(subs));
    }
    done
}

/// 字詞的種類；`[[ … ]]` 右側的括號與 `|` 可以是字詞的一部分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Plain,
    /// 命令開頭或變數指定之後：`名稱[…]` 整段是一個字詞，其中的空白與運算子不分隔。
    Leading,
    /// 同上，但在 `case` 之內：也可能是樣式 `a[bc])`。
    LeadingInCase,
    /// `==` 右側：`@(a|b)`。
    Pattern,
    /// `=~` 右側。
    Regex,
}

impl Parser {
    /// 讀一個字詞與它的寫法，停在空白或運算子。
    pub(super) fn word(&mut self, subs: &mut Subs) -> Result<(ShellWord, Token), Broken> {
        self.word_as(subs, Mode::Plain)
    }

    pub(super) fn word_as(&mut self, subs: &mut Subs, mode: Mode) -> Result<(ShellWord, Token), Broken> {
        let start = self.pos;
        let outer = std::mem::take(&mut self.marks);
        let word = self.word_parts(subs, mode);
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

    fn word_parts(&mut self, subs: &mut Subs, mode: Mode) -> Result<ShellWord, Broken> {
        let mut word = ShellWord::default();
        while let Some(c) = self.at(0) {
            match c {
                '(' if mode == Mode::Regex || (mode == Mode::Pattern && word.0.last().is_some_and(|l| l.bare && "?*+@!".contains(l.c))) => {
                    self.pattern_group(&mut word, subs)?;
                }
                '|' if mode == Mode::Regex => {
                    self.pos += 1;
                    word.push(c, false);
                }
                '[' if matches!(mode, Mode::Leading | Mode::LeadingInCase) && self.dialect == Dialect::Bash && word.is_name() => {
                    self.index(&mut word, subs, mode)?;
                }
                ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' => break,
                '<' | '>' if self.at(1) != Some('(') => break,
                '<' | '>' => {
                    let (known, from) = (self.marks.len(), self.pos);
                    self.pos += 2;
                    self.substitution(subs, End::Paren)?;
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
                '\'' => self.single_quoted(&mut word)?,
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

    /// `名稱[…]` 的索引，讀到對應的 `]`。索引會當成算式計算，其中的命令替換由 `enclosed` 找出。
    fn index(&mut self, word: &mut ShellWord, subs: &mut Subs, mode: Mode) -> Result<(), Broken> {
        let known = self.marks.len();
        self.pos += 1;
        let start = self.pos;
        self.enclosed(']', true, subs)?;
        let marks = self.marks.split_off(known);
        let text = |from: usize, to: usize| self.chars[from..to].iter().collect::<String>();
        let inner = text(start, self.pos - 1);
        // 內容保留原文，只有 `$'…'` 換成實際字元：`$'\x24(cmd)'` 計算時會執行
        let (mut decoded, mut at) = (String::new(), start);
        for (from, to) in marks {
            let part = text(from, to);
            decoded += &text(at, from);
            decoded += &ansi::ansi(&part).unwrap_or(part);
            at = to;
        }
        decoded += &text(at, self.pos - 1);
        // `case` 的樣式 `a[1)` 之後是另一個命令，不能當成索引略過；分不清楚時視為看不懂
        if mode == Mode::LeadingInCase && inner.contains(')') && (inner.contains(['\'', '"', '\\']) || !is_balanced(&inner)) {
            return Err(Broken);
        }
        word.push('[', true);
        // NUL 代表展開（`UNKNOWN`），不能出現在文字中
        decoded.chars().filter(|c| *c != UNKNOWN).for_each(|c| word.push(c, false));
        word.push(']', true);
        Ok(())
    }

    fn single_quoted(&mut self, word: &mut ShellWord) -> Result<(), Broken> {
        self.pos += 1;
        loop {
            let c = self.at(0).ok_or(Broken)?;
            self.pos += 1;
            if c == '\'' {
                return Ok(());
            }
            word.push(c, false);
        }
    }

    /// 樣式中成對的括號；其中的空白、`;`、`|` 都是樣式的一部分。
    fn pattern_group(&mut self, word: &mut ShellWord, subs: &mut Subs) -> Result<(), Broken> {
        let mut depth = 0;
        loop {
            let c = self.at(0).ok_or(Broken)?;
            match c {
                '\'' => self.single_quoted(word)?,
                '"' => {
                    self.pos += 1;
                    self.double_quoted(word, subs)?;
                }
                '$' => self.dollar(word, subs, true)?,
                '`' => self.backquote(word, subs)?,
                '\\' => {
                    word.push(self.at(1).ok_or(Broken)?, false);
                    self.pos += 2;
                }
                _ => {
                    self.pos += 1;
                    word.push(c, false);
                    match c {
                        '(' => depth += 1,
                        ')' if depth == 1 => return Ok(()),
                        ')' => depth -= 1,
                        _ => {}
                    }
                }
            }
        }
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
    pub(super) fn substitution(&mut self, subs: &mut Subs, end: End) -> Result<(), Broken> {
        let mut inner = Vec::new();
        let done = self.nested(&mut inner, end);
        subs.push(inner);
        done
    }

    /// `$` 開頭的展開；`bare` 表示不在雙引號內。
    pub(super) fn dollar(&mut self, word: &mut ShellWord, subs: &mut Subs, bare: bool) -> Result<(), Broken> {
        let (known, from) = (self.marks.len(), self.pos);
        let next = self.at(1);
        let source = match next {
            Some('(') if self.at(2) == Some('(') => {
                self.double_paren(1, subs)?;
                Some(Source::Command { prints_dir: false })
            }
            Some('(') => {
                self.pos += 2;
                self.substitution(subs, End::Paren)?;
                subs.last().map(|items| Source::command(items))
            }
            // bash 5.3 的 `${ 命令; }`、`${| 命令; }`；`|` 不是命令的一部分
            Some('{') if self.at_brace_substitution() => {
                self.pos += if self.at(2) == Some('|') { 3 } else { 2 };
                self.substitution(subs, End::Brace)?;
                subs.last().map(|items| Source::command(items))
            }
            Some('[') if self.dialect == Dialect::Bash => {
                self.pos += 2;
                let start = self.pos;
                self.enclosed(']', true, subs)?;
                // bash 找 `]` 時不略過 `${…}`；結尾的位置有兩種可能時視為看不懂
                if self.counted_end(start, ('[', ']'), 1) != Some(self.pos) {
                    return Err(Broken);
                }
                Some(Source::Command { prints_dir: false })
            }
            Some('{') => {
                self.pos += 2;
                let start = self.pos;
                if self.dialect == Dialect::Dash && operator_is_swallowed(self.chars[start..].iter().copied()) {
                    return Err(Broken);
                }
                self.enclosed('}', bare, subs)?;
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

    pub(super) fn at_brace_substitution(&self) -> bool {
        let next: String = self.chars[self.pos..].iter().take(3).collect();
        self.dialect == Dialect::Bash && is_brace_substitution(&next)
    }

    /// `$((…))`、`((…))` 是算術式或以子 shell 開頭的命令替換。先當成命令解析（只會多找出命令），
    /// 解析不了或把 `<<` 當成 heredoc 時才當算術式。`before` 是括號前的字元數。
    pub(super) fn double_paren(&mut self, before: usize, subs: &mut Subs) -> Result<(), Broken> {
        let (start, nest, known, docs) = (self.pos, self.nest, subs.len(), self.heredocs.len());
        self.pos += before + 1;
        if self.substitution(subs, End::Paren).is_ok() && self.heredocs.len() == docs {
            // 當成算式時 shell 只計算括號，不理會其中的 `${` 是否有結尾
            if self.counted_end(start + before + 2, ('(', ')'), 2) != Some(self.pos) {
                return Err(Broken);
            }
            return self.math(&self.text_since(start + before + 1), subs);
        }
        // 限制回溯的層數，避免巢狀時重複解析的次數成倍增加
        if nest > 3 {
            return Err(Broken);
        }
        (self.pos, self.nest) = (start + before + 2, nest);
        self.heredocs.truncate(docs);
        subs.truncate(known);
        self.pos = self.counted_end(start + before + 2, ('(', ')'), 2).ok_or(Broken)?;
        // 兩個 `)` 不相鄰：`$((a) <<'E')` 是命令替換，不是算式
        if self.counted_end(start + before + 2, ('(', ')'), 1) != Some(self.pos - 1) {
            return Err(Broken);
        }
        let inner: String = self.chars[start + before + 2..self.pos - 1].iter().collect();
        Parser::new(&inner, nest + 1, self.syntax()).expansions(subs)?;
        self.math(&inner, subs)
    }

    /// 算術式與陣列索引中的引號不是引號：`'a[$(cmd ')')]'` 的 `$(` 可以跨過單引號，當成命令解析時看不到。
    /// 內容會再計算一次，所以 `\$(` 也可能執行。
    fn math(&self, text: &str, subs: &mut Subs) -> Result<(), Broken> {
        if !text.contains(['\'', '\\', '#']) || !text.contains(['$', '`']) {
            return Ok(());
        }
        // 同樣的內容會解析多次，限制層數
        if self.nest > 3 {
            return Err(Broken);
        }
        let done = evaluated(text, self.nest + 1, self.syntax(), subs);
        // bash 先把 `$'…'` 換成實際字元再計算：`$'\x24(cmd)'` 是 `$(cmd)`，在雙引號內也一樣
        match ansi::decoded(text).filter(|_| self.dialect == Dialect::Bash) {
            Some(decoded) => done.and(evaluated(&decoded, self.nest + 1, self.syntax(), subs)),
            None => done,
        }
    }

    /// `${…}` 或 `$[…]`，開頭已讀過。`bare`：不在雙引號內，單引號有作用。
    fn enclosed(&mut self, close: char, bare: bool, subs: &mut Subs) -> Result<(), Broken> {
        self.nest += 1;
        if self.nest > MAX_NEST {
            return Err(Broken);
        }
        let start = self.pos;
        let mut ignored = ShellWord::default();
        let mut depth = 0;
        loop {
            match self.at(0).ok_or(Broken)? {
                c if c == close && depth == 0 => {
                    self.nest -= 1;
                    let done = self.math(&self.text_since(start), subs);
                    self.pos += 1;
                    return done;
                }
                '<' | '>' if bare && close == '}' && self.at(1) == Some('(') => {
                    self.pos += 2;
                    let from = self.pos;
                    self.substitution(subs, End::Paren)?;
                    // bash 找結尾時不看 `<(`，其中的 `}` 就是結尾
                    if self.chars[from..self.pos].contains(&'}') {
                        return Err(Broken);
                    }
                }
                c @ ('[' | ']') if close == ']' => {
                    depth = if c == '[' { depth + 1 } else { depth - 1 };
                    self.pos += 1;
                }
                '\\' => self.pos += 2,
                '\'' if bare => self.single_quoted(&mut ignored)?,
                '\'' => self.quote_in_quoted_braces()?,
                '"' => {
                    self.pos += 1;
                    self.double_quoted(&mut ignored, subs)?;
                }
                '$' => self.dollar(&mut ignored, subs, bare)?,
                '`' => self.backquote(&mut ignored, subs)?,
                _ => self.pos += 1,
            }
        }
    }

    /// 從 `start` 開始只計算 `open`、`close` 的數量（已有 `depth` 層），最後一個結尾的下一個位置。
    /// 引號內的算不算取決於寫法，兩種結果不同時回傳 `None`。
    fn counted_end(&mut self, start: usize, (open, close): (char, char), depth: usize) -> Option<usize> {
        let mut counted = 0;
        let mut count = |quotes: bool| {
            let (mut depth, mut at, mut quote) = (depth, start, None);
            while let Some(c) = self.chars.get(at) {
                at += 1;
                counted += 1;
                match c {
                    '\\' if quotes && quote != Some('\'') => at += 1,
                    c if quote.is_some() => quote = quote.filter(|q| q != c),
                    '\'' | '"' if quotes => quote = Some(*c),
                    c if *c == open => depth += 1,
                    c if *c == close => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    return Some(at);
                }
            }
            None
        };
        let end = count(false).filter(|end| count(true) == Some(*end));
        self.counted += counted;
        end
    }

    /// 雙引號或 here-doc 內的 `${…'…}`：單引號成對還是一般文字，取決於運算子與 bash 的模式（POSIX 模式可由
    /// 環境或 `set` 改變）。兩種讀法結果相同才繼續，否則視為看不懂。
    fn quote_in_quoted_braces(&mut self) -> Result<(), Broken> {
        let ansi = self.pos > 0 && self.chars[self.pos - 1] == '$';
        self.pos += 1;
        let rest = &self.chars[self.pos..];
        let Some(end) = rest.iter().position(|c| *c == '\'') else {
            // `"${X:-it's}"`：成對的讀法找不到結尾，後面都不會執行
            return if ansi { Err(Broken) } else { Ok(()) };
        };
        let inner = &rest[..end];
        // `\n` 等在兩種讀法中都只是文字
        let escapes = |i: usize| inner.get(i + 1).is_some_and(char::is_ascii_alphanumeric);
        let same = inner.iter().enumerate().all(|(i, c)| if *c == '\\' { escapes(i) } else { !matches!(c, '"' | '`' | '$' | '{' | '}') });
        self.pos += end + 1;
        if same { Ok(()) } else { Err(Broken) }
    }

    pub(super) fn backquote(&mut self, word: &mut ShellWord, subs: &mut Subs) -> Result<(), Broken> {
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
        let done = Parser::new(&inner, self.nest + 1, self.syntax()).script(&mut items, End::Text);
        self.mark(known, from);
        word.push_unknown(false, Some(Source::command(&items)));
        subs.push(items);
        done
    }
}
