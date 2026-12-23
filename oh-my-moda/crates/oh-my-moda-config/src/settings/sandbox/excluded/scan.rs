//! 依原文切出各段命令；遇到不在 FR-073-04 允許範圍內的寫法就放棄。
//!
//! 不用 `bash_script` 的字詞：比對需要原文（空白數量、是否加引號、重新導向的寫法），那裡沒有保留。

const BLANKS: [char; 2] = [' ', '\t'];

pub(super) struct Word {
    start: usize,
    /// 去掉引號後的文字；變數保留原本的寫法。
    pub value: String,
    /// 沒有引號。
    pub bare: bool,
    /// 沒有變數、萬用字元與 `~`：執行時就是 `value`。
    pub literal: bool,
}

/// 連接符號之間的一段命令。
pub(super) struct Segment<'a> {
    /// 從命令開頭到本段結尾。
    text: &'a str,
    pub words: Vec<Word>,
    /// 標準輸入來自管線。
    pub piped: bool,
}

impl<'a> Segment<'a> {
    /// 從第 `i` 個字詞到本段結尾的原文。
    pub fn text_from(&self, i: usize) -> &'a str {
        &self.text[self.words[i].start..]
    }
}

/// 各段命令；`None` 代表含有不允許或看不懂的寫法。
pub(super) fn segments(command: &str) -> Option<Vec<Segment<'_>>> {
    // 命令替換在單引號內也算（比照 Claude Code）。
    let odd = |c: char| c == '`' || (c.is_control() && !matches!(c, '\t' | '\n'));
    let brace = command.match_indices("${").any(|(i, _)| crate::bash_script::is_brace_substitution(&command[i..]));
    if command.contains("$(") || brace || command.contains(odd) {
        return None;
    }
    let mut scanner = Scanner { text: command, pos: 0 };
    let (mut out, mut words) = (Vec::new(), Vec::new());
    let mut unfinished = false; // 前面是 `&&`、`||`、`|`，後面必須還有命令
    let mut piped = false;
    loop {
        scanner.skip_blanks();
        let end = scanner.pos;
        let operator = scanner.operator();
        if operator.is_none() && !scanner.rest().is_empty() {
            scanner.word_or_redirect(&mut words)?;
            continue;
        }
        if !words.is_empty() {
            out.push(Segment { text: command[..end].trim_end_matches(BLANKS), words: std::mem::take(&mut words), piped });
            (unfinished, piped) = (false, false);
        } else if operator.is_some_and(|op| op != "\n") {
            return None;
        }
        match operator {
            Some(op) => {
                piped |= matches!(op, "|" | "|&"); // 之後可以換行
                unfinished |= piped || matches!(op, "&&" | "||");
            }
            None => return (!unfinished && !out.is_empty()).then_some(out),
        }
    }
}

struct Scanner<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn take(&mut self, len: usize) -> &'a str {
        let taken = &self.rest()[..len];
        self.pos += len;
        taken
    }

    fn skip_blanks(&mut self) {
        self.pos += self.rest().len() - self.rest().trim_start_matches(BLANKS).len();
    }

    /// `&>` 是重新導向，不是連接符號。
    fn operator(&mut self) -> Option<&'static str> {
        let op = ["&&", "||", "|&", "|", ";", "&", "\n"].into_iter().find(|op| self.rest().starts_with(op))?;
        if self.rest().starts_with("&>") {
            return None;
        }
        self.pos += op.len();
        Some(op)
    }

    fn word_or_redirect(&mut self, words: &mut Vec<Word>) -> Option<()> {
        let start = self.pos;
        let digits = self.rest().len() - self.rest().trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if self.rest()[digits..].starts_with('>') {
            // 只接受單一數字：`sh` 不把 `12>&1` 的 `12` 當成檔案描述子
            return (digits <= 1 && !words.is_empty()).then(|| self.pos += digits).and_then(|()| self.copy_descriptor());
        }
        let mut word = Word { start, value: String::new(), bare: true, literal: true };
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\n' | ';' | '|' | '&' => break,
                '>' => break, // 緊接在字詞後的 `>&2`，由下一輪處理
                '<' | '(' | ')' | '{' | '}' | '\\' => return None,
                '#' if self.pos == start => return None,
                '\'' => {
                    word.bare = false;
                    self.pos += 1;
                    let len = self.rest().find('\'')?;
                    word.value.push_str(self.take(len));
                    self.pos += 1;
                }
                '"' => self.double_quoted(&mut word)?,
                '$' => self.variable(&mut word)?,
                _ => {
                    let tilde = c == '~' && (word.value.is_empty() || word.value.ends_with(['=', ':']));
                    word.literal &= !(tilde || matches!(c, '*' | '?' | '['));
                    word.value.push_str(self.take(c.len_utf8()));
                }
            }
        }
        if self.pos == start {
            return None; // `&>`：沒有前進，繼續會是無窮迴圈
        }
        words.push(word);
        Some(())
    }

    /// `>&1`：只複製檔案描述子，之後必須結束或接空白、連接符號。
    fn copy_descriptor(&mut self) -> Option<()> {
        let mut rest = self.rest().strip_prefix(">&")?.chars();
        let copies = rest.next()?.is_ascii_digit() && matches!(rest.next(), None | Some(' ' | '\t' | '\n' | ';' | '|' | '&'));
        copies.then(|| self.pos += 3)
    }

    fn double_quoted(&mut self, word: &mut Word) -> Option<()> {
        word.bare = false;
        self.pos += 1;
        loop {
            match self.peek()? {
                '"' => {
                    self.pos += 1;
                    return Some(());
                }
                '$' => self.variable(word)?,
                '\\' => {
                    self.pos += 1;
                    let next = self.peek()?;
                    // 其他字元前的反斜線會保留；行末的則是接續下一行
                    match next {
                        '"' | '\\' | '$' => {}
                        '\n' => return None,
                        _ => word.value.push('\\'),
                    }
                    word.value.push_str(self.take(next.len_utf8()));
                }
                c => word.value.push_str(self.take(c.len_utf8())),
            }
        }
    }

    /// `$X`、`$1`、`$@`、`$?`、`${X}`、`${X:-a}`、`${X/a/b}`；其他展開都不接受。
    fn variable(&mut self, word: &mut Word) -> Option<()> {
        let after = &self.rest()[1..];
        let len = match after.strip_prefix('{') {
            Some(body) => {
                let body = &body[..body.find('}')?];
                let tail = &body[parameter(body)?..];
                let plain = |c: char| c.is_ascii_alphanumeric() || "_-./,:=+%".contains(c);
                if !(tail.is_empty() || tail.starts_with(":-") || tail.starts_with('/')) || !tail.chars().all(plain) {
                    return None;
                }
                body.len() + 2
            }
            None => parameter(after)?,
        };
        word.literal = false;
        word.value.push_str(self.take(len + 1));
        Some(())
    }
}

/// 開頭的變數名稱或 `1`、`@`、`?` 的長度。
fn parameter(text: &str) -> Option<usize> {
    let first = text.chars().next()?;
    if first.is_ascii_digit() || matches!(first, '@' | '?') {
        return Some(1);
    }
    let name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    name(first).then(|| text.len() - text.trim_start_matches(name).len())
}
