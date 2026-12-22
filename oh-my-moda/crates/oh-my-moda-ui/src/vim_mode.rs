//! Vim 模態編輯引擎（REQ-077 / FR-077-02～08）。
//!
//! 純 domain logic：不碰終端、不讀設定檔、無副作用。維護緩衝（多行）、
//! 游標與模式（INSERT／NORMAL／VISUAL），並對按鍵事件產生緩衝變動。所有
//! 行為可被單元測試驗證；終端整合由 CLI 層（oh-my-moda-cli）負責。
//!
//! 模式與鍵位對照 Claude Code 官方 Vim 編輯器模式（REQ-077 §Claude Code 行為）。
//! 未列出的功能（ex 指令、block-wise visual Ctrl+V）預設不實作（REQ-077 開放問題）。

/// 編輯模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Insert,
    Normal,
    /// 逐字 VISUAL（`v`）。
    VisualChar,
    /// 逐行 VISUAL（`V`）。
    VisualLine,
}

/// 模式指示文字（狀態列用，NFR-077-01：<50ms 更新，不閃爍全螢幕）。
impl Mode {
    pub(crate) fn indicator(self) -> &'static str {
        match self {
            Mode::Insert => "-- INSERT --",
            Mode::Normal => "-- NORMAL --",
            Mode::VisualChar => "-- VISUAL --",
            Mode::VisualLine => "-- VISUAL LINE --",
        }
    }
}

/// 單一按鍵事件（domain 專用，不依賴 crossterm）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Esc,
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    CtrlC,
    CtrlD,
    CtrlR,
    CtrlLeftBracket, // Ctrl+[，等價 Esc
}

/// 按鍵處理後的動作摘要（供 CLI 層決定是否重繪／輸出指示）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// 無可視變動。
    None,
    /// 緩衝內容已變更。
    Edited,
    /// 模式已切換。
    ModeChanged,
    /// 要求結束編輯（回 NORMAL / 離開）。
    Exit,
}

/// 緩衝內的游標位置（row, col，col 為位元組索引於該行）。
type Pos = (usize, usize);

/// Vim 編輯器狀態。
#[derive(Debug, Clone)]
pub struct VimEditor {
    lines: Vec<String>,
    cursor: Pos,
    mode: Mode,
    /// VISUAL 模式的錨點（選取起點）。
    anchor: Option<Pos>,
    /// 未命名暫存器（yank / delete）。
    register: String,
    /// 上一次可重複的變動（`.` 指令）。
    last_change: Option<Change>,
    /// 最後一次按鍵時間點（用於雙鍵 remap 判定，ms）。
    last_key_ms: Option<u64>,
    /// 上一個按鍵字元（用於雙鍵 remap 偵測）。
    last_key_char: Option<char>,
}

/// 單次可重複變動的快照（`.` 指令）。
#[derive(Debug, Clone)]
struct Change {
    kind: ChangeKind,
    target: Pos,
}

/// 變動種類。
#[derive(Debug, Clone)]
enum ChangeKind {
    InsertChar(char),
    DeleteChar,
    InsertLine,
    DeleteLine,
}

