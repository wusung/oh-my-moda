//! 行內樣式：粗體、斜體、行內程式碼、連結與圖片。
//!
//! 依 CommonMark 的 delimiter stack，差別照 Claude Code 2.1.357：`~~`、HTML 標籤與實體、
//! 參照式連結原樣顯示（`&nbsp;` 除外）；`www.` 開頭的網址補上 `http://`；
//! `**` 緊鄰中文或中文標點時也能配對。沒有配對的符號一律原樣保留。
//! 不遞迴，時間與長度成正比。

use super::wrap::{push, span, Row};
use oh_my_moda_ui::theme::{Color, Style};
use std::collections::HashMap;

/// 連結網址內的括號最多幾層（CommonMark 的下限值），也限制每次嘗試的掃描長度。
const MAX_PARENS: usize = 32;
/// 同時未關閉的 `[` 最多幾個；超過的原樣顯示。限制巢狀圖片的處理時間。
const MAX_BRACKETS: usize = 1000;

/// 行內程式碼的樣式，疊加在 `base` 上。
pub(super) fn code_style(base: Style) -> Style {
    Style { foreground: Some(Color::Code), ..base }
}

/// 可能開始行內語法的字元；沒有角括號的網址另外判定。
const MARKERS: [char; 9] = ['\\', '`', '*', '_', '[', ']', '!', '<', '&'];

/// 沒有寫通訊協定的網址。
const WWW: &str = "www.";

enum Token<'a> {
    Text(&'a str),
    /// 一定原樣顯示、樣式為程式碼的文字。
    Code(String),
    Run(Run),
}

/// 一串 `*` 或 `_`。
struct Run {
    marker: char,
    /// 還沒配對的字元數。
    left: usize,
    /// 原始長度（配對規則的「3 的倍數」用）。
    len: usize,
    can_open: bool,
    can_close: bool,
    /// 在這裡結束的粗體、斜體層數。
    closes: (usize, usize),
    /// 在這裡開始的粗體、斜體層數。
    opens: (usize, usize),
}

struct Bracket {
    token: usize,
    /// `delims` 在這個括號之前的長度。
    delims: usize,
    image: bool,
    active: bool,
}

/// 把一段文字（可含換行）轉成帶樣式的片段。
pub(super) fn parse(text: &str, base: Style) -> Row {
    if !text.contains(MARKERS) && !text.contains("http") && !text.contains(WWW) {
        return if text.is_empty() { Row::new() } else { vec![span(text, base)] };
    }
    let mut parser = Parser {
        text,
        tokens: Vec::new(),
        delims: Vec::new(),
        brackets: Vec::new(),
        ticks: backtick_runs(text),
        replaced: Vec::new(),
        address_end: 0,
    };
    parser.scan();
    parser.pair(0);
    parser.render(base)
}

/// 每種長度的反引號串出現的位置。被奇數個反斜線跳脫的反引號不是定界符（與 `escape()` 一致），
/// 跳脫後剩下的反引號從下一個字元起重新登記。
fn backtick_runs(text: &str) -> HashMap<usize, Vec<usize>> {
    let mut runs: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut at = 0;
    while let Some(found) = text[at..].find('`') {
        let start = at + found;
        if escaped(&text[..start]) {
            at = start + 1;
            continue;
        }
        let len = run_len(&text[start..], '`');
        runs.entry(len).or_default().push(start);
        at = start + len;
    }
    runs
}

fn run_len(text: &str, marker: char) -> usize {
    text.len() - text.trim_start_matches(marker).len()
}

/// `before` 之後的字元是否被跳脫：結尾的反斜線數為奇數。
fn escaped(before: &str) -> bool {
    before.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1
}

struct Parser<'a> {
    text: &'a str,
    tokens: Vec<Token<'a>>,
    /// 尚未處理的 [`Token::Run`] 索引。
    delims: Vec<usize>,
    brackets: Vec<Bracket>,
    ticks: HashMap<usize, Vec<usize>>,
    /// 顯示的文字與原文不同的 token，以及原文；連結文字內要改回原文。
    replaced: Vec<(usize, &'a str)>,
    /// 最後一個網址所在的連續文字到哪裡為止；其中的 `www.` 是網址的一部分。
    address_end: usize,
}

