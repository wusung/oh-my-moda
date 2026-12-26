//! Bash 命令斷詞（D-140）：輸出每個字詞的內容與每一段的引號種類。
//!
//! ommd 以 bash 執行命令，沒有 bash 時用 `sh`（D-225）；只接受 dash 與 bash 結果相同的語法，
//! 其餘一律回 `Err(Unsupported)`，呼叫端必須視為無法分類、不得放行。
//! [`split_words`] 只認單一簡單命令；[`home_word`] 另認 `$HOME`，供唯讀判定複核單一字詞（D-172）。
//! [`last_command`] 另認管線與 `&&`、`||`、`;`、`&`、換行，只取最後一個命令，不可用於放行判斷。

/// 一段文字的引號種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quote {
    /// 未加引號：`*`、`?`、`[`、開頭的 `~` 仍有特殊意義。
    None,
    /// 未加引號的 `\x`：`x` 為一般文字。
    Escaped,
    Single,
    Double,
}

/// 字詞中引號種類相同的一段；`text` 為 shell 去除引號後的內容。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub text: String,
    pub quote: Quote,
}

/// 一個字詞；相鄰的引號段屬於同一個字詞。空引號（`""`）也是一段。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Word {
    pub segments: Vec<Segment>,
}

impl Word {
    /// shell 去除引號後的內容（未展開萬用字元與 `~`）。
    pub fn text(&self) -> String {
        self.segments.iter().map(|s| s.text.as_str()).collect()
    }

    /// 接上一個未加引號（或以反斜線跳脫）的字元。
    fn push(&mut self, c: char, quote: Quote) {
        match self.segments.last_mut() {
            Some(s) if s.quote == quote => s.text.push(c),
            _ => self.segments.push(Segment { text: c.to_string(), quote }),
        }
    }
}

/// 無法確定 shell 會如何解讀的語法；內容為原因（供除錯）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported(pub &'static str);

type Chars<'a> = std::str::Chars<'a>;

/// 換行與 Tab 以外的 ASCII 控制字元：各 shell 的處理不同。
fn is_control(c: char) -> bool {
    c.is_ascii_control() && c != '\n' && c != '\t'
}

fn single_quoted(chars: &mut Chars) -> Result<String, Unsupported> {
    let mut text = String::new();
    loop {
        match chars.next() {
            None => return Err(Unsupported("unclosed quote")),
            Some('\'') => return Ok(text),
            Some(c) if is_control(c) => return Err(Unsupported("control character")),
            Some(c) => text.push(c),
        }
    }
}

/// 雙引號內反斜線只跳脫 `$`、反引號、`"`、`\`；其他字元前的反斜線保留。
fn double_quoted(chars: &mut Chars, home: Option<&str>) -> Result<String, Unsupported> {
    let mut text = String::new();
    loop {
        match chars.next() {
            None => return Err(Unsupported("unclosed quote")),
            Some('"') => return Ok(text),
            Some('$') if home.is_some() => text.push_str(home_value(chars, home)?),
            Some('$' | '`') => return Err(Unsupported("expansion")),
            Some('\\') => match chars.next() {
                None => return Err(Unsupported("unclosed quote")),
                Some('\n') => return Err(Unsupported("line continuation")),
                Some(c) if is_control(c) => return Err(Unsupported("control character")),
                Some(c @ ('$' | '`' | '"' | '\\')) => text.push(c),
                Some(c) => text.extend(['\\', c]),
            },
            Some(c) if is_control(c) => return Err(Unsupported("control character")),
            Some(c) => text.push(c),
        }
    }
}

/// `$` 之後恰為 `HOME` 時回傳它的值。
fn home_value<'h>(chars: &mut Chars, home: Option<&'h str>) -> Result<&'h str, Unsupported> {
    let rest = chars.as_str().strip_prefix("HOME").filter(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'));
    let (Some(rest), Some(home)) = (rest, home) else { return Err(Unsupported("expansion")) };
    *chars = rest.chars();
    Ok(home)
}

/// 單一字詞；`$HOME` 換成 `home`，視為一般文字（未加引號時記為 [`Quote::Escaped`]）。
/// 呼叫端須確認 `home` 不含空白與萬用字元，否則 shell 會再切開。
pub fn home_word(text: &str, home: &str) -> Result<Word, Unsupported> {
    let mut words = scan(text, false, Some(home))?;
    match (words.pop(), words.is_empty()) {
        (Some(word), true) => Ok(word),
        _ => Err(Unsupported("not a single word")),
    }
}

/// 將單一簡單命令斷詞。字詞只以空格與 Tab 分隔（其他 Unicode 空白是一般字元）。
pub fn split_words(command: &str) -> Result<Vec<Word>, Unsupported> {
    scan(command, false, None)
}

/// 管線或複合命令中最後一個命令的字詞（SA-314）；結尾的分隔符號不算。
pub fn last_command(command: &str) -> Result<Vec<Word>, Unsupported> {
    scan(command, true, None)
}

/// `last_only`：遇到命令分隔符號時改為重新收集下一個命令，而不是回報不支援。
fn scan(command: &str, last_only: bool, home: Option<&str>) -> Result<Vec<Word>, Unsupported> {
    let mut words = Vec::new();
    let mut current: Option<Word> = None;
    let mut separated = false;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        if last_only && matches!(c, '|' | '&' | ';' | '\n') {
            words.extend(current.take());
            separated = true;
            continue;
        }
        if separated && !matches!(c, ' ' | '\t') {
            words.clear();
            separated = false;
        }
        let quoted = match c {
            ' ' | '\t' => {
                words.extend(current.take());
                continue;
            }
            '#' if current.is_none() => return Err(Unsupported("comment")),
            '|' | '&' | ';' | '<' | '>' | '(' | ')' | '{' | '}' | '\n' => return Err(Unsupported("operator")),
            '$' if home.is_some() => Segment { text: home_value(&mut chars, home)?.to_string(), quote: Quote::Escaped },
            '$' | '`' => return Err(Unsupported("expansion")),
            c if is_control(c) => return Err(Unsupported("control character")),
            '\'' => Segment { text: single_quoted(&mut chars)?, quote: Quote::Single },
            '"' => Segment { text: double_quoted(&mut chars, home)?, quote: Quote::Double },
            '\\' => match chars.next() {
                None => return Err(Unsupported("trailing backslash")),
                Some('\n') => return Err(Unsupported("line continuation")),
                Some(c) if is_control(c) => return Err(Unsupported("control character")),
                Some(c) => {
                    current.get_or_insert_default().push(c, Quote::Escaped);
                    continue;
                }
            },
            c => {
                current.get_or_insert_default().push(c, Quote::None);
                continue;
            }
        };
        current.get_or_insert_default().segments.push(quoted);
    }
    words.extend(current);
    Ok(words)
}

#[cfg(test)]
mod tests;