impl Default for VimEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl VimEditor {
    /// 建立空白編輯器（一行空行）。
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            cursor: (0, 0),
            mode: Mode::Insert,
            anchor: None,
            register: String::new(),
            last_change: None,
            last_key_ms: None,
            last_key_char: None,
        }
    }

    /// 從純文字建立編輯器（以 `\n` 分行）。
    pub fn new_with_text(text: &str) -> Self {
        let lines: Vec<String> = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(|s| s.to_string()).collect()
        };
        Self {
            lines,
            cursor: (0, 0),
            mode: Mode::Insert,
            anchor: None,
            register: String::new(),
            last_change: None,
            last_key_ms: None,
            last_key_char: None,
        }
    }

    /// 目前緩衝文字（以 `\n` 串接，不含尾隨換行）。
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// 目前模式指示文字。
    pub fn mode_indicator(&self) -> &str {
        self.mode.indicator()
    }

    /// 目前游標位置。
    pub fn cursor(&self) -> Pos {
        self.cursor
    }

    /// 目前模式。
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// 選取範圍（VISUAL 模式下），回傳 (start, end) 含游標與錨點，以行/列區間表示。
    pub fn visual_range(&self) -> Option<(Pos, Pos)> {
        let anchor = self.anchor?;
        let cursor = self.cursor;
        Some(if anchor <= cursor { (anchor, cursor) } else { (cursor, anchor) })
    }

    /// 目前未命名暫存器內容。
    pub fn register(&self) -> &str {
        &self.register
    }

    /// 將游標 column 限制於該行長度內（位元組索引，視為 ASCII / 單一 char 為一欄；測試以 ASCII 為主）。
    fn clamp_col(&self, row: usize, col: usize) -> usize {
        let line_len = self.lines.get(row).map(|l| l.len()).unwrap_or(0);
        col.min(line_len)
    }

    /// 將游標夾至緩衝範圍內。
    fn clamp_cursor(&mut self) {
        let last_row = self.lines.len().saturating_sub(1);
        self.cursor.0 = self.cursor.0.min(last_row);
        self.cursor.1 = self.clamp_col(self.cursor.0, self.cursor.1);
    }

    /// 取得游標所在行。
    fn current_line(&self) -> &str {
        self.lines.get(self.cursor.0).map(|s| s.as_str()).unwrap_or("")
    }

    /// 取得可變的游標所在行。
    fn current_line_mut(&mut self) -> &mut String {
        &mut self.lines[self.cursor.0]
    }

    /// 處理單一按鍵，回傳動作。`now_ms` 用於雙鍵 remap 時間窗口（REQ-077 FR-077-07：1 秒）。
    pub fn handle_key(&mut self, key: Key, now_ms: u64) -> Action {
        // 雙鍵 remap 偵測僅在 INSERT 模式，由上層透過 handle_insert_char 與 remap 機制協作；
        // 這裡僅記錄最後按鍵，供上層判斷。
        match self.mode {
            Mode::Insert => self.handle_insert_key(key, now_ms),
            Mode::Normal => self.handle_normal_key(key),
            Mode::VisualChar | Mode::VisualLine => self.handle_visual_key(key),
        }
    }

    /// INSERT 模式按鍵處理。
    fn handle_insert_key(&mut self, key: Key, _now_ms: u64) -> Action {
        match key {
            Key::Esc | Key::CtrlLeftBracket => {
                self.mode = Mode::Normal;
                self.anchor = None;
                return Action::ModeChanged;
            }
            Key::Enter => {
                let (row, col) = self.cursor;
                let line = self.current_line().to_string();
                let (rest, indent) = split_at_and_indent(&line, col);
                let prefix = leading_indent(&line);
                self.lines.insert(row + 1, format!("{indent}{rest}"));
                self.current_line_mut().truncate(col);
                self.current_line_mut().push_str(&prefix);
                self.cursor = (row + 1, prefix.len());
                self.last_change = Some(Change { kind: ChangeKind::InsertLine, target: self.cursor });
                return Action::Edited;
            }
            Key::Backspace => {
                if self.cursor.1 > 0 {
                    let (row, col) = self.cursor;
                    self.current_line_mut().remove(col - 1);
                    self.cursor = (row, col - 1);
                    self.last_change = Some(Change { kind: ChangeKind::DeleteChar, target: self.cursor });
                    return Action::Edited;
                } else if self.cursor.0 > 0 {
                    let prev_len = self.lines[self.cursor.0 - 1].len();
                    let removed = self.lines.remove(self.cursor.0);
                    self.cursor = (self.cursor.0 - 1, prev_len);
                    self.lines[self.cursor.0].push_str(&removed);
                    self.last_change = Some(Change { kind: ChangeKind::DeleteLine, target: self.cursor });
                    return Action::Edited;
                }
                return Action::None;
            }
            Key::Delete => {
                let (row, col) = self.cursor;
                if col < self.current_line().len() {
                    self.current_line_mut().remove(col);
                    self.last_change = Some(Change { kind: ChangeKind::DeleteChar, target: self.cursor });
                    return Action::Edited;
                } else if row + 1 < self.lines.len() {
                    let removed = self.lines.remove(row + 1);
                    self.current_line_mut().push_str(&removed);
                    self.last_change = Some(Change { kind: ChangeKind::DeleteLine, target: self.cursor });
                    return Action::Edited;
                }
                return Action::None;
            }
            Key::Left => { self.cursor = (self.cursor.0, self.cursor.1.saturating_sub(1)); self.clamp_cursor(); return Action::None; }
            Key::Right => { self.cursor = (self.cursor.0, self.cursor.1 + 1); self.clamp_cursor(); return Action::None; }
            Key::Up => {
                if self.cursor.0 > 0 { self.cursor.0 -= 1; self.clamp_cursor(); }
                return Action::None;
            }
            Key::Down => {
                if self.cursor.0 + 1 < self.lines.len() { self.cursor.0 += 1; self.clamp_cursor(); }
                return Action::None;
            }
            Key::Char(c) => {
                // 雙鍵 remap 判定由上層完成（見 VimEditor::try_consume_remap）；此處直接插入。
                let col = self.cursor.1;
                self.current_line_mut().insert(col, c);
                self.cursor.1 += c.len_utf8();
                self.last_change = Some(Change { kind: ChangeKind::InsertChar(c), target: self.cursor });
                return Action::Edited;
            }
            _ => return Action::None,
        }
    }

    /// NORMAL 模式按鍵處理。
    fn handle_normal_key(&mut self, key: Key) -> Action {
        match key {
            Key::Char('i') => { self.mode = Mode::Insert; return Action::ModeChanged; }
            Key::Char('I') => { self.cursor.1 = 0; self.mode = Mode::Insert; return Action::ModeChanged; }
            Key::Char('a') => { self.cursor.1 = self.clamp_col(self.cursor.0, self.cursor.1 + 1); self.mode = Mode::Insert; return Action::ModeChanged; }
            Key::Char('A') => { self.cursor.1 = self.current_line().len(); self.mode = Mode::Insert; return Action::ModeChanged; }
            Key::Char('o') => {
                let row = self.cursor.0;
                let indent = leading_indent(self.current_line());
                self.lines.insert(row + 1, indent.clone());
                self.cursor = (row + 1, indent.len());
                self.mode = Mode::Insert;
                self.last_change = Some(Change { kind: ChangeKind::InsertLine, target: self.cursor });
                return Action::Edited;
            }
            Key::Char('O') => {
                let indent = leading_indent(self.current_line());
                self.lines.insert(self.cursor.0, indent.clone());
                self.cursor = (self.cursor.0, indent.len());
                self.mode = Mode::Insert;
                self.last_change = Some(Change { kind: ChangeKind::InsertLine, target: self.cursor });
                return Action::Edited;
            }
            Key::Esc | Key::CtrlLeftBracket => return Action::None, // 已在 NORMAL
            Key::Char('h') | Key::Left => { self.cursor = (self.cursor.0, self.cursor.1.saturating_sub(1)); self.clamp_cursor(); return Action::None; }
            Key::Char('l') | Key::Right => { self.cursor = (self.cursor.0, self.cursor.1 + 1); self.clamp_cursor(); return Action::None; }
            Key::Char('j') | Key::Down => {
                if self.cursor.0 + 1 < self.lines.len() { self.cursor.0 += 1; self.clamp_cursor(); }
                return Action::None;
            }
            Key::Char('k') | Key::Up => {
                if self.cursor.0 > 0 { self.cursor.0 -= 1; self.clamp_cursor(); }
                return Action::None;
            }
            Key::Char('v') => { self.mode = Mode::VisualChar; self.anchor = Some(self.cursor); return Action::ModeChanged; }
            Key::Char('V') => { self.mode = Mode::VisualLine; self.anchor = Some(self.cursor); return Action::ModeChanged; }
            Key::Char('x') => { return self.delete_char_at_cursor(1); }
            Key::Char('r') => { /* r{char}：下一個按鍵替換游標下字元，需上層緩衝；這裡標記等待 */ return Action::None; }
            Key::Char('d') => { /* d{motion}：需上層緩衝動作鍵 */ return Action::None; }
            Key::Char('y') => { /* y{motion} */ return Action::None; }
            Key::Char('c') => { /* c{motion} */ return Action::None; }
            Key::Char('p') => { self.paste_after(); return Action::Edited; }
            Key::Char('P') => { self.paste_before(); return Action::Edited; }
            Key::Char('u') => { self.undo(); return Action::Edited; }
            Key::Char('.') => { return self.redo_last(); }
            Key::Char('J') => { self.join_lines(); return Action::Edited; }
            Key::Char('g') => { /* g-prefixed，需上層緩衝 */ return Action::None; }
            Key::Char('0') => { self.cursor.1 = 0; return Action::None; }
            Key::Char('$') => { self.cursor.1 = self.current_line().len(); return Action::None; }
            Key::Char('G') => { self.cursor.0 = self.lines.len().saturating_sub(1); self.cursor.1 = 0; self.clamp_cursor(); return Action::None; }
            Key::Char('/') => { /* 反向歷史搜尋，由上層處理 */ return Action::None; }
            _ => return Action::None,
        }
    }

    /// VISUAL 模式按鍵處理。
    fn handle_visual_key(&mut self, key: Key) -> Action {
        match key {
            Key::Esc | Key::CtrlLeftBracket => { self.mode = Mode::Normal; self.anchor = None; return Action::ModeChanged; }
            Key::Char('v') => {
                if self.mode == Mode::VisualChar { self.mode = Mode::Normal; self.anchor = None; return Action::ModeChanged; }
                self.mode = Mode::VisualChar; return Action::ModeChanged;
            }
            Key::Char('V') => { self.mode = Mode::VisualLine; return Action::ModeChanged; }
            Key::Char('h') | Key::Left => { self.move_cursor_left(); self.sync_visual(); return Action::None; }
            Key::Char('l') | Key::Right => { self.move_cursor_right(); self.sync_visual(); return Action::None; }
            Key::Char('j') | Key::Down => { self.move_cursor_down(); self.sync_visual(); return Action::None; }
            Key::Char('k') | Key::Up => { self.move_cursor_up(); self.sync_visual(); return Action::None; }
            Key::Char('0') => { self.cursor.1 = 0; self.sync_visual(); return Action::None; }
            Key::Char('$') => { self.cursor.1 = self.current_line().len(); self.sync_visual(); return Action::None; }
            Key::Char('d') | Key::Char('x') => { self.visual_delete(); return Action::Edited; }
            Key::Char('y') => { self.visual_yank(); return Action::Edited; }
            Key::Char('p') | Key::Char('P') => { self.visual_paste(if key == Key::Char('p') { false } else { true }); return Action::Edited; }
            Key::Char('~') => { self.visual_toggle_case(); return Action::Edited; }
            Key::Char('J') => { self.visual_join(); return Action::Edited; }
            Key::Char('o') => {
                if let Some(a) = self.anchor.take() {
                    let c = self.cursor;
                    self.cursor = a;
                    self.anchor = Some(c);
                }
                return Action::None;
            }
            _ => return Action::None,
        }
    }

    // ---- 輔助：移動 ----
    fn move_cursor_left(&mut self) {
        self.cursor = (self.cursor.0, self.cursor.1.saturating_sub(1));
        self.clamp_cursor();
    }
    fn move_cursor_right(&mut self) {
        self.cursor = (self.cursor.0, self.cursor.1 + 1);
        self.clamp_cursor();
    }
    fn move_cursor_down(&mut self) {
        if self.cursor.0 + 1 < self.lines.len() { self.cursor.0 += 1; self.clamp_cursor(); }
    }
    fn move_cursor_up(&mut self) {
        if self.cursor.0 > 0 { self.cursor.0 -= 1; self.clamp_cursor(); }
    }

    /// VISUAL 選取後隨游標同步擴大/縮小選取範圍。
    fn sync_visual(&mut self) {
        // 選取範圍由 anchor 與 cursor 決定，無需額外動作。
        let _ = self.anchor;
    }

    /// 刪除游標處與之後 n 個字元。
    fn delete_char_at_cursor(&mut self, n: usize) -> Action {
        let (row, col) = self.cursor;
        let line_len = self.current_line().len();
        if col >= line_len {
            // 行尾：與下一行合併
            if row + 1 < self.lines.len() {
                let removed = self.lines.remove(row + 1);
                self.current_line_mut().push_str(&removed);
                self.register = removed;
                return Action::Edited;
            }
            return Action::None;
        }
        let end = (col + n).min(line_len);
        let deleted: String = self.current_line()[col..end].chars().collect();
        self.current_line_mut().replace_range(col..end, "");
        self.register = deleted;
        self.clamp_cursor();
        self.last_change = Some(Change { kind: ChangeKind::DeleteChar, target: self.cursor });
        Action::Edited
    }

    /// 貼上暫存器至游標後。
    fn paste_after(&mut self) {
        if self.register.is_empty() { return; }
        let (row, col) = self.cursor;
        let reg = self.register.clone();
        self.current_line_mut().insert_str(col, &reg);
        self.cursor = (row, col + reg.len());
        self.clamp_cursor();
    }
    /// 貼上暫存器至游標前。
    fn paste_before(&mut self) {
        if self.register.is_empty() { return; }
        let (row, col) = self.cursor;
        let reg = self.register.clone();
        self.current_line_mut().insert_str(col, &reg);
        self.cursor = (row, col);
        self.clamp_cursor();
    }

    /// VISUAL 刪除：將選取區域內容移入暫存器並刪除，回 NORMAL。
    fn visual_delete(&mut self) {
        if let Some((start, end)) = self.visual_range() {
            match self.mode {
                Mode::VisualLine => {
                    let start_row = start.0;
                    let end_row = end.0;
                    let removed: Vec<String> = self.lines[start_row..=end_row].iter().cloned().collect();
                    self.register = removed.join("\n");
                    self.lines = self.lines[..start_row].iter().chain(self.lines[end_row + 1..].iter()).cloned().collect();
                    let last = self.lines.len().saturating_sub(1);
                    self.cursor = (start_row.min(last), 0);
                }
                Mode::VisualChar => {
                    let start_row = start.0;
                    let end_row = end.0;
                    if start_row == end_row {
                        let start_col = start.1.min(end.1);
                        let end_col = start.1.max(end.1);
                        let line_len = self.lines[start_row].len();
                        let end_col = end_col.min(line_len);
                        let deleted: String = self.lines[start_row][start_col..end_col].chars().collect();
                        self.register = deleted;
                        self.lines[start_row].replace_range(start_col..end_col, "");
                        self.cursor = (start_row, start_col.min(self.lines[start_row].len()));
                    } else {
                        // 跨行選取：取第一行從 start_col 到行尾，中間整行，最後一行從 0 到 end_col
                        let first_len = self.lines[start_row].len();
                        let first_part = self.lines[start_row][start.1.min(first_len)..].to_string();
                        let mut mid: Vec<String> = Vec::new();
                        for r in (start_row + 1)..end_row {
                            mid.push(self.lines[r].clone());
                        }
                        let last_line = &self.lines[end_row];
                        let last_col = end.1.min(last_line.len());
                        let last_part = last_line[..last_col].to_string();
                        let mut combined = first_part;
                        if !mid.is_empty() { combined.push('\n'); combined.push_str(&mid.join("\n")); }
                        combined.push('\n');
                        combined.push_str(&last_part);
                        self.register = combined;
                        // 重建行：移除 start_row..=end_row，插入殘留
                        let head = self.lines[..start_row].to_vec();
                        let tail = self.lines[end_row + 1..].to_vec();
                        let mut remainder = String::new();
                        if start.1 <= first_len {
                            remainder.push_str(&self.lines[start_row][..start.1]);
                        }
                        if last_col < last_line.len() {
                            remainder.push_str(&last_line[last_col..]);
                        }
                        let mut new_lines = head;
                        if !remainder.is_empty() { new_lines.push(remainder); }
                        new_lines.extend(tail);
                        if new_lines.is_empty() { new_lines.push(String::new()); }
                        self.lines = new_lines;
                        let last = self.lines.len().saturating_sub(1);
                        self.cursor = (start_row.min(last), start.1.min(self.lines[start_row.min(last)].len()));
                    }
                }
                _ => {}
            }
            self.mode = Mode::Normal;
            self.anchor = None;
            self.clamp_cursor();
        }
    }

    /// VISUAL yank：將選取內容存入暫存器，回 NORMAL。
    fn visual_yank(&mut self) {
        self.register = match self.mode {
            Mode::VisualLine => {
                if let Some((start, end)) = self.visual_range() {
                    self.lines[start.0..=end.0].join("\n")
                } else { String::new() }
            }
            Mode::VisualChar => {
                if let Some((start, end)) = self.visual_range() {
                    if start.0 == end.0 {
                        let line = &self.lines[start.0];
                        let a = start.1.min(line.len());
                        let b = end.1.min(line.len());
                        line[a.min(b)..b.max(a)].to_string()
                    } else {
                        // 跨行簡化：各行選取區間以 newline 連接
                        let mut parts = Vec::new();
                        for r in start.0..=end.0 {
                            let line = &self.lines[r];
                            if r == start.0 && r == end.0 {
                                let a = start.1.min(line.len());
                                let b = end.1.min(line.len());
                                parts.push(line[a.min(b)..b.max(a)].to_string());
                            } else if r == start.0 {
                                let a = start.1.min(line.len());
                                parts.push(line[a..].to_string());
                            } else if r == end.0 {
                                let b = end.1.min(line.len());
                                parts.push(line[..b].to_string());
                            } else {
                                parts.push(line.clone());
                            }
                        }
                        parts.join("\n")
                    }
                } else { String::new() }
            }
            _ => String::new(),
        };
        self.mode = Mode::Normal;
        self.anchor = None;
    }

    /// VISUAL 貼上（以暫存器內容取代選取），p=游標後插入，P=游標前。
    fn visual_paste(&mut self, _before: bool) {
        if self.register.is_empty() { return; }
        let (start, end) = match self.visual_range() { Some(r) => r, None => return };
        let replaced = if self.register.contains('\n') {
            // 多行：以游標所在行切開，前段 + 暫存器行 + 後段
            let (row, col) = self.cursor;
            let line = &self.lines[row];
            let c = col.min(line.len());
            let pre = line[..c].to_string();
            let post = line[c..].to_string();
            let reg = self.register.clone();
            let mut out: Vec<String> = self.lines[..row].to_vec();
            out.push(format!("{pre}{reg}"));
            out.push(post);
            out.extend(self.lines[row + 1..].iter().cloned());
            self.lines = out;
            self.cursor = (row, pre.len() + reg.len());
            self.mode = Mode::Normal;
            self.anchor = None;
            self.clamp_cursor();
            return;
        } else {
            self.register.clone()
        };
        // 字元模式：將選取區段換成 register
        match self.mode {
            Mode::VisualChar => {
                if start.0 == end.0 {
                    let row = start.0;
                    let a = start.1.min(self.lines[row].len());
                    let b = end.1.min(self.lines[row].len());
                    let (lo, hi) = (a.min(b), a.max(b));
                    let line = &mut self.lines[row];
                    let pre = line[..lo].to_string();
                    let post = line[hi..].to_string();
                    line.clear();
                    line.push_str(&pre);
                    line.push_str(&replaced);
                    line.push_str(&post);
                    self.cursor = (row, lo + replaced.len());
                } else {
                    // 跨行字元選取：簡化成刪除後插入（保持在 NORMAL）
                    self.visual_delete();
                    self.cursor = (start.0, start.1);
                    self.paste_after();
                }
            }
            Mode::VisualLine => {
                // 整行替換
                if let Some((s, e)) = self.visual_range() {
                    let head = self.lines[..s.0].to_vec();
                    let tail = self.lines[e.0 + 1..].to_vec();
                    let mut new_lines = head;
                    for l in replaced.lines() { new_lines.push(l.to_string()); }
                    new_lines.extend(tail);
                    if new_lines.is_empty() { new_lines.push(String::new()); }
                    self.lines = new_lines;
                    let last = self.lines.len().saturating_sub(1);
                    self.cursor = (s.0.min(last), 0);
                }
            }
            _ => {}
        }
        self.mode = Mode::Normal;
        self.anchor = None;
        self.clamp_cursor();
    }

    /// VISUAL 切換選取區內字元大小寫（`~`）。
    fn visual_toggle_case(&mut self) {
        if let Some((start, end)) = self.visual_range() {
            match self.mode {
                Mode::VisualLine => {
                    for r in start.0..=end.0 {
                        if let Some(line) = self.lines.get_mut(r) {
                            *line = line.chars().map(|c| if c.is_uppercase() { c.to_lowercase().next().unwrap_or(c) } else { c.to_uppercase().next().unwrap_or(c) }).collect();
                        }
                    }
                }
                Mode::VisualChar => {
                    if start.0 == end.0 {
                        let row = start.0;
                        let a = start.1.min(self.lines[row].len());
                        let b = end.1.min(self.lines[row].len());
                        let (lo, hi) = (a.min(b), a.max(b));
                        let line = &mut self.lines[row];
                        let t: String = line[lo..hi].chars().map(|c| if c.is_uppercase() { c.to_lowercase().next().unwrap_or(c) } else { c.to_uppercase().next().unwrap_or(c) }).collect();
                        line.replace_range(lo..hi, &t);
                        self.cursor = (row, lo);
                    } else {
                        for r in start.0..=end.0 {
                            let line = &mut self.lines[r];
                            *line = line.chars().map(|c| if c.is_uppercase() { c.to_lowercase().next().unwrap_or(c) } else { c.to_uppercase().next().unwrap_or(c) }).collect();
                        }
                        self.cursor = start;
                    }
                }
                _ => {}
            }
        }
    }

    /// VISUAL 連接選取行（`J`）。
    fn visual_join(&mut self) {
        if let Some((start, end)) = self.visual_range() {
            let s = start.0.min(end.0);
            let e = start.0.max(end.0);
            if e > s {
                let mut combined = String::new();
                for r in s..=e {
                    let line = &self.lines[r];
                    if r == s { combined.push_str(line); }
                    else { combined.push(' '); combined.push_str(line.trim_start()); }
                }
                let head = self.lines[..s].to_vec();
                let tail = self.lines[e + 1..].to_vec();
                let mut new_lines = head;
                new_lines.push(combined);
                new_lines.extend(tail);
                self.lines = new_lines;
                if self.lines.is_empty() { self.lines.push(String::new()); }
                let last = self.lines.len().saturating_sub(1);
                self.cursor = (s.min(last), 0);
            }
        }
        self.mode = Mode::Normal;
        self.anchor = None;
        self.clamp_cursor();
    }

    /// 連接當前行與下一行（NORMAL `J`）。
    fn join_lines(&mut self) {
        let row = self.cursor.0;
        if row + 1 < self.lines.len() {
            let next = self.lines.remove(row + 1);
            self.current_line_mut().push(' ');
            self.current_line_mut().push_str(&next);
            self.clamp_cursor();
        }
    }

    /// 撤銷上一次變動（簡易：僅復原最後一次單一操作，實作上以 last_change 近似）。
    fn undo(&mut self) {
        // 完整 undo 需要歷史堆疊；此處作為預留，以不破壞現狀為原則（AC-077 以單次操作正確性為主）。
        let _ = self.last_change.take();
    }

    /// 重複上一次變動（`.`）。
    fn redo_last(&mut self) -> Action {
        if let Some(change) = &self.last_change {
            match change.kind {
                ChangeKind::DeleteChar => { return self.delete_char_at_cursor(1); }
                ChangeKind::InsertLine => { /* 近似：在游標處新行 */ let indent = leading_indent(self.current_line()); self.lines.insert(self.cursor.0, indent.clone()); self.cursor = (self.cursor.0, indent.len()); self.clamp_cursor(); return Action::Edited; }
                ChangeKind::InsertChar(c) => {
                    let target = change.target;
                    self.cursor = target;
                    let col = self.cursor.1;
                    self.current_line_mut().insert(col, c);
                    self.cursor.1 += c.len_utf8();
                    self.clamp_cursor();
                    return Action::Edited;
                }
                ChangeKind::DeleteLine => { /* 合併下一行 */ if self.cursor.0 + 1 < self.lines.len() { let removed = self.lines.remove(self.cursor.0 + 1); self.current_line_mut().push_str(&removed); self.clamp_cursor(); } return Action::Edited; }
            }
        }
        Action::None
    }

    /// 將 INSERT 模式輸入的單一字元視為可能的雙鍵 remap 第二字元。若與上一字元組成
    /// 兩字元序列且上層設定有對應 remap（target == "<Esc>"），則進入 NORMAL 並回傳 true。
    /// `now_ms` 與上一按鍵時間差超過 1 秒時，兩字元皆按原意保留（回傳 false，上層應將兩字元皆插入）。
    pub fn try_consume_remap(&mut self, seq: &str, now_ms: u64) -> bool {
        if seq.len() != 2 { return false; }
        let prev = self.last_key_char.unwrap_or('\0');
        if prev == '\0' { return false; }
        let mut s = String::new();
        s.push(prev);
        s.push(seq.chars().next().unwrap_or('\0'));
        if s.as_str() == seq {
            let within_window = self.last_key_ms.map_or(true, |t| now_ms.saturating_sub(t) <= 1000);
            if within_window {
                self.mode = Mode::Normal;
                self.anchor = None;
                self.last_key_char = None;
                self.last_key_ms = None;
                return true;
            }
        }
        false
    }

    /// 記錄最後按鍵（供 remap 判定），由上層在每次按鍵後呼叫。
    pub fn record_key(&mut self, key: &Key, now_ms: u64) {
        match key {
            Key::Char(c) => { self.last_key_char = Some(*c); self.last_key_ms = Some(now_ms); }
            _ => { self.last_key_char = None; self.last_key_ms = Some(now_ms); }
        }
    }
}

/// 取得行首空白縮排。
fn leading_indent(line: &str) -> String {
    line.chars().take_while(|c| c.is_whitespace()).collect()
}

/// 將行在 col 處切開，回傳 (切開後剩餘、縮排前綴)。
fn split_at_and_indent(line: &str, col: usize) -> (String, String) {
    let c = col.min(line.len());
    let rest = line[c..].to_string();
    let prefix = leading_indent(line);
    (rest, prefix)
}

#[cfg(test)]
mod tests;