impl<'a> Parser<'a> {
    fn scan(&mut self) {
        let text = self.text;
        let (mut at, mut plain) = (0, 0);
        while let Some(found) = text.as_bytes()[at..].iter().position(|b| b"\\`*_[]!<&hw".contains(b)) {
            at += found;
            let rest = &text[at..];
            let before = self.tokens.len();
            // 先放入前面的一般文字；沒有認出語法時再收回，讓文字保持連續。
            self.tokens.push(Token::Text(&text[plain..at]));
            let used = match rest.as_bytes()[0] {
                b'\\' => self.escape(rest),
                b'`' => self.code(at, rest),
                b'*' | b'_' => self.run(at, rest),
                b'[' => self.open_bracket("[", false),
                b'!' if rest.starts_with("![") => self.open_bracket("![", true),
                b']' => self.close_bracket(at),
                b'<' => self.angle(rest),
                b'&' => self.space(rest),
                b'h' => self.bare_url(at, rest),
                b'w' => self.www(at, rest),
                _ => 0,
            };
            if used == 0 {
                self.tokens.truncate(before);
                at += 1;
            } else {
                at += used;
                plain = at;
            }
        }
        self.tokens.push(Token::Text(&text[plain..]));
    }

    fn escape(&mut self, rest: &'a str) -> usize {
        match rest.as_bytes().get(1) {
            Some(b'\n') => 1, // 硬換行：反斜線不顯示
            Some(c) if c.is_ascii_punctuation() => {
                self.tokens.push(Token::Text(&rest[1..2]));
                2
            }
            _ => 0,
        }
    }

    fn code(&mut self, at: usize, rest: &'a str) -> usize {
        let len = run_len(rest, '`');
        // 第一個反引號被跳脫時，剩下的長度不一定登記過。
        let runs = self.ticks.get(&len).map_or(&[][..], Vec::as_slice);
        let Some(&end) = runs.get(runs.partition_point(|p| *p <= at)) else {
            self.tokens.push(Token::Text(&rest[..len]));
            return len;
        };
        let body = self.text[at + len..end].replace('\n', " ");
        let trimmed = body.strip_prefix(' ').and_then(|b| b.strip_suffix(' ')).filter(|b| !b.trim().is_empty());
        self.tokens.push(Token::Code(trimmed.unwrap_or(&body).to_string()));
        end + len - at
    }

    fn run(&mut self, at: usize, rest: &str) -> usize {
        let marker = if rest.starts_with('*') { '*' } else { '_' };
        let len = run_len(rest, marker);
        let before = self.text[..at].chars().next_back().unwrap_or(' ');
        let after = rest[len..].chars().next().unwrap_or(' ');
        let (opens, closes) = (flanks(before, after), flanks(after, before));
        let (can_open, can_close) = if marker == '*' {
            (opens, closes)
        } else {
            (opens && (!closes || is_punctuation(before)), closes && (!opens || is_punctuation(after)))
        };
        self.delims.push(self.tokens.len());
        self.tokens.push(Token::Run(Run { marker, left: len, len, can_open, can_close, closes: (0, 0), opens: (0, 0) }));
        len
    }

    fn open_bracket(&mut self, text: &'static str, image: bool) -> usize {
        if self.brackets.len() >= MAX_BRACKETS {
            return 0;
        }
        self.brackets.push(Bracket { token: self.tokens.len(), delims: self.delims.len(), image, active: true });
        self.tokens.push(Token::Text(text));
        text.len()
    }

