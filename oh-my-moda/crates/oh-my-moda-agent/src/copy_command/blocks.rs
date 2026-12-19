//! `/copy` 可獨立複製區塊的擷取（REQ-095 FR-095-02／FR-095-05）。
//!
//! - 程式碼圍欄：``` 或 ~~~（長度 ≥ 3），結束圍欄須同字元且長度 ≥ 開頭；內容不含外層圍欄行，
//!   語言標記取開頭圍欄後的第一個分詞。未閉合的圍欄延伸到文末。
//! - 區塊引用：連續以 `>` 開頭的行為一個區塊，內容去除開頭 `>` 與其後一個空白。
//! - 兩者依文件順序列出；圍欄內的 `>` 行不算引用。

/// 可供選擇複製的項目。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CopyItem {
    Block {
        /// 在選擇器中的序號（0 起算）。
        index: usize,
        /// 程式碼圍欄的語言標記；區塊引用為 `None`。
        lang: Option<String>,
        /// 是否為區塊引用。
        quote: bool,
        /// 區塊內容，不含外層圍欄行／引用符號。
        content: String,
    },
    Full,
}

impl CopyItem {
    /// 選擇器顯示用標籤（例：`區塊 1（python）`、`區塊 2（引用）`、`整則回應`）。
    pub(super) fn label(&self) -> String {
        match self {
            CopyItem::Block { index, lang, quote, .. } => {
                let kind = if *quote {
                    "引用"
                } else {
                    lang.as_deref().unwrap_or("程式碼")
                };
                format!("區塊 {}（{kind}）", index + 1)
            }
            CopyItem::Full => "整則回應".to_string(),
        }
    }

    /// 依此選項取出要複製／寫檔的文字；`Full` 回傳整則原文。
    pub(super) fn text<'a>(&'a self, full: &'a str) -> &'a str {
        match self {
            CopyItem::Block { content, .. } => content,
            CopyItem::Full => full,
        }
    }
}

/// 開頭圍欄：回傳（圍欄字元, 長度, 語言標記）。
fn fence_open(line: &str) -> Option<(char, usize, Option<String>)> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None; // 縮排 ≥ 4 為縮排程式碼，不是圍欄
    }
    let ch = trimmed.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = trimmed.chars().take_while(|c| *c == ch).count();
    if len < 3 {
        return None;
    }
    let info = trimmed[len..].trim();
    if ch == '`' && info.contains('`') {
        return None;
    }
    Some((ch, len, info.split_whitespace().next().map(str::to_string)))
}

/// 是否為對應的結束圍欄。
fn fence_close(line: &str, ch: char, len: usize) -> bool {
    let trimmed = line.trim();
    let n = trimmed.chars().take_while(|c| *c == ch).count();
    n >= len && trimmed.chars().all(|c| c == ch)
}

/// 去除引用行開頭的 `>` 與其後一個空白。
fn strip_quote(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

/// 從 Markdown 擷取程式碼圍欄與區塊引用（依文件順序）；無任何區塊時回傳空 vec。
pub(super) fn extract_items(text: &str) -> Vec<CopyItem> {
    let lines: Vec<&str> = text.lines().collect();
    let mut items: Vec<CopyItem> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if let Some((ch, len, lang)) = fence_open(lines[i]) {
            let mut j = i + 1;
            while j < lines.len() && !fence_close(lines[j], ch, len) {
                j += 1;
            }
            let content = lines[i + 1..j].join("\n");
            items.push(CopyItem::Block { index: items.len(), lang, quote: false, content });
            i = j + 1;
            continue;
        }
        if strip_quote(lines[i]).is_some() {
            let mut quoted: Vec<&str> = Vec::new();
            while i < lines.len() {
                match strip_quote(lines[i]) {
                    Some(rest) => quoted.push(rest),
                    None => break,
                }
                i += 1;
            }
            items.push(CopyItem::Block {
                index: items.len(),
                lang: None,
                quote: true,
                content: quoted.join("\n"),
            });
            continue;
        }
        i += 1;
    }
    items
}
