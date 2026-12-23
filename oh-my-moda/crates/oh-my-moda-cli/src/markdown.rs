//! 助手回覆的 markdown 轉成終端畫面（REQ-315 FR-315-06）。
//!
//! 回覆可以分段送入：[`MarkdownStream::push`] 回傳已確定的列，之後不會改變；
//! [`MarkdownStream::finish`] 回傳剩下的列。解析以完整的行為單位前進，因此不論怎麼切段，
//! 所有列串起來都與一次送入相同。
//!
//! 控制字元在解析之前移除（D-181），輸出中的控制序列只來自 [`oh_my_moda_ui::theme`]。

mod block;
mod inline;
mod line;
mod number;
mod table;
mod wrap;

use block::Blocks;
use oh_my_moda_agent::{prompt_text, terminal_text::TerminalFilter};
use oh_my_moda_ui::theme::ColorDepth;

/// 一份回覆的轉換狀態。
///
/// 第一列不含縮排，接在 `● ` 之後；其餘各列已縮排兩格。每列都不含換行，樣式在列尾重設。
/// 長的程式碼也已折行；需要原文時用 `/copy`。終端窄到放不下縮排時，列可能超過終端寬度。
#[derive(Clone, Debug)]
pub struct MarkdownStream {
    filter: TerminalFilter,
    /// 還沒收到換行的最後一行。
    partial: String,
    blocks: Blocks,
}

impl MarkdownStream {
    /// `width` 是終端寬度。
    pub fn new(width: usize, colors: ColorDepth) -> Self {
        Self { filter: TerminalFilter::default(), partial: String::new(), blocks: Blocks::new(width, colors) }
    }

    /// 依 stdout 的寬度與顏色能力。
    pub fn for_stdout() -> Self {
        Self::new(prompt_text::width(), ColorDepth::for_stdout())
    }

    /// 送入下一段文字，回傳已確定的列。
    pub fn push(&mut self, text: &str) -> Vec<String> {
        let text = self.filter.push(text);
        self.feed(&text)
    }

    /// 同 [`Self::push`]；多位元組字元可以切在兩段之間。
    pub fn push_bytes(&mut self, bytes: &[u8]) -> Vec<String> {
        let text = self.filter.push_bytes(bytes);
        self.feed(&text)
    }

    fn feed(&mut self, text: &str) -> Vec<String> {
        let mut rest = text;
        while let Some((line, after)) = rest.split_once('\n') {
            self.partial.push_str(line);
            self.blocks.line(&self.partial);
            self.partial.clear();
            rest = after;
        }
        self.partial.push_str(rest);
        self.blocks.take()
    }

    /// 已收到、還沒輸出的原文（已移除控制字元）。要先顯示轉換後的樣子時，用 `clone()` 再 `finish()`。
    pub fn pending(&self) -> String {
        format!("{}{}", self.blocks.held(), self.partial)
    }

    /// 終端寬度改變；之後確定的列依新的寬度折行。
    pub fn set_width(&mut self, width: usize) {
        self.blocks.set_width(width);
    }

    /// 尚未確定的部分目前的樣子。還沒確定的原文超過 `limit` 位元組時只轉換最後一段，
    /// 表格則回傳空的（等收完再顯示），因此成本不隨回覆長度增加。
    pub fn preview(&self, limit: usize) -> Vec<String> {
        let length = self.blocks.held().len() + self.partial.len();
        if length <= limit {
            return self.clone().finish();
        }
        // 起點以固定間隔前進，才不會每收到一個字就重新折行。
        let step = (limit / 4).max(1);
        let from = (length - limit).div_ceil(step) * step;
        let held = tail(self.blocks.held(), from);
        let partial = tail(&self.partial, from.saturating_sub(self.blocks.held().len()));
        self.blocks.paragraph_tail(format!("{held}{partial}"))
    }

    /// 回覆結束，回傳剩下的列。
    pub fn finish(mut self) -> Vec<String> {
        if !self.partial.is_empty() {
            self.blocks.line(&self.partial);
        }
        self.blocks.finish();
        self.blocks.take()
    }
}

/// 從 `from` 位元組起、不切開字元的後段。
fn tail(text: &str, from: usize) -> &str {
    (from..=text.len()).find_map(|at| text.get(at..)).unwrap_or_default()
}

/// 一次轉換整份回覆。
pub fn render(text: &str, width: usize, colors: ColorDepth) -> Vec<String> {
    let mut stream = MarkdownStream::new(width, colors);
    let mut rows = stream.push(text);
    rows.extend(stream.finish());
    rows
}

#[cfg(test)]
mod tests;
