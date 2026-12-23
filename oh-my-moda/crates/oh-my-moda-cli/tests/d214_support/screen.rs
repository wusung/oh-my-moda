//! 終端模擬：畫面、捲動紀錄、捲動區域與縮放後的重新折行（行為同 tmux）。只支援 ommd 用到的控制序列。

use unicode_width::UnicodeWidthChar;

#[derive(Clone, Debug, PartialEq)]
struct Cell {
    /// `'\0'` 為全形字的後半格。
    ch: char,
    style: String,
}

#[derive(Clone, Debug, Default)]
struct Row {
    cells: Vec<Cell>,
    /// 自動換行，下一列是同一行的後續。
    wrapped: bool,
}

pub struct Screen {
    cols: usize,
    height: usize,
    history: Vec<Row>,
    rows: Vec<Row>,
    /// 游標（列, 欄）；寫滿一列時欄等於寬度，下一個字才換列。
    at: (usize, usize),
    saved: (usize, usize),
    region: (usize, usize),
    style: String,
    pending: Vec<u8>,
}

impl Screen {
    pub fn new(cols: u16, rows: u16) -> Self {
        let (cols, height) = (cols as usize, rows as usize);
        Self {
            cols,
            height,
            history: Vec::new(),
            rows: vec![Row::default(); height],
            at: (0, 0),
            saved: (0, 0),
            region: (0, height - 1),
            style: String::new(),
            pending: Vec::new(),
        }
    }

    /// 處理一段輸出；不完整的字元與控制序列留到下一段。
    pub fn feed(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
        let bytes = std::mem::take(&mut self.pending);
        let mut rest = &bytes[..];
        while !rest.is_empty() {
            let Some(used) = self.step(rest) else { break };
            rest = &rest[used..];
        }
        self.pending = rest.to_vec();
    }

    /// 處理一個字元或控制序列，回傳用掉的位元組數；不完整時為 `None`。
    fn step(&mut self, bytes: &[u8]) -> Option<usize> {
        match bytes[0] {
            b'\r' => self.at.1 = 0,
            b'\n' => self.line_feed(),
            0x08 => self.at.1 = self.at.1.saturating_sub(1),
            0x1b => return self.escape(bytes),
            c if c < b' ' => {}
            c => {
                let len = match c {
                    0..=0x7f => 1,
                    0xf0.. => 4,
                    0xe0.. => 3,
                    _ => 2,
                };
                let ch = std::str::from_utf8(bytes.get(..len)?).expect("輸出須為 UTF-8").chars().next()?;
                self.put(ch);
                return Some(len);
            }
        }
        Some(1)
    }

    fn escape(&mut self, bytes: &[u8]) -> Option<usize> {
        match bytes.get(1)? {
            b'[' => {
                let end = 2 + bytes[2..].iter().position(|b| (0x40..=0x7e).contains(b))?;
                self.csi(std::str::from_utf8(&bytes[2..end]).unwrap(), bytes[end]);
                return Some(end + 1);
            }
            b']' => {
                let bell = bytes.iter().position(|b| *b == 7).map(|i| i + 1);
                let st = bytes.windows(2).skip(1).position(|w| w == b"\x1b\\").map(|i| i + 3);
                return bell.into_iter().chain(st).min();
            }
            b'7' => self.saved = self.at,
            b'8' => self.at = (self.saved.0.min(self.height - 1), self.saved.1.min(self.cols)),
            b'D' => self.line_feed(),
            _ => {}
        }
        Some(2)
    }

    fn line_feed(&mut self) {
        if self.at.0 == self.region.1 {
            let row = self.rows.remove(self.region.0);
            if self.region.0 == 0 {
                self.history.push(row);
            }
            self.rows.insert(self.region.1, Row::default());
        } else if self.at.0 + 1 < self.height {
            self.at.0 += 1;
        }
    }

    fn put(&mut self, ch: char) {
        let width = ch.width().unwrap_or(0);
        if width == 0 {
            return;
        }
        if self.at.1 + width > self.cols {
            self.rows[self.at.0].wrapped = true;
            self.line_feed();
            self.at.1 = 0;
        }
        let (blank, style) = (Cell { ch: ' ', style: String::new() }, self.style.clone());
        let cells = &mut self.rows[self.at.0].cells;
        cells.resize(cells.len().max(self.at.1 + width), blank);
        cells[self.at.1] = Cell { ch, style: style.clone() };
        if width == 2 {
            cells[self.at.1 + 1] = Cell { ch: '\0', style };
        }
        self.at.1 += width;
    }