    /// `](網址)`：顯示成 `文字 (網址)`；文字就是網址時只顯示一次。
    fn close_bracket(&mut self, at: usize) -> usize {
        let Some(open) = self.brackets.pop() else { return 0 };
        let Some(link) = open.active.then(|| destination(&self.text[at + 1..])).flatten() else { return 0 };
        let shown = !self.label_is(open.token + 1, "");
        if !shown && link.url.is_empty() {
            return 0;
        }
        self.tokens[open.token] = Token::Text("");
        let kept = self.replaced.partition_point(|(token, _)| *token < open.token);
        for (token, source) in self.replaced.drain(kept..) {
            self.tokens[token] = Token::Text(source);
        }
        if open.image {
            // 替代文字原樣顯示，不套用樣式。
            self.delims.truncate(open.delims);
        } else {
            self.pair(open.delims);
            // 連結內不能再有連結。
            self.brackets.iter_mut().filter(|b| !b.image).for_each(|b| b.active = false);
        }
        if let Some(only) = link.address().filter(|a| !open.image && shown && self.label_is(open.token, a.label)) {
            // 文字就是網址：只顯示一次，不套用文字的樣式。
            self.tokens.truncate(open.token);
            self.tokens.push(Token::Text(only.shown));
        } else if link.url.is_empty() || open.image || !self.label_is(open.token, link.url) {
            for part in [if shown { " (" } else { "" }, link.url, if shown { ")" } else { "" }] {
                self.tokens.push(Token::Text(part));
            }
        }
        if let Some(title) = link.title {
            for part in [" (", title, ")"] {
                self.tokens.push(Token::Text(part));
            }
        }
        1 + link.len
    }

    /// 從第 `token` 個起要顯示的文字是否就是 `want`。
    fn label_is(&self, token: usize, mut want: &str) -> bool {
        for t in &self.tokens[token..] {
            let rest = match t {
                Token::Text(s) => want.strip_prefix(s),
                Token::Code(s) => want.strip_prefix(s.as_str()),
                Token::Run(run) if run.left == 0 => Some(want),
                Token::Run(run) => Some(want).filter(|w| run_len(w, run.marker) >= run.left).map(|w| &w[run.left..]),
            };
            let Some(rest) = rest else { return false };
            want = rest;
        }
        want.is_empty()
    }

