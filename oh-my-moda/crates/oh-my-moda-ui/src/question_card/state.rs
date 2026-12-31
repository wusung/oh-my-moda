//! 提問卡的狀態與按鍵邏輯（純函式，不碰終端）。
//! 對照 Claude Code 2.1.357 實測：`cc-2.1.357-screens.txt` 各情境。

/// 單一題目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub options: usize,
    pub multi: bool,
}

/// 一題目前的作答。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// 0..options 為選項；options 為自填列；options+1 為 Submit／Next 列（只有多選有）。
    pub cursor: usize,
    /// 長度 options + 1，最後一個是自填列。
    pub picked: Vec<bool>,
    pub text: String,
    /// 自填文字的游標，以字元計。
    pub caret: usize,
}

/// 提問卡。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub questions: Vec<Question>,
    pub entries: Vec<Entry>,
    /// 目前分頁（題目索引）；等於 questions.len() 時在審閱頁。
    pub tab: usize,
    pub review_cursor: usize,
}

/// 按鍵處理結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// 繼續畫同一張卡。
    Continue,
    /// 送出（只有一題時完成）。
    Submit,
    /// 中斷（Esc / Ctrl+C / Ctrl+D / 審閱頁的 Cancel）。
    Cancel,
}

/// 一題的作答結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    pub options: Vec<usize>,
    pub text: Option<String>,
}

impl Card {
    pub fn new(questions: Vec<Question>) -> Self {
        let entries = questions
            .iter()
            .map(|q| {
                let len = if q.multi { q.options + 2 } else { q.options + 1 };
                Entry {
                    cursor: 0,
                    picked: vec![false; len],
                    text: String::new(),
                    caret: 0,
                }
            })
            .collect();
        Self {
            questions,
            entries,
            tab: 0,
            review_cursor: 0,
        }
    }

    /// 是否有審閱頁（題數 > 1）。
    pub fn has_review(&self) -> bool {
        self.questions.len() > 1
    }

    /// 是否在審閱頁。
    pub fn on_review(&self) -> bool {
        self.tab == self.questions.len()
    }

    /// 處理一個按鍵，回傳結果。
    pub fn press(&mut self, key: super::Key) -> Outcome {
        if self.on_review() {
            return self.review_press(key);
        }
        let q_index = self.tab;
        let options = self.questions[q_index].options;
        let multi = self.questions[q_index].multi;
        let has_review = self.has_review();
        let qlen = self.questions.len();

        match key {
            super::Key::Up | super::Key::Down => {
                let entry = &mut self.entries[q_index];
                Self::move_cursor(key, options, multi, entry);
                Outcome::Continue
            }
            super::Key::Left | super::Key::Right => {
                if has_review {
                    match key {
                        super::Key::Left => {
                            if self.tab > 0 {
                                self.tab -= 1;
                            }
                        }
                        super::Key::Right => {
                            if self.tab < qlen {
                                self.tab += 1;
                            }
                        }
                        _ => {}
                    }
                } else if multi && key == super::Key::Right {
                    let entry = &mut self.entries[q_index];
                    entry.cursor = options + 1;
                }
                Outcome::Continue
            }
            super::Key::Enter => {
                let done = {
                    let entry = &mut self.entries[q_index];
                    let on_fill = entry.cursor == options;
                    let on_submit = multi && entry.cursor == options + 1;
                    Self::enter_press(entry, on_fill, on_submit, multi, options)
                };
                if done {
                    if self.questions.len() == 1 {
                        Outcome::Submit
                    } else {
                        self.tab += 1;
                        Outcome::Continue
                    }
                } else {
                    Outcome::Continue
                }
            }
            super::Key::Backspace => {
                let entry = &mut self.entries[q_index];
                if entry.cursor == options {
                    entry.text.clear();
                    entry.caret = 0;
                }
                Outcome::Continue
            }
            super::Key::Char(c) => {
                let entry = &mut self.entries[q_index];
                if entry.cursor == options {
                    Self::insert_char(entry, c);
                } else if multi && c == ' ' {
                    // 多選選項：Space 切換游標所在的項目（與 Enter 相同）。
                    entry.picked[entry.cursor] = !entry.picked[entry.cursor];
                } else if multi {
                    entry.picked[options] = true;
                    entry.cursor = options;
                    Self::insert_char(entry, c);
                }
                Outcome::Continue
            }
            super::Key::Digit(d) => {
                let done = {
                    let entry = &mut self.entries[q_index];
                    if entry.cursor == options {
                        Self::insert_char(entry, char::from_digit(d as u32, 10).unwrap_or('0'));
                        false
                    } else if multi {
                        let idx = (d as usize).saturating_sub(1);
                        if idx < options {
                            entry.picked[idx] = !entry.picked[idx];
                        }
                        false
                    } else {
                        let idx = (d as usize).saturating_sub(1);
                        if idx < options {
                            Self::choose_single(entry, options, idx);
                            true
                        } else if idx == options {
                            // 單選的自填列：該列的數字鍵只移到自填列。
                            entry.cursor = options;
                            false
                        } else {
                            false
                        }
                    }
                };
                if done {
                    if self.questions.len() == 1 {
                        Outcome::Submit
                    } else {
                        self.tab += 1;
                        Outcome::Continue
                    }
                } else {
                    Outcome::Continue
                }
            }
            super::Key::Paste(s) => {
                let entry = &mut self.entries[q_index];
                if entry.cursor == options {
                    for c in s.chars() {
                        Self::insert_char(entry, c);
                    }
                } else if multi {
                    entry.picked[options] = true;
                    entry.cursor = options;
                    for c in s.chars() {
                        Self::insert_char(entry, c);
                    }
                }
                Outcome::Continue
            }
            super::Key::Cancel => Outcome::Cancel,
            super::Key::Other => Outcome::Continue,
        }
    }

