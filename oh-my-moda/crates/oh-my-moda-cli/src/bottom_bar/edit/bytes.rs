//! 草稿序列化：交回 `stdin_gate` pending（跨週期），或交給逐行輸出。

use super::{Editor, Fed, Item, ESC, PASTE_END};
use crate::paste::{is_oversized, next_paste_n, tagged_start};
use oh_my_moda_ui::line_editor::caret_mark;

/// 開始標記的前綴（`ESC[200~` 與 `ESC[200;N~`）。
const PASTE_PREFIX: &[u8] = b"\x1b[200";

/// 內容的位元組；`marked` 時每段貼上帶標記，控制字元也包成貼上（下一次重播才不會變成按鍵）。
/// 連續的控制字元包成一段，但每個 ESC 各自一段：刪掉中間的字後可能湊成貼上結束標記。
fn content_bytes(items: &[Item], marked: bool) -> Vec<u8> {
    let (mut out, mut run) = (Vec::new(), Vec::new());
    for item in items {
        match item {
            Item::Char(c) if marked && c.is_control() && *c != '\x1b' => {
                run.extend_from_slice(c.to_string().as_bytes());
                continue;
            }
            _ => wrap(&mut out, &mut run),
        }
        match item {
            Item::Char('\x1b') if marked => wrap(&mut out, &mut vec![ESC]),
            Item::Char(c) => out.extend_from_slice(c.to_string().as_bytes()),
            Item::Paste(p) if marked => out.extend_from_slice(format!("{}{}{PASTE_END}", tagged_start(p.id), p.text).as_bytes()),
            Item::Paste(p) => out.extend_from_slice(p.text.as_bytes()),
            Item::Invalid(b) => out.extend_from_slice(b),
        }
    }
    wrap(&mut out, &mut run);
    out
}

/// 把累積的控制字元包成一段編號 0 的貼上。
fn wrap(out: &mut Vec<u8>, run: &mut Vec<u8>) {
    if !run.is_empty() {
        out.extend_from_slice(tagged_start(0).as_bytes());
        out.append(run);
        out.extend_from_slice(PASTE_END.as_bytes());
    }
}

/// 最後一個貼上標記之外的換行之後的位置。
fn last_line(bytes: &[u8]) -> usize {
    let (mut inside, mut at) = (false, 0);
    for (i, &b) in bytes.iter().enumerate() {
        if bytes[i..].starts_with(PASTE_PREFIX) {
            inside = true;
        } else if bytes[i..].starts_with(PASTE_END.as_bytes()) {
            inside = false;
        } else if b == b'\n' && !inside {
            at = i + 1;
        }
    }
    at
}

/// 第一個到最後一個控制字元合成一段貼上並去掉 ESC，逐行輸出時換行才不會被當成 Enter。
fn one_segment(bytes: Vec<u8>) -> Vec<u8> {
    let control = |b: &u8| b.is_ascii_control();
    let (Some(first), Some(last)) = (bytes.iter().position(control), bytes.iter().rposition(control)) else { return bytes };
    let inside: Vec<u8> = bytes[first..=last].iter().copied().filter(|&b| b != ESC).collect();
    let start = tagged_start(next_paste_n());
    [&bytes[..first], start.as_bytes(), &inside, PASTE_END.as_bytes(), &bytes[last + 1..]].concat()
}

impl Editor {
    /// 尚未送出的內容，還原成可再次 `feed` 的位元組（交回 `stdin_gate` pending）。
    /// 不合法位元組原樣保留（D-185 做法 7）；貼上編號一併保留（重播不重新配號）。
    /// 游標不在結尾時帶游標標記，一定在之後新讀到的位元組之前。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = content_bytes(self.buffer.items(), true);
        if let Some((after, goal)) = self.buffer.mark() {
            out.extend(caret_mark::encode(after, goal));
        }
        self.push_unfinished(&mut out);
        out
    }

    /// 交給逐行輸出的草稿：不帶游標標記，換行等控制字元包在一段貼上內。
    /// 只有折疊貼上、沒有打出控制字元時，維持各段自己的標記（逐行模式一行只認一組，是既有限制）。
    pub fn to_line_bytes(&self) -> Vec<u8> {
        let items = self.buffer.items();
        let long = items.iter().any(|i| matches!(i, Item::Paste(p) if is_oversized(&p.text)));
        let folded = long && !items.iter().any(|i| matches!(i, Item::Char(c) if c.is_control()));
        let mut out = if folded { content_bytes(items, true) } else { one_segment(content_bytes(items, false)) };
        self.push_unfinished(&mut out);
        out
    }

    /// pending 中最後一個換行之後的草稿改成 [`Editor::to_line_bytes`]；不是草稿時原樣回傳。
    pub(in crate::bottom_bar) fn line_draft(bytes: &[u8]) -> Vec<u8> {
        let at = last_line(bytes);
        let mut editor = Self::default();
        match editor.feed(&bytes[at..]) {
            Fed::Pending => [&bytes[..at], &editor.to_line_bytes()].concat(),
            _ => bytes.to_vec(),
        }
    }

    fn push_unfinished(&self, out: &mut Vec<u8>) {
        if let Some((id, buf)) = &self.paste {
            out.extend_from_slice(tagged_start(*id).as_bytes());
            out.extend_from_slice(buf);
        }
        out.extend_from_slice(&self.partial);
        out.extend_from_slice(&self.esc);
    }
}
