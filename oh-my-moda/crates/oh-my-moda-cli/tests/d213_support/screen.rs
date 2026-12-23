//! 最小的終端：把輸出還原成畫面與每格的樣式。只支援 ommd 用到的序列，遇到其他序列就失敗。

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attr {
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    /// SGR 參數，例如 `38;2;177;185;249`；`None`＝預設色。
    pub fg: Option<String>,
    pub bg: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct Cell {
    /// 空字串＝全形字的右半格。
    text: Option<String>,
    attr: Attr,
}

pub struct Screen {
    cells: Vec<Vec<Cell>>,
    cols: usize,
    cursor: (usize, usize),
    saved: (usize, usize),
    region: (usize, usize),
    attr: Attr,
    /// 游標停在最後一欄之後，下一個字才換行。
    pending_wrap: bool,
    /// 收到的 OSC（標題、剪貼簿…）。
    pub osc: Vec<String>,
}

impl Screen {
    pub fn replay(raw: &str, cols: usize, rows: usize) -> Self {
        let mut s = Screen {
            cells: vec![vec![Cell::default(); cols]; rows],
            cols,
            cursor: (0, 0),
            saved: (0, 0),
            region: (0, rows - 1),
            attr: Attr::default(),
            pending_wrap: false,
            osc: Vec::new(),
        };
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\x1b' => match chars.next() {
                    Some('[') => {
                        let mut seq = String::new();
                        for c in chars.by_ref() {
                            seq.push(c);
                            if ('@'..='~').contains(&c) {
                                break;
                            }
                        }
                        s.csi(&seq);
                    }
                    Some(']') => {
                        let mut seq = String::new();
                        while let Some(c) = chars.next() {
                            if c == '\x07' || (c == '\x1b' && chars.next().is_some()) {
                                break;
                            }
                            seq.push(c);
                        }
                        s.osc.push(seq);
                    }
                    Some('7') => s.saved = s.cursor,
                    Some('8') => s.move_to(s.saved.0, s.saved.1),
                    Some('D') => s.line_feed(),
                    Some('=' | '>') | None => {}
                    Some(c) => panic!("未支援的 ESC {c:?}"),
                },
                '\r' => s.move_to(s.cursor.0, 0),
                '\n' => s.line_feed(),
                '\x08' => s.move_to(s.cursor.0, s.cursor.1.saturating_sub(1)),
                '\t' => s.move_to(s.cursor.0, ((s.cursor.1 / 8 + 1) * 8).min(cols - 1)),
                '\x07' => {}
                c => s.put(c),
            }
        }
        s
    }

    fn move_to(&mut self, row: usize, col: usize) {
        self.cursor = (row.min(self.cells.len() - 1), col.min(self.cols - 1));
        self.pending_wrap = false;
    }

    fn line_feed(&mut self) {
        if self.cursor.0 == self.region.1 {
            self.cells.remove(self.region.0);
            self.cells.insert(self.region.1, vec![Cell::default(); self.cols]);
        } else {
            self.cursor.0 = (self.cursor.0 + 1).min(self.cells.len() - 1);
        }
        self.pending_wrap = false;
    }

    fn put(&mut self, c: char) {
        let width = console::measure_text_width(c.encode_utf8(&mut [0; 4]));
        if width == 0 {
            let (row, col) = self.cursor;
            let at = if self.pending_wrap { col } else { col.saturating_sub(1) };
            let at = if self.cells[row][at].text.as_deref() == Some("") { at - 1 } else { at };
            self.cells[row][at].text.get_or_insert_with(String::new).push(c);
            return;
        }
        if self.pending_wrap || self.cursor.1 + width > self.cols {
            self.line_feed();
            self.cursor.1 = 0;
        }
        let (row, col) = self.cursor;
        self.cells[row][col] = Cell { text: Some(c.to_string()), attr: self.attr.clone() };
        if width == 2 {
            self.cells[row][col + 1] = Cell { text: Some(String::new()), attr: self.attr.clone() };
        }
        self.pending_wrap = col + width == self.cols;
        self.cursor.1 = (col + width).min(self.cols - 1);
    }

    fn csi(&mut self, seq: &str) {
        let (args, end) = seq.split_at(seq.len() - 1);
        if args.starts_with(['?', '>', '<', '=']) {
            return; // 終端模式與鍵盤協定，不影響內容
        }
        let nums: Vec<usize> = args.split(';').map(|n| n.parse().unwrap_or(0)).collect();
        let n = nums[0].max(1);
        let (row, col) = self.cursor;
        match end {
            "m" => self.sgr(&nums),
            "H" => self.move_to(n - 1, nums.get(1).map_or(0, |c| c.max(&1) - 1)),
            "A" => self.move_to(row.saturating_sub(n), col),
            "B" => self.move_to(row + n, col),
            "C" => self.move_to(row, col + n),
            "D" => self.move_to(row, col.saturating_sub(n)),
            "G" => self.move_to(row, n - 1),
            "r" => {
                let bottom = nums.get(1).copied().filter(|b| *b > 0).unwrap_or(self.cells.len());
                self.region = (n - 1, bottom - 1);
                self.move_to(0, 0);
            }
            "J" | "K" => {
                let (from, to) = match nums[0] {
                    0 => (col, self.cols),
                    1 => (0, col + 1),
                    _ => (0, self.cols),
                };
                // 清除的格子帶目前的底色（BCE）。
                let blank = Cell { text: None, attr: Attr { bg: self.attr.bg.clone(), ..Attr::default() } };
                self.cells[row][from..to].fill(blank);
                if end == "J" {
                    let rows = match nums[0] {
                        0 => row + 1..self.cells.len(),
                        1 => 0..row,
                        _ => 0..self.cells.len(),
                    };
                    self.cells[rows].iter_mut().for_each(|r| r.fill(Cell::default()));
                }
            }
            "n" | "c" | "t" | "u" => {}
            _ => panic!("未支援的 CSI {seq:?}"),
        }
    }

    fn sgr(&mut self, nums: &[usize]) {
        let mut i = 0;
        while i < nums.len() {
            let a = &mut self.attr;
            match nums[i] {
                0 => *a = Attr::default(),
                1 => a.bold = true,
                2 => a.dim = true,
                3 => a.italic = true,
                4 => a.underline = true,
                22 => (a.bold, a.dim) = (false, false),
                23 => a.italic = false,
                24 => a.underline = false,
                38 | 48 => {
                    let len = if nums[i + 1] == 2 { 5 } else { 3 };
                    let color = nums[i..i + len].iter().map(ToString::to_string).collect::<Vec<_>>().join(";");
                    *(if nums[i] == 38 { &mut a.fg } else { &mut a.bg }) = Some(color);
                    i += len - 1;
                }
                39 => a.fg = None,
                49 => a.bg = None,
                n @ (30..=37 | 90..=97) => a.fg = Some(n.to_string()),
                n @ (40..=47 | 100..=107) => a.bg = Some(n.to_string()),
                7 | 27 => {}
                n => panic!("未支援的 SGR {n}"),
            }
            i += 1;
        }
    }

    /// 每列的文字，去掉行尾空白。
    pub fn rows(&self) -> Vec<String> {
        let text = |c: &Cell| c.text.clone().unwrap_or_else(|| " ".into());
        self.cells.iter().map(|r| r.iter().map(text).collect::<String>().trim_end().to_string()).collect()
    }

    /// 最後一個以 `start` 開頭的列。
    pub fn find(&self, start: &str) -> usize {
        let rows = self.rows();
        rows.iter().rposition(|r| r.starts_with(start)).unwrap_or_else(|| panic!("沒有 {start:?}：\n{}", rows.join("\n")))
    }

    /// 一格的樣式。
    pub fn at(&self, row: usize, col: usize) -> Attr {
        self.cells[row][col].attr.clone()
    }

    /// 以 `● <first>` 開始、到完成列之前的回覆（去掉頭尾空列）。
    pub fn reply(&self, first: &str) -> Vec<String> {
        let rows = self.rows();
        let start = rows.iter().rposition(|r| r.starts_with(&format!("● {first}")));
        let start = start.unwrap_or_else(|| panic!("沒有以 {first:?} 開頭的回覆：\n{}", rows.join("\n")));
        let len = rows[start..].iter().position(|r| r.contains(" · done ")).unwrap_or(rows.len() - start);
        let reply = &rows[start..start + len];
        let end = reply.iter().rposition(|r| !r.is_empty()).map_or(0, |i| i + 1);
        reply[..end].to_vec()
    }

    /// 畫面上最後一次出現的 `needle` 的樣式；各字樣式必須一致。
    pub fn attr(&self, needle: &str) -> Attr {
        for row in self.cells.iter().rev() {
            let cells: Vec<(&str, &Attr)> = row.iter().map(|c| (c.text.as_deref().unwrap_or(" "), &c.attr)).collect();
            for start in 0..cells.len() {
                let mut seen = String::new();
                for (end, (text, _)) in cells.iter().enumerate().skip(start) {
                    seen.push_str(text);
                    if !needle.starts_with(seen.as_str()) {
                        break;
                    }
                    if seen == needle && !cells[start].0.is_empty() {
                        let attr = cells[start].1;
                        assert!(cells[start..=end].iter().all(|c| c.1 == attr), "{needle:?} 的樣式不一致");
                        return attr.clone();
                    }
                }
            }
        }
        panic!("畫面上沒有 {needle:?}：\n{}", self.rows().join("\n"));
    }
}