    /// 已作答的題目與答案。
    pub fn chosen(&self, question: usize) -> Chosen {
        let q = &self.questions[question];
        let entry = &self.entries[question];
        let mut options = Vec::new();
        for (i, picked) in entry.picked.iter().enumerate().take(q.options) {
            if *picked {
                options.push(i);
            }
        }
        let text = if entry.text.trim().is_empty() {
            None
        } else {
            Some(entry.text.trim().to_string())
        };
        Chosen { options, text }
    }

    fn move_cursor(key: super::Key, options: usize, multi: bool, entry: &mut Entry) {
        let max = if multi { options + 1 } else { options };
        match key {
            super::Key::Up => {
                if entry.cursor == 0 {
                    entry.cursor = max;
                } else {
                    entry.cursor -= 1;
                }
            }
            super::Key::Down => {
                if entry.cursor >= max {
                    entry.cursor = 0;
                } else {
                    entry.cursor += 1;
                }
            }
            _ => {}
        }
    }

    fn enter_press(
        entry: &mut Entry,
        on_fill: bool,
        on_submit: bool,
        multi: bool,
        options: usize,
    ) -> bool {
        if multi {
            if on_fill {
                entry.cursor = options + 1;
                false
            } else if on_submit {
                true
            } else {
                if entry.cursor < options {
                    entry.picked[entry.cursor] = !entry.picked[entry.cursor];
                }
                false
            }
        } else if on_fill {
            !entry.text.trim().is_empty()
        } else {
            Self::choose_single(entry, options, entry.cursor);
            true
        }
    }

    fn choose_single(entry: &mut Entry, options: usize, idx: usize) {
        for p in entry.picked.iter_mut().take(options) {
            *p = false;
        }
        if idx < options {
            entry.picked[idx] = true;
        }
        entry.text.clear();
        entry.caret = 0;
        entry.cursor = idx;
    }

    fn insert_char(entry: &mut Entry, c: char) {
        entry.text.insert(entry.caret, c);
        entry.caret += 1;
    }

    fn review_press(&mut self, key: super::Key) -> Outcome {
        match key {
            super::Key::Up | super::Key::Down => {
                let max = self.questions.len().saturating_sub(1);
                match key {
                    super::Key::Up => {
                        if self.review_cursor == 0 {
                            self.review_cursor = max;
                        } else {
                            self.review_cursor -= 1;
                        }
                    }
                    super::Key::Down => {
                        if self.review_cursor >= max {
                            self.review_cursor = 0;
                        } else {
                            self.review_cursor += 1;
                        }
                    }
                    _ => {}
                }
                Outcome::Continue
            }
            super::Key::Left => {
                // ← 回最後一題。
                if !self.questions.is_empty() {
                    self.tab = self.questions.len() - 1;
                    self.review_cursor = 0;
                }
                Outcome::Continue
            }
            super::Key::Digit(1) => Outcome::Submit,
            super::Key::Digit(2) => Outcome::Cancel,
            super::Key::Enter => Outcome::Submit,
            super::Key::Cancel => Outcome::Cancel,
            _ => Outcome::Continue,
        }
    }

    fn is_last(&self) -> bool {
        self.tab + 1 >= self.questions.len()
    }
}

#[cfg(test)]
mod tests;