    /// `<網址>` 去掉角括號；HTML 標籤與註解整段原樣顯示，其中的 `*`、`_` 不是樣式。
    fn angle(&mut self, rest: &'a str) -> usize {
        let Some(end) = rest[1..].find(['<', '>', '\n']).map(|i| i + 1).filter(|i| rest[*i..].starts_with('>')) else {
            return 0;
        };
        let inner = &rest[1..end];
        if inner.starts_with(WWW) {
            return 0;
        }
        let scheme = inner.split_once(':').is_some_and(|(s, _)| s.len() > 1 && s.bytes().all(|b| b.is_ascii_alphanumeric()));
        if (scheme || inner.contains('@')) && !inner.contains(char::is_whitespace) {
            self.tokens.push(Token::Text(inner));
        } else if inner.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?')) {
            self.tokens.push(Token::Text(&rest[..=end]));
        } else {
            return 0;
        }
        end + 1
    }

    /// 沒有角括號的網址：其中的 `*`、`_` 不是樣式。
    fn bare_url(&mut self, at: usize, rest: &'a str) -> usize {
        let scheme = ["https://", "http://"].into_iter().find(|s| rest.starts_with(s));
        let boundary = !self.text[..at].ends_with(|c: char| c.is_ascii_alphanumeric());
        let Some(scheme) = scheme.filter(|_| boundary) else { return 0 };
        self.enter_address(at, rest);
        let url = address(rest);
        if url.len() <= scheme.len() {
            return 0;
        }
        self.tokens.push(Token::Text(url));
        url.len()
    }

    /// `www.` 開頭的網址補上 `http://`。
    fn www(&mut self, at: usize, rest: &'a str) -> usize {
        let host = rest.strip_prefix(WWW).is_some_and(|h| h.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-'));
        let before = &self.text[..at];
        let inside = before.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '@') || before.ends_with("://");
        if !host || inside || at < self.address_end {
            return 0;
        }
        let url = address(rest);
        self.enter_address(at, rest);
        self.replaced.push((self.tokens.len(), ""));
        self.tokens.push(Token::Text("http://"));
        self.tokens.push(Token::Text(url));
        url.len()
    }

    fn enter_address(&mut self, at: usize, rest: &str) {
        // 同一串文字只找一次結尾，處理時間才會與長度成正比。
        if at >= self.address_end {
            self.address_end = at + rest.find(|c: char| c.is_whitespace() || c == '<').unwrap_or(rest.len());
        }
    }

    /// `&nbsp;` 與它的數字寫法顯示為空白；其他 HTML 實體原樣顯示。
    fn space(&mut self, rest: &'a str) -> usize {
        let Some(len) = non_breaking_space(rest) else { return 0 };
        self.replaced.push((self.tokens.len(), &rest[..len]));
        self.tokens.push(Token::Text(" "));
        len
    }

    /// 配對 `delims[bottom..]`，完成後移除。
    fn pair(&mut self, bottom: usize) {
        let delims = self.delims.split_off(bottom);
        // 尚可當開頭的 run（堆疊），以及每種結尾已確定找不到開頭的堆疊高度。
        let mut openers: Vec<usize> = Vec::new();
        let mut floor: HashMap<(char, bool, usize), usize> = HashMap::new();
        for token in delims {
            loop {
                let Token::Run(closer) = &self.tokens[token] else { break };
                if !closer.can_close || closer.left == 0 {
                    break;
                }
                let key = (closer.marker, closer.can_open, closer.len % 3);
                let low = floor.get(&key).copied().unwrap_or(0).min(openers.len());
                let found = (low..openers.len()).rev().find(|i| {
                    matches!(&self.tokens[openers[*i]], Token::Run(opener) if matches(opener, closer))
                });
                let Some(i) = found else {
                    floor.insert(key, openers.len());
                    break;
                };
                openers.truncate(i + 1);
                floor.values_mut().for_each(|f| *f = (*f).min(i));
                if self.link_runs(openers[i], token) {
                    openers.pop();
                }
            }
            if matches!(&self.tokens[token], Token::Run(run) if run.can_open && run.left > 0) {
                openers.push(token);
            }
        }
    }

    /// 配對一次；回傳開頭那串是否已用完。
    fn link_runs(&mut self, open: usize, close: usize) -> bool {
        let left = |t: &Token| if let Token::Run(run) = t { run.left } else { 0 };
        let used = if left(&self.tokens[open]) >= 2 && left(&self.tokens[close]) >= 2 { 2 } else { 1 };
        let add = |levels: &mut (usize, usize)| if used == 2 { levels.0 += 1 } else { levels.1 += 1 };
        if let Token::Run(run) = &mut self.tokens[close] {
            run.left -= used;
            add(&mut run.closes);
        }
        let Token::Run(run) = &mut self.tokens[open] else { return true };
        run.left -= used;
        add(&mut run.opens);
        run.left == 0
    }

    fn render(self, base: Style) -> Row {
        let mut row = Row::new();
        let (mut bold, mut italic) = (0usize, 0usize);
        for token in self.tokens {
            let style = |bold: usize, italic: usize| Style { bold: base.bold || bold > 0, italic: base.italic || italic > 0, ..base };
            match token {
                Token::Text(text) => push(&mut row, text, style(bold, italic)),
                Token::Code(text) => push(&mut row, &text, code_style(style(bold, italic))),
                Token::Run(run) => {
                    bold -= run.closes.0;
                    italic -= run.closes.1;
                    push(&mut row, &run.marker.to_string().repeat(run.left), style(bold, italic));
                    bold += run.opens.0;
                    italic += run.opens.1;
                }
            }
        }
        row
    }
}

/// `rest` 開頭的網址；不含結尾的標點與 HTML 實體。
fn address(rest: &str) -> &str {
    let end = rest.find(|c: char| !c.is_ascii_graphic() || "<>`\"|\\[]()".contains(c)).unwrap_or(rest.len());
    let mut url = &rest[..end];
    loop {
        let trimmed = url.trim_end_matches(['?', '!', '.', ',', ':', ';', '*', '_', '~', '\'']);
        let entity = url[trimmed.len()..].starts_with(';').then(|| trimmed.trim_end_matches(|c: char| c.is_ascii_alphanumeric()));
        match entity.and_then(|e| e.strip_suffix('&')).filter(|e| e.len() + 1 < trimmed.len()) {
            Some(before) => url = before,
            None => return trimmed,
        }
    }
}

