//! 提問卡的狀態與按鍵規則；不碰終端。規則取自 Claude Code 2.1.357 實測。

use super::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    /// 選項數，不含自填列。
    pub options: usize,
    pub multi: bool,
}

/// 一題目前的作答。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// `0..options` 是選項，`options` 是自填列，`options + 1` 是 Submit／Next 列（多選才有）。
    pub cursor: usize,
    /// 長度 `options + 1`，最後一個是自填列。
    pub picked: Vec<bool>,
    /// 自填文字；選了別的選項之前都保留。
    pub text: String,
    /// 自填文字的游標，以字元計。
    pub caret: usize,
}

/// 一題的答案；自填是空白時 `text` 為 `None`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    pub options: Vec<usize>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub questions: Vec<Question>,
    pub entries: Vec<Entry>,
    /// 目前的題目；等於題數時是審閱頁。
    pub tab: usize,
    /// 審閱頁的游標：0 是送出，1 是取消。
    pub review_cursor: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Submit,
    Cancel,
}

impl Card {
    pub fn new(questions: Vec<Question>) -> Self {
        let entries = questions
            .iter()
            .map(|q| Entry { cursor: 0, picked: vec![false; q.options + 1], text: String::new(), caret: 0 })
            .collect();
        Self { questions, entries, tab: 0, review_cursor: 0 }
    }

    /// 超過一題才有審閱頁。
    pub fn has_review(&self) -> bool {
        self.questions.len() > 1
    }

    pub fn on_review(&self) -> bool {
        self.tab >= self.questions.len()
    }

    pub fn press(&mut self, key: Key) -> Outcome {
        if key == Key::Cancel {
            return Outcome::Cancel;
        }
        if self.on_review() {
            return self.press_review(key);
        }
        let question = self.questions[self.tab];
        let entry = &mut self.entries[self.tab];
        let done = match key {
            Key::Up => entry.step(question, false),
            Key::Down => entry.step(question, true),
            Key::Left | Key::Right => {
                self.sideways(key == Key::Right);
                false
            }
            Key::Enter => entry.enter(question),
            Key::Backspace => entry.backspace(question),
            Key::Char(c) => entry.character(question, c),
            Key::Paste(text) => entry.write(question, &text),
            Key::Cancel | Key::Other => false,
        };
        if !done {
            return Outcome::Continue;
        }
        if !self.has_review() {
            return Outcome::Submit;
        }
        self.go(self.tab + 1);
        Outcome::Continue
    }

    /// 這一題的答案；選項依顯示順序。
    pub fn chosen(&self, question: usize) -> Chosen {
        let other = self.questions[question].options;
        let entry = &self.entries[question];
        let text = entry.text.trim();
        Chosen {
            options: (0..other).filter(|&i| entry.picked[i]).collect(),
            text: (entry.picked[other] && !text.is_empty()).then(|| text.to_string()),
        }
    }

    fn go(&mut self, tab: usize) {
        self.tab = tab;
        self.review_cursor = 0;
    }

    /// 自填列有文字時移動文字游標；否則切換分頁，或在只有一題多選時跳到 Submit 列。
    fn sideways(&mut self, right: bool) {
        let question = self.questions[self.tab];
        let review = self.has_review();
        let entry = &mut self.entries[self.tab];
        if entry.cursor == question.options && !entry.text.is_empty() {
            entry.caret = if right { (entry.caret + 1).min(entry.text.chars().count()) } else { entry.caret.saturating_sub(1) };
        } else if review {
            let tab = if right { self.tab + 1 } else { self.tab.saturating_sub(1) };
            if tab != self.tab {
                self.go(tab);
            }
        } else if question.multi && right {
            entry.cursor = question.options + 1;
        }
    }

    fn press_review(&mut self, key: Key) -> Outcome {
        let row = match key {
            Key::Up | Key::Down => {
                self.review_cursor = 1 - self.review_cursor;
                return Outcome::Continue;
            }
            Key::Left => {
                self.go(self.questions.len() - 1);
                return Outcome::Continue;
            }
            Key::Enter => self.review_cursor,
            Key::Char('1') => 0,
            Key::Char('2') => 1,
            _ => return Outcome::Continue,
        };
        if row == 0 { Outcome::Submit } else { Outcome::Cancel }
    }
}

/// 按鍵的處理；回傳 `true` 表示完成這一題。
impl Entry {
    fn step(&mut self, question: Question, down: bool) -> bool {
        let rows = question.options + if question.multi { 2 } else { 1 };
        self.cursor = (self.cursor + if down { 1 } else { rows - 1 }) % rows;
        false
    }

    fn enter(&mut self, question: Question) -> bool {
        let other = question.options;
        match (question.multi, self.cursor) {
            (true, row) if row > other => return true,
            (true, row) if row == other => self.cursor += 1,
            (true, row) => self.toggle(row),
            (false, row) if row < other => return self.choose(row),
            (false, _) if self.text.trim().is_empty() => {}
            (false, _) => {
                self.picked.fill(false);
                self.picked[other] = true;
                return true;
            }
        }
        false
    }

    fn character(&mut self, question: Question, c: char) -> bool {
        let other = question.options;
        if self.cursor != other {
            let row = c.to_digit(10).and_then(|d| (d as usize).checked_sub(1)).filter(|&row| row <= other);
            match row {
                Some(row) if question.multi => {
                    self.toggle(row);
                    return false;
                }
                Some(row) if row == other => {
                    self.cursor = other;
                    return false;
                }
                Some(row) => return self.choose(row),
                None if c == ' ' && question.multi && self.cursor < other => {
                    self.toggle(self.cursor);
                    return false;
                }
                None => {}
            }
        }
        self.write(question, c.encode_utf8(&mut [0; 4]))
    }

    /// 單選：選定一個選項，取代先前的選擇與自填。
    fn choose(&mut self, row: usize) -> bool {
        self.picked.fill(false);
        self.picked[row] = true;
        self.cursor = row;
        self.text.clear();
        self.caret = 0;
        true
    }

    fn toggle(&mut self, row: usize) {
        self.picked[row] = !self.picked[row];
    }

    /// 移到自填列並在文字游標處插入；多選時同時勾選。
    fn write(&mut self, question: Question, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        self.cursor = question.options;
        if question.multi {
            self.picked[question.options] = true;
        }
        self.text.insert_str(self.byte_at(self.caret), text);
        self.caret += text.chars().count();
        false
    }

    fn backspace(&mut self, question: Question) -> bool {
        if self.cursor == question.options && self.caret > 0 {
            self.caret -= 1;
            self.text.remove(self.byte_at(self.caret));
        }
        false
    }

    fn byte_at(&self, caret: usize) -> usize {
        self.text.char_indices().nth(caret).map_or(self.text.len(), |(i, _)| i)
    }
}

#[cfg(test)]
mod tests;
