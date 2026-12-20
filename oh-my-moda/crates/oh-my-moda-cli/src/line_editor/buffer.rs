//! REQ-285 輸入緩衝：以 Unicode code point 為單位編輯（FR-285-03），
//! 多行貼上以單一片段保存（FR-285-05），送出時還原為 bracketed paste 標記交給
//! REQ-201 路徑。游標固定在行尾（游標移動不在本 REQ）。

/// 緩衝內的一個片段。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seg {
    Ch(char),
    /// 多行貼上：整段為一個單位，Backspace 一次刪除。
    Paste(String),
}

/// 一行輸入的編輯緩衝。
#[derive(Debug, Default)]
pub struct LineBuffer {
    segs: Vec<Seg>,
}

/// 終端顯示寬度：CJK／全形與常見寬字元為 2，控制與組合字元為 0，其餘 1。
pub fn char_width(c: char) -> usize {
    let cp = c as u32;
    if cp < 0x20 || (0x7f..0xa0).contains(&cp) {
        return 0;
    }
    if (0x300..=0x36f).contains(&cp) || (0x200b..=0x200f).contains(&cp) || cp == 0xfeff {
        return 0;
    }
    const WIDE: &[(u32, u32)] = &[
        (0x1100, 0x115f),
        (0x2e80, 0x303e),
        (0x3041, 0x33ff),
        (0x3400, 0x4dbf),
        (0x4e00, 0x9fff),
        (0xa000, 0xa4cf),
        (0xac00, 0xd7a3),
        (0xf900, 0xfaff),
        (0xfe30, 0xfe4f),
        (0xff00, 0xff60),
        (0xffe0, 0xffe6),
        (0x1f300, 0x1f64f),
        (0x1f900, 0x1f9ff),
        (0x20000, 0x3fffd),
    ];
    if WIDE.iter().any(|&(lo, hi)| (lo..=hi).contains(&cp)) {
        2
    } else {
        1
    }
}

/// 多行貼上在輸入列的顯示文字。
pub fn paste_label(text: &str) -> String {
    let lines = text.trim_end_matches('\n').split('\n').count();
    format!("[Pasted text +{lines} lines]")
}

fn seg_width(seg: &Seg) -> usize {
    match seg {
        Seg::Ch(c) => char_width(*c),
        Seg::Paste(p) => paste_label(p).chars().map(char_width).sum(),
    }
}

impl LineBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.segs.is_empty()
    }

    /// 插入一個字元，回傳要回顯的文字。
    pub fn insert_char(&mut self, c: char) -> String {
        self.segs.push(Seg::Ch(c));
        c.to_string()
    }

    /// 插入一次貼上，回傳要回顯的文字：單行貼上逐字插入；多行為一個片段，
    /// 顯示為 [`paste_label`]。
    pub fn insert_paste(&mut self, text: &str) -> String {
        if text.contains('\n') {
            let label = paste_label(text);
            self.segs.push(Seg::Paste(text.to_string()));
            return label;
        }
        let mut shown = String::new();
        for c in text.chars().filter(|c| !c.is_control()) {
            shown.push_str(&self.insert_char(c));
        }
        shown
    }

    /// 刪除行尾一個完整片段，回傳要抹除的顯示寬度；空緩衝回 `None`。
    pub fn backspace(&mut self) -> Option<usize> {
        self.segs.pop().map(|s| seg_width(&s))
    }

    /// 目前內容的顯示寬度。
    pub fn width(&self) -> usize {
        self.segs.iter().map(seg_width).sum()
    }

    /// 清空並回傳原本的顯示寬度。
    pub fn clear(&mut self) -> usize {
        let w = self.width();
        self.segs.clear();
        w
    }

    /// 送出用文字：多行貼上包回 `ESC[200~ … ESC[201~`，交給 REQ-201 折疊路徑。
    pub fn text(&self) -> String {
        let mut out = String::new();
        for seg in &self.segs {
            match seg {
                Seg::Ch(c) => out.push(*c),
                Seg::Paste(p) => {
                    out.push_str("\x1b[200~");
                    out.push_str(p);
                    out.push_str("\x1b[201~");
                }
            }
        }
        out
    }

    /// 取出送出文字並清空。
    pub fn take(&mut self) -> String {
        let t = self.text();
        self.segs.clear();
        t
    }
}

#[cfg(test)]
mod tests;
