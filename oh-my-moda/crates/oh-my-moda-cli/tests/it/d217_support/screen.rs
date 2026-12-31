//! 小型終端模擬：把輸出位元組變成畫面文字。只支援 ommd 用到的控制序列。

struct Grid {
    cells: Vec<Vec<char>>,
    cols: usize,
    row: usize,
    col: usize,
    top: usize,
    bottom: usize,
    saved: (usize, usize),
}

/// 中日韓文字與全形符號佔兩欄。
fn width(c: char) -> usize {
    if matches!(c as u32, 0x1100..=0x115f | 0x2e80..=0xa4cf | 0xac00..=0xd7a3 | 0xf900..=0xfaff | 0xfe30..=0xfe6f | 0xff00..=0xff60 | 0x1f300..=0x1faff) { 2 } else { 1 }
}

impl Grid {
    fn new((cols, rows): (u16, u16)) -> Self {
        let (cols, rows) = (cols as usize, rows as usize);
        Self { cells: vec![vec![' '; cols]; rows], cols, row: 0, col: 0, top: 0, bottom: rows - 1, saved: (0, 0) }
    }

    fn line_feed(&mut self) {
        if self.row == self.bottom {
            self.cells.remove(self.top);
            self.cells.insert(self.bottom, vec![' '; self.cols]);
        } else if self.row + 1 < self.cells.len() {
            self.row += 1;
        }
    }

    fn put(&mut self, c: char) {
        let w = width(c);
        if self.col + w > self.cols {
            self.col = 0;
            self.line_feed();
        }
        self.cells[self.row][self.col] = c;
        if w == 2 {
            self.cells[self.row][self.col + 1] = '\0';
        }
        self.col += w;
    }

    fn erase(&mut self, from: (usize, usize), to: (usize, usize)) {
        for r in from.0..=to.0.min(self.cells.len() - 1) {
            let start = if r == from.0 { from.1 } else { 0 };
            let end = if r == to.0 { to.1.min(self.cols) } else { self.cols };
            for cell in self.cells[r].iter_mut().take(end).skip(start) {
                *cell = ' ';
            }
        }
    }

    fn csi(&mut self, params: &str, last: char) {
        let nums: Vec<usize> = params.split(';').map(|p| p.parse().unwrap_or(0)).collect();
        let n = |i: usize| nums.get(i).copied().filter(|n| *n > 0).unwrap_or(1);
        let (rows, here, end) = (self.cells.len(), (self.row, self.col), (self.cells.len() - 1, self.cols));
        match last {
            'H' | 'f' => (self.row, self.col) = ((n(0) - 1).min(rows - 1), (n(1) - 1).min(self.cols - 1)),
            'A' => self.row = self.row.saturating_sub(n(0)),
            'B' => self.row = (self.row + n(0)).min(rows - 1),
            'C' => self.col = (self.col + n(0)).min(self.cols - 1),
            'D' => self.col = self.col.min(self.cols - 1).saturating_sub(n(0)),
            'G' => self.col = (n(0) - 1).min(self.cols - 1),
            'J' => match nums[0] {
                0 => self.erase(here, end),
                1 => self.erase((0, 0), here),
                _ => self.erase((0, 0), end),
            },
            'K' => match nums[0] {
                0 => self.erase(here, (self.row, self.cols)),
                1 => self.erase((self.row, 0), here),
                _ => self.erase((self.row, 0), (self.row, self.cols)),
            },
            'r' => {
                self.top = n(0) - 1;
                self.bottom = nums.get(1).copied().filter(|b| *b > 0).unwrap_or(rows).min(rows) - 1;
                (self.row, self.col) = (0, 0);
            }
            _ => {}
        }
    }
}

pub fn render(bytes: &[u8], size: (u16, u16)) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut chars = text.chars().peekable();
    let mut grid = Grid::new(size);
    while let Some(c) = chars.next() {
        match c {
            '\r' => grid.col = 0,
            '\n' => grid.line_feed(),
            '\x08' => grid.col = grid.col.min(grid.cols - 1).saturating_sub(1),
            '\x1b' => match chars.next() {
                Some('[') => {
                    let mut params = String::new();
                    while let Some(c) = chars.next() {
                        if ('@'..='~').contains(&c) {
                            grid.csi(&params, c);
                            break;
                        }
                        params.push(c);
                    }
                }
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                            break;
                        }
                    }
                }
                Some('D') => grid.line_feed(),
                Some('7') => grid.saved = (grid.row, grid.col),
                Some('8') => (grid.row, grid.col) = grid.saved,
                _ => {}
            },
            c if c < ' ' => {}
            c => grid.put(c),
        }
    }
    let line = |row: &Vec<char>| row.iter().filter(|c| **c != '\0').collect::<String>().trim_end().to_string();
    grid.cells.iter().map(line).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}
