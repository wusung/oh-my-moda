//! sed 腳本掃描器：只接受確認安全的指令，其餘（`e`、`w`、`W`、`r`、`R`、`s///e`、
//! `s///w`、`v`、不認得或各版本解讀不同的寫法）一律不安全。

use std::iter::Peekable;
use std::str::Chars;

/// 不帶參數的安全指令。
const PLAIN: &str = "=dDgGhHnNpPxzF";

/// `None` 表示看不懂或不安全。
type Scan = Option<()>;

struct Scanner<'a> {
    chars: Peekable<Chars<'a>>,
}

pub(super) fn is_safe(script: &str) -> bool {
    Scanner { chars: script.chars().peekable() }.script().is_some()
}

impl Scanner<'_> {
    fn eat(&mut self, c: char) -> bool {
        self.chars.next_if_eq(&c).is_some()
    }

    fn blanks(&mut self) {
        while self.chars.next_if(|c| matches!(c, ' ' | '\t')).is_some() {}
    }

    /// 讀過連續數字，回傳是否至少一位。
    fn digits(&mut self) -> bool {
        let mut any = false;
        while self.chars.next_if(char::is_ascii_digit).is_some() {
            any = true;
        }
        any
    }

    fn script(&mut self) -> Scan {
        loop {
            while self.chars.next_if(|c| matches!(c, ' ' | '\t' | '\n' | ';')).is_some() {}
            if self.chars.peek().is_none() {
                return Some(());
            }
            self.addresses()?;
            self.command()?;
        }
    }

    fn addresses(&mut self) -> Scan {
        if self.address()? {
            self.blanks();
            if self.eat(',') {
                self.blanks();
                if self.chars.next_if(|c| matches!(c, '+' | '~')).is_some() {
                    self.digits().then_some(())?;
                } else {
                    self.address()?.then_some(())?;
                }
            }
        }
        self.blanks();
        if self.eat('!') {
            self.blanks();
        }
        Some(())
    }

    /// 讀一個位址；`Some(false)` 表示這裡沒有位址。
    fn address(&mut self) -> Option<bool> {
        match self.chars.peek()? {
            '$' => {
                self.chars.next();
            }
            '0'..='9' => {
                self.digits();
                if self.eat('~') {
                    self.digits().then_some(())?;
                }
            }
            '/' | '\\' => {
                if self.chars.next() == Some('\\') {
                    let delimiter = self.delimiter()?;
                    self.regex(delimiter)?;
                } else {
                    self.regex('/')?;
                }
                while self.chars.next_if(|c| matches!(c, 'I' | 'M')).is_some() {}
            }
            _ => return Some(false),
        }
        Some(true)
    }

    fn command(&mut self) -> Scan {
        match self.chars.next()? {
            '{' => Some(()),
            '#' => {
                self.rest_of_line();
                Some(())
            }
            '}' => self.end(),
            c if PLAIN.contains(c) => self.end(),
            'q' | 'Q' | 'l' => {
                self.blanks();
                self.digits();
                self.end()
            }
            ':' | 'b' | 't' | 'T' => self.label(),
            'a' | 'i' | 'c' => self.text(),
            's' => {
                let delimiter = self.delimiter()?;
                self.regex(delimiter)?;
                self.until(delimiter)?;
                while self.chars.next_if(|c| matches!(c, 'g' | 'p' | 'i' | 'I' | 'm' | 'M' | '0'..='9')).is_some() {}
                self.end()
            }
            'y' => {
                let delimiter = self.delimiter()?;
                self.until(delimiter)?;
                self.until(delimiter)?;
                self.end()
            }
            _ => None,
        }
    }

    /// 指令結尾：`;`、換行、腳本結束，或留給下一輪處理的 `}`、`#`。
    fn end(&mut self) -> Scan {
        self.blanks();
        match self.chars.peek() {
            None | Some(';' | '\n' | '}' | '#') => Some(()),
            _ => None,
        }
    }

    /// 標籤只接受英數字與底線。各版本對標籤後的 `}` 解讀不同（標籤的一部分或區塊結尾），
    /// 只在其後沒有同一段的其他內容時接受，兩種解讀才都安全。
    fn label(&mut self) -> Scan {
        self.blanks();
        while self.chars.next_if(|c| c.is_ascii_alphanumeric() || *c == '_').is_some() {}
        let next = self.chars.clone().find(|c| !matches!(c, ' ' | '\t' | '}'));
        matches!(next, None | Some(';' | '\n')).then_some(())
    }

    /// `a`、`i`、`c` 的單行文字；含反斜線（續行、跳脫）時不接受。
    fn text(&mut self) -> Scan {
        self.blanks();
        let text = self.rest_of_line();
        (!text.is_empty() && !text.contains('\\')).then_some(())
    }

    fn rest_of_line(&mut self) -> String {
        let mut text = String::new();
        while let Some(c) = self.chars.next_if(|c| *c != '\n') {
            text.push(c);
        }
        text
    }

    /// 分隔字元只接受反斜線以外的 ASCII 標點。
    fn delimiter(&mut self) -> Option<char> {
        self.chars.next().filter(|c| c.is_ascii_punctuation() && *c != '\\')
    }

    /// 讀到未跳脫的 `delimiter`（取代字串與 `y` 的兩段）。
    fn until(&mut self, delimiter: char) -> Scan {
        loop {
            match self.chars.next()? {
                c if c == delimiter => return Some(()),
                '\\' => {
                    self.chars.next()?;
                }
                '\n' => return None,
                _ => {}
            }
        }
    }

    /// 讀到正規表示式結尾的 `delimiter`。方括號內的分隔字元與跳脫，各版本解讀不同，不接受。
    fn regex(&mut self, delimiter: char) -> Scan {
        loop {
            match self.chars.next()? {
                c if c == delimiter => return Some(()),
                '\\' => {
                    self.chars.next().filter(|c| *c != '\n')?;
                }
                '\n' => return None,
                '[' => self.bracket(delimiter)?,
                _ => {}
            }
        }
    }

    /// `[` 之後到對應的 `]`；開頭的 `]`（或 `^]`）是一般字元，`[:…:]` 等類別整段略過。
    fn bracket(&mut self, delimiter: char) -> Scan {
        if delimiter == '^' || delimiter == ']' {
            return None;
        }
        self.eat('^');
        self.eat(']');
        loop {
            match self.chars.next()? {
                ']' => return Some(()),
                '\n' => return None,
                c if c == delimiter => return None,
                '\\' => {
                    self.chars.next().filter(|c| c.is_ascii_alphanumeric() && *c != delimiter)?;
                }
                '[' => {
                    if let Some(kind) = self.chars.next_if(|c| matches!(c, ':' | '.' | '=')) {
                        self.class(kind, delimiter)?;
                    }
                }
                _ => {}
            }
        }
    }

    /// `[:name:]`、`[.x.]`、`[=x=]` 的其餘部分；名稱只接受英數字。
    fn class(&mut self, kind: char, delimiter: char) -> Scan {
        while self.chars.next_if(char::is_ascii_alphanumeric).is_some() {}
        (kind != delimiter && self.eat(kind) && self.eat(']')).then_some(())
    }
}