/// 開頭是不換行空白的 HTML 實體時，回傳它的長度。
fn non_breaking_space(text: &str) -> Option<usize> {
    /// 數字寫法可以補 0；限制長度讓每次嘗試的時間固定。
    const MAX_LEN: usize = 12;
    if text.starts_with("&nbsp;") {
        return Some("&nbsp;".len());
    }
    let end = text.bytes().take(MAX_LEN).position(|b| b == b';')?;
    let digits = text[..end].strip_prefix("&#")?;
    let (digits, radix) = digits.strip_prefix(['x', 'X']).map_or((digits, 10), |hex| (hex, 16));
    // `from_str_radix` 接受正號，但那不是實體的寫法。
    let code = Some(digits).filter(|d| !d.starts_with('+')).map(|d| u32::from_str_radix(d, radix))?;
    (code == Ok(0xa0)).then_some(end + 1)
}

/// `inner` 側是文字、可以在這一側開始（或結束）樣式。中文與中文標點視為詞的邊界，
/// 因此 `**粗體。**後面` 也能配對（與 Claude Code 相同）。
fn flanks(outer: char, inner: char) -> bool {
    let boundary = |c: char| c.is_whitespace() || is_punctuation(c) || !c.is_ascii();
    !inner.is_whitespace() && (!is_punctuation(inner) || boundary(outer))
}

fn is_punctuation(c: char) -> bool {
    c.is_ascii_punctuation() || (!c.is_ascii() && !c.is_alphanumeric() && !c.is_whitespace())
}

/// CommonMark 的配對條件，含「3 的倍數」規則。
fn matches(opener: &Run, closer: &Run) -> bool {
    let both = opener.can_close || closer.can_open;
    opener.marker == closer.marker
        && !(both && (opener.len + closer.len) % 3 == 0 && !(opener.len % 3 == 0 && closer.len % 3 == 0))
}

struct Destination<'a> {
    url: &'a str,
    /// 含引號的標題。
    title: Option<&'a str>,
    len: usize,
}

/// 連結文字是 `label` 時，只顯示 `shown`。
struct Address<'a> {
    label: &'a str,
    shown: &'a str,
}

impl<'a> Destination<'a> {
    /// 省略 `http://`、`https://` 的文字改為顯示完整網址；電子郵件不顯示 `mailto:`。
    fn address(&self) -> Option<Address<'a>> {
        if let Some(mail) = self.url.strip_prefix("mailto:") {
            return Some(Address { label: mail, shown: mail });
        }
        let label = self.url.strip_prefix("http://").or_else(|| self.url.strip_prefix("https://"))?;
        Some(Address { label, shown: self.url })
    }
}

/// 網址與標題之間的空白。
const BLANKS: [char; 3] = [' ', '\t', '\n'];

/// 解析 `(網址 "標題")`；`text` 從 `(` 開始。
fn destination(text: &str) -> Option<Destination<'_>> {
    let body = text.strip_prefix('(')?;
    let start = body.len() - body.trim_start_matches(BLANKS).len();
    let rest = &body[start..];
    let (url, used) = if let Some(inner) = rest.strip_prefix('<') {
        let end = inner.find(['<', '>', '\n']).filter(|i| inner[*i..].starts_with('>'))?;
        (&inner[..end], end + 2)
    } else {
        let end = bare_destination(rest)?;
        (&rest[..end], end)
    };
    let after = &rest[used..];
    let spaces = after.len() - after.trim_start_matches(BLANKS).len();
    let mut tail = &after[spaces..];
    let mut title = None;
    if spaces > 0 && tail.starts_with(['"', '\'']) {
        let quote = &tail[..1];
        let end = tail[1..].find(quote)? + 2;
        title = Some(&tail[..end]);
        tail = tail[end..].trim_start_matches(BLANKS);
    }
    let tail = tail.strip_prefix(')')?;
    Some(Destination { url, title, len: text.len() - tail.len() })
}

/// 沒有角括號的網址：到空白或沒有配對的 `)` 為止。
fn bare_destination(text: &str) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' if depth == MAX_PARENS => return None,
            '(' => depth += 1,
            ')' if depth == 0 => return Some(i),
            ')' => depth -= 1,
            c if c.is_whitespace() => return (depth == 0).then_some(i),
            _ => {}
        }
    }
    None
}
