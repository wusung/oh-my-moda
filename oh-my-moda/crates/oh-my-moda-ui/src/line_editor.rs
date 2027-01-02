//! 可移動游標的輸入緩衝（REQ-335 FR-335-07、13、15；SA-396 設計 3.1、3.2）。不碰終端。
//!
//! 游標是「第幾個 [`Token`]」。移動與刪除以 grapheme cluster 為單位，整塊內容自成一個單位。

pub mod caret_mark;
mod delete;
pub mod keys;
mod motion;
pub mod rows;
mod words;

use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;

pub use keys::{lookup, Edit};

/// 輸入內容的一個單位：一般字元，或游標不能停在中間的整塊內容。
pub trait Token: Clone {
    /// 一般字元（[`Token::shown`] 就是它）；整塊內容為 `None`。
    fn as_char(&self) -> Option<char>;
    /// 畫面上的文字。
    fn shown(&self) -> Cow<'_, str>;
}

impl Token for char {
    fn as_char(&self) -> Option<char> {
        Some(*self)
    }

    fn shown(&self) -> Cow<'_, str> {
        Cow::Owned(self.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer<T> {
    items: Vec<T>,
    caret: usize,
    /// ↑↓ 要保持的欄位。
    goal: Option<usize>,
}

impl<T> Default for Buffer<T> {
    fn default() -> Self {
        Self { items: Vec::new(), caret: 0, goal: None }
    }
}

impl<T: Token> Buffer<T> {
    /// 游標在結尾。
    pub fn new(items: Vec<T>) -> Self {
        Self { caret: items.len(), items, goal: None }
    }

    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// 取出全部並清空。
    pub fn take(&mut self) -> Vec<T> {
        (self.caret, self.goal) = (0, None);
        std::mem::take(&mut self.items)
    }

    /// 插在游標處，游標移到其後。不對齊 cluster，組合字元才能逐碼到達後組成一個字。
    pub fn insert(&mut self, items: Vec<T>) {
        let after = self.caret + items.len();
        self.items.splice(self.caret..self.caret, items);
        (self.caret, self.goal) = (after, None);
    }

    /// 插在最前面，游標仍在相同的兩個字元之間。
    pub fn prepend(&mut self, items: Vec<T>) {
        self.caret += items.len();
        self.items.splice(..0, items);
    }

    /// 套用一個按鍵；`width` 是一個畫面列的欄數。`false`＝內容與游標都沒變。
    pub fn apply(&mut self, edit: Edit, width: usize) -> bool {
        let before = (self.items.len(), self.caret);
        let stops = Stops::new(&self.items);
        self.caret = stops.align(self.caret);
        if !matches!(edit, Edit::Up | Edit::Down) {
            self.goal = None;
        }
        match delete::range(&stops, self.caret, edit, width) {
            Some(range) => {
                self.caret = range.start;
                self.items.drain(range);
            }
            None => self.caret = motion::target(&stops, self.caret, edit, width, &mut self.goal),
        }
        before != (self.items.len(), self.caret)
    }

    /// 畫面上的文字。
    pub fn text(&self) -> String {
        self.items.iter().map(Token::shown).collect()
    }

    /// 游標在 [`Buffer::text`] 的位元組位置。
    pub fn caret_byte(&self) -> usize {
        self.items[..self.caret].iter().map(|item| item.shown().len()).sum()
    }

    /// 跨週期保存游標：（游標後的 Token 數，欄位 + 1，沒有欄位為 0）；游標在結尾且沒有欄位時為 `None`。
    pub fn mark(&self) -> Option<(usize, usize)> {
        let after = self.items.len() - self.caret;
        // 沒有內容時不記欄位：空草稿必須是空位元組。
        let worth = after > 0 || (self.goal.is_some() && !self.items.is_empty());
        worth.then(|| (after, self.goal.map_or(0, |goal| goal.saturating_add(1))))
    }

    /// 還原 [`Buffer::mark`] 的值；超出範圍時停在開頭。
    pub fn restore(&mut self, after: usize, goal: usize) {
        self.caret = self.items.len().saturating_sub(after);
        self.goal = goal.checked_sub(1);
    }
}

/// 一次編輯前的快照：畫面文字，以及游標可以停的位置。
struct Stops {
    text: String,
    /// 第 `i` 個 Token 之前在 `text` 的位元組位置；多一格表示結尾。
    byte: Vec<usize>,
    /// 各 Token 是否為整塊內容。
    block: Vec<bool>,
    /// 游標可停的位置（cluster 邊界），遞增，含開頭與結尾。
    at: Vec<usize>,
}

impl Stops {
    fn new<T: Token>(items: &[T]) -> Self {
        let mut text = String::new();
        let mut byte = Vec::with_capacity(items.len() + 1);
        for item in items {
            byte.push(text.len());
            text.push_str(&item.shown());
        }
        byte.push(text.len());
        let block: Vec<bool> = items.iter().map(|item| item.as_char().is_none()).collect();
        let (mut at, mut i) = (vec![0], 0);
        while i < block.len() {
            if block[i] {
                i += 1;
                at.push(i);
                continue;
            }
            let end = block[i..].iter().position(|&b| b).map_or(block.len(), |n| i + n);
            for cluster in text[byte[i]..byte[end]].graphemes(true) {
                i += cluster.chars().count();
                at.push(i);
            }
        }
        Self { text, byte, block, at }
    }

    fn len(&self) -> usize {
        self.block.len()
    }

    /// 不在邊界上的游標移到所在 cluster 的結尾。
    fn align(&self, index: usize) -> usize {
        self.at.get(self.at.partition_point(|&s| s < index)).copied().unwrap_or(self.len())
    }

    fn prev(&self, index: usize) -> usize {
        self.at[self.at.partition_point(|&s| s < index).saturating_sub(1)]
    }

    fn next(&self, index: usize) -> usize {
        self.at.get(self.at.partition_point(|&s| s <= index)).copied().unwrap_or(self.len())
    }

    /// 位元組位置不超過 `byte` 的最後一個位置；往左移時用。
    fn left_of(&self, byte: usize) -> usize {
        self.at[self.at.partition_point(|&s| self.byte[s] <= byte).saturating_sub(1)]
    }

    /// 位元組位置不小於 `byte` 的第一個位置；往右移時用。
    fn right_of(&self, byte: usize) -> usize {
        self.at.get(self.at.partition_point(|&s| self.byte[s] < byte)).copied().unwrap_or(self.len())
    }
}

#[cfg(test)]
mod tests;