    fn csi(&mut self, params: &str, last: u8) {
        let nums: Vec<usize> = params.split(';').map(|p| p.parse().unwrap_or(0)).collect();
        let n = |i: usize| nums.get(i).copied().filter(|n| *n > 0).unwrap_or(1);
        match last {
            b'H' => self.at = ((n(0) - 1).min(self.height - 1), (n(1) - 1).min(self.cols - 1)),
            b'A' => self.at.0 = self.at.0.saturating_sub(n(0)),
            b'B' => self.at.0 = (self.at.0 + n(0)).min(self.height - 1),
            b'J' => {
                if self.at == (0, 0) {
                    // tmux 的 scroll-on-clear：從左上角清除時，先把畫面存進捲動紀錄。
                    let used = self.rows.iter().rposition(|r| !r.cells.is_empty()).map_or(0, |i| i + 1);
                    self.history.extend_from_slice(&self.rows[..used]);
                }
                self.erase_from(self.at.1);
                self.rows[self.at.0 + 1..].fill(Row::default());
            }
            b'K' if nums[0] == 2 => self.erase_from(0),
            b'K' => self.erase_from(self.at.1),
            b'r' => {
                let bottom = nums.get(1).copied().filter(|b| *b > 0).unwrap_or(self.height).min(self.height);
                self.region = (n(0) - 1, bottom - 1);
                self.at = (0, 0);
            }
            b'm' if params.is_empty() || params == "0" => self.style.clear(),
            b'm' => self.style.push_str(&format!("⟨{params}⟩")),
            _ => {}
        }
    }

    fn erase_from(&mut self, col: usize) {
        let row = &mut self.rows[self.at.0];
        row.cells.truncate(col);
        row.wrapped = false;
    }

    /// 縮放：先調整高度，再依新的寬度重新折行。
    pub fn resize(&mut self, cols: u16, rows: u16) {
        let (cols, height) = (cols as usize, rows as usize);
        while self.rows.len() > height {
            if self.at.0 + 1 < self.rows.len() {
                self.rows.pop(); // 先刪游標下方的列
            } else {
                self.history.push(self.rows.remove(0));
                self.at.0 -= 1;
            }
        }
        while self.rows.len() < height {
            match self.history.pop() {
                Some(row) => {
                    self.rows.insert(0, row);
                    self.at.0 += 1;
                }
                None => self.rows.push(Row::default()),
            }
        }
        self.height = height;
        if cols != self.cols {
            self.reflow(cols);
        }
        self.region = (0, height - 1);
    }

    fn reflow(&mut self, cols: usize) {
        let cursor = self.history.len() + self.at.0;
        let old = std::mem::take(&mut self.history).into_iter().chain(std::mem::take(&mut self.rows));
        let (mut rows, mut line, mut offset, mut at) = (Vec::<Row>::new(), Vec::<Cell>::new(), None, (0, 0));
        for (i, row) in old.enumerate() {
            if i == cursor {
                offset = Some(line.len() + self.at.1);
            }
            line.extend(row.cells);
            if row.wrapped {
                continue;
            }
            let first = rows.len();
            rows.extend(split(&std::mem::take(&mut line), cols));
            if let Some(offset) = offset.take() {
                at = (first + (offset / cols).min(rows.len() - 1 - first), offset % cols);
            }
        }
        let top = rows.len().saturating_sub(self.height);
        self.rows = rows.split_off(top);
        self.rows.resize(self.height, Row::default());
        self.history = rows;
        self.at = (at.0.saturating_sub(top), at.1);
        self.cols = cols;
    }

    /// 游標（列, 欄），0 起算。
    pub fn cursor(&self) -> (usize, usize) {
        self.at
    }

    /// 目前畫面的各列文字。
    pub fn lines(&self) -> Vec<String> {
        self.rows.iter().map(text).collect()
    }

    /// 捲動紀錄加上目前畫面。
    pub fn all(&self) -> Vec<String> {
        self.history.iter().chain(&self.rows).map(text).collect()
    }

    /// 同 [`Self::all`]，附上每個字的樣式。
    pub fn styled(&self) -> Vec<String> {
        let styled = |row: &Row| row.cells.iter().map(|c| format!("{}{}", c.style, c.ch)).collect();
        self.history.iter().chain(&self.rows).map(styled).collect()
    }
}

fn split(line: &[Cell], cols: usize) -> Vec<Row> {
    let (mut rows, mut row) = (Vec::new(), Row::default());
    for (i, cell) in line.iter().enumerate() {
        let wide = line.get(i + 1).is_some_and(|next| next.ch == '\0');
        if row.cells.len() + 1 + usize::from(wide) > cols {
            row.wrapped = true;
            rows.push(std::mem::take(&mut row));
        }
        row.cells.push(cell.clone());
    }
    rows.push(row);
    rows
}

fn text(row: &Row) -> String {
    row.cells.iter().map(|c| c.ch).filter(|c| *c != '\0').collect::<String>().trim_end().to_string()
}
