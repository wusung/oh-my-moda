//! 核准選單的按鍵（REQ-316 B 階段，SA-355）。畫面由 [`Host`]（CLI 的固定底部區）負責。
//!
//! 哪些輸入算回答（FR-316-19、20）：
//! - 只有選單顯示之後、輸入列為空時，單獨送達的按鍵才算；游標出現後的按鍵一定採用（D-300）；
//! - 貼上、一次送達的多個字、輸入列有草稿時的所有按鍵，都交給 [`Host::absorb`] 編輯草稿；
//! - 草稿剛清空的 [`COOLDOWN`] 內，按鍵仍算草稿：使用者可能還在打字。
//!
//! 選單只回報選了第幾項與輸入的文字，意義由呼叫端決定。
//!
//! 輸入文字（FR-316-21、22）：在 [`Input::Amend`] 的項目按 Tab，或在 [`Input::Rule`] 的項目直接打字、退格，就開始輸入。
//! 輸入時所有文字都進該項目，包含貼上與數字；Enter 送出，↑、↓ 離開並保留文字，Esc 仍中斷整個詢問。

mod field;

use super::*;
use field::Editor;
use std::sync::OnceLock;

/// 草稿清空後多久才接受回答。
const COOLDOWN: Duration = Duration::from_millis(500);

/// 選項可以輸入的文字；使用者輸入的內容就存在這裡，離開該項目或縮放後都還在。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Input {
    /// 不能輸入。
    #[default]
    None,
    /// 附加說明（按 Tab 開始）。
    Amend(String),
    /// 可以直接修改的規則；選項文字為 `prefix` 加 `text`。
    Rule { prefix: String, text: String },
}

/// 問題與選項；都是程式自己的文字，或已轉換過的內容，各為一行。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Menu {
    pub question: String,
    pub options: Vec<String>,
    /// Shift+Tab（`ESC [ Z`）選定的項目；`None` 表示沒有對應選項，Shift+Tab 不作用（REQ-316 FR-316-10）。
    pub back_tab: Option<usize>,
    /// `back_tab` 沒有值時：游標在這一項按 Shift+Tab 與 Tab 相同，開始輸入附加說明（REQ-407 FR-407-16）。
    pub amend_on_back_tab: Option<usize>,
    /// 各選項可以輸入的文字，順序同 `options`；沒有列出的不能輸入。
    pub inputs: Vec<Input>,
    /// 規則無效的原因，由 [`ask_menu`] 寫入；呼叫端留空。
    pub notice: Option<String>,
}

/// 選定的項目。`text` 是附加說明或規則；沒有輸入、只有空白，或該項目不能輸入時為 `None`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    pub item: usize,
    pub text: Option<String>,
}

/// 檢查規則文字；`Err` 是顯示給使用者的原因，為一行。
pub type RuleCheck<'a> = dyn Fn(&str) -> Result<(), String> + 'a;

/// 選單顯示的狀態。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shown {
    /// 剛畫出，還沒清掉更早的按鍵：不接受選擇，沒有游標與按鍵提示。
    #[default]
    Opening,
    /// 輸入列有草稿：按鍵都屬於草稿，沒有游標。
    Drafting,
    /// 游標在第幾項；可以回答。`editing`：正在輸入該項的文字時，文字游標的位元組位置。
    Cursor { index: usize, editing: Option<usize> },
}

/// 畫出選單的一方。各函式由詢問的執行緒呼叫，此時持有 stdin。
pub struct Host {
    /// 選單上方還有幾列可以顯示內容；放不下選單，或沒有固定底部區時為 `None`。
    pub rows_above: fn(&Menu) -> Option<usize>,
    /// 畫出選單。放不下時回傳 `false`。
    pub draw: fn(&Menu, Shown) -> bool,
    /// 處理縮放；底部區已停用時回傳 `false`。
    pub idle: fn() -> bool,
    /// `stdin_gate` 有新的草稿位元組：按過 Enter 的行排入佇列，其餘留在輸入列。
    pub absorb: fn(),
}

static HOST: OnceLock<Host> = OnceLock::new();

/// 登記畫出選單的一方；只能登記一次。
pub fn set_menu_host(host: Host) {
    let _ = HOST.set(host);
}

/// 選單上方可顯示內容的列數；`None` 表示要改用 [`ask_line`]。
pub fn menu_rows_above(menu: &Menu) -> Option<usize> {
    (HOST.get()?.rows_above)(menu)
}

/// 印出內容（`show`）並顯示選單，回傳選定的項目。`None`：放不下，呼叫端改用文字詢問，已按的鍵不得沿用。
/// 規則送出前以 `check` 檢查；無效時顯示原因並留在詢問。
/// 被 [`cancel_prompts`] 或 Esc 中斷、EOF、Ctrl+D 時為錯誤，一律視為拒絕；Esc 的處理同 [`ask_line`]。
pub fn ask_menu(menu: &Menu, show: impl FnOnce() -> io::Result<()>, check: &RuleCheck) -> io::Result<Option<Chosen>> {
    let Some(host) = HOST.get().filter(|host| (host.rows_above)(menu).is_some()) else { return Ok(None) };
    let mut prompt = Prompt::start(Kind::Menu)?;
    (host.absorb)();
    show()?;
    let mut menu = menu.clone();
    let mut asking = Asking { cursor: 0, editor: None, drafting: has_pending(), cleared: None };
    // 先畫沒有游標的選單，清掉更早的按鍵後才顯示游標：畫面已可回答卻丟棄按鍵的話，回答會遺失（D-300）。
    if !(host.draw)(&menu, if asking.drafting { Shown::Drafting } else { Shown::Opening }) {
        return Ok(None);
    }
    // 內容印到一半時按的鍵，使用者還沒看到選單。
    let (esc, early) = split_esc(&prompt.take_ready()?);
    asking.draft(host, &early);
    if esc {
        report_esc();
        return Err(cancelled());
    }
    loop {
        if !(host.draw)(&menu, asking.shown()) {
            return Ok(None);
        }
        let Some(bytes) = prompt.read_ready(host.idle)? else { return Ok(None) };
        if bytes.is_empty() {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if let Some(chosen) = asking.press(host, &bytes, &mut menu, check)? {
            return Ok(Some(chosen));
        }
    }
}

struct Asking {
    cursor: usize,
    /// 正在輸入游標所在項目的文字。
    editor: Option<Editor>,
    /// 輸入列有草稿。
    drafting: bool,
    /// 草稿清空的時間。
    cleared: Option<Instant>,
}

impl Asking {
    fn shown(&self) -> Shown {
        if self.drafting {
            Shown::Drafting
        } else {
            Shown::Cursor { index: self.cursor, editing: self.editor.as_ref().map(Editor::caret) }
        }
    }

    /// 處理一次送達的位元組；選定時回傳結果。
    fn press(&mut self, host: &Host, bytes: &[u8], menu: &mut Menu, check: &RuleCheck) -> io::Result<Option<Chosen>> {
        let (esc, rest) = split_esc(bytes);
        if esc {
            if self.drafting {
                self.draft(host, &rest);
            }
            report_esc();
            return Err(cancelled());
        }
        if self.editor.is_some() {
            return Ok(self.edit(&rest, menu, check));
        }
        let settling = self.cleared.is_some_and(|at| at.elapsed() < COOLDOWN);
        if self.drafting || settling {
            self.draft(host, &rest);
            return Ok(None);
        }
        if let Some((editor, first)) = start_editing(menu.inputs.get(self.cursor), &rest) {
            self.editor = Some(editor);
            return Ok(if first { self.edit(&rest, menu, check) } else { None });
        }
        match classify(&rest) {
            Press::Draft => self.draft(host, &rest),
            Press::Move(by) => self.move_by(by, menu),
            Press::Enter => return Ok(self.choose(self.cursor, menu, check)),
            Press::Number(n) if n < menu.options.len() => return Ok(self.choose(n, menu, check)),
            Press::BackTab => match menu.back_tab {
                Some(chosen) => return Ok(self.choose(chosen, menu, check)),
                None if menu.amend_on_back_tab == Some(self.cursor) => {
                    self.editor = start_editing(menu.inputs.get(self.cursor), b"\t").map(|(editor, _)| editor);
                }
                None => {}
            },
            Press::Eof => return Err(io::ErrorKind::UnexpectedEof.into()),
            Press::Number(_) | Press::Nothing => {}
        }
        Ok(None)
    }

    /// 輸入中：只有 Enter 與上下鍵是按鍵，其餘都是文字。貼上到一半時全部是文字。
    fn edit(&mut self, bytes: &[u8], menu: &mut Menu, check: &RuleCheck) -> Option<Chosen> {
        if !self.editor.as_ref()?.pasting() {
            match classify(bytes) {
                Press::Enter => return self.choose(self.cursor, menu, check),
                Press::Move(by) => {
                    self.move_by(by, menu);
                    return None;
                }
                _ => {}
            }
        }
        if let Some(Input::Amend(text) | Input::Rule { text, .. }) = menu.inputs.get_mut(self.cursor) {
            self.editor.as_mut()?.feed(text, bytes);
        }
        menu.notice = None;
        None
    }

    fn move_by(&mut self, by: isize, menu: &mut Menu) {
        self.editor = None;
        menu.notice = None;
        self.cursor = (self.cursor as isize + by).rem_euclid(menu.options.len() as isize) as usize;
    }

    /// 選定第 `item` 項。規則無效時不選定：游標移到該項，顯示原因，繼續輸入。
    fn choose(&mut self, item: usize, menu: &mut Menu, check: &RuleCheck) -> Option<Chosen> {
        let (text, is_rule) = match menu.inputs.get(item) {
            Some(Input::Amend(text)) => (text.clone(), false),
            Some(Input::Rule { text, .. }) => (text.clone(), true),
            _ => (String::new(), false),
        };
        let text = Some(text).filter(|text| !text.trim().is_empty());
        if let Some(Err(reason)) = text.as_deref().filter(|_| is_rule).map(check) {
            menu.notice = Some(reason);
            self.cursor = item;
            self.editor = Some(Editor::new(true, text.as_deref().unwrap_or_default()));
            return None;
        }
        Some(Chosen { item, text })
    }

    fn draft(&mut self, host: &Host, bytes: &[u8]) {
        // 輸入列為空時開頭的 Ctrl+D 沒有作用；有草稿時它刪除游標後的字。
        let skip = if has_pending() { 0 } else { bytes.iter().take_while(|&&b| b == CTRL_D).count() };
        let bytes = &bytes[skip..];
        if bytes.is_empty() {
            return;
        }
        push_pending(bytes);
        (host.absorb)();
        // 草稿清空後留下的 Ctrl+D 是給提示框的，不算草稿。
        if peek_pending() == [CTRL_D] {
            take_pending_bytes();
        }
        let before = std::mem::replace(&mut self.drafting, has_pending());
        if before && !self.drafting {
            self.cleared = Some(Instant::now());
        }
    }
}

/// 單獨送達的 `bytes` 是否開始輸入該項目；第二個值表示這個按鍵本身也是文字（規則的第一個字或退格）。
fn start_editing(input: Option<&Input>, bytes: &[u8]) -> Option<(Editor, bool)> {
    match input? {
        Input::Amend(text) if bytes == b"\t" => Some((Editor::new(false, text), false)),
        Input::Rule { text, .. } => {
            let mut chars = std::str::from_utf8(bytes).ok()?.chars();
            let key = chars.next()?;
            let typed = chars.next().is_none() && (!key.is_control() || matches!(key, '\u{7f}' | '\u{8}'));
            typed.then(|| (Editor::new(true, text), true))
        }
        _ => None,
    }
}

const CTRL_D: u8 = 0x04;

/// 輸入列為空時，一次送達的位元組代表什麼。
#[derive(Debug, PartialEq, Eq)]
enum Press {
    /// 上下移動幾項；按住方向鍵時一次會送達數個。
    Move(isize),
    Enter,
    /// 數字鍵，由 0 起算。
    Number(usize),
    /// Shift+Tab：選定 [`Menu::back_tab`]。
    BackTab,
    Eof,
    /// 沒有作用的單一按鍵。
    Nothing,
    /// 不是單獨的按鍵：進草稿。
    Draft,
}

fn classify(bytes: &[u8]) -> Press {
    if let Some(by) = moves(bytes) {
        return Press::Move(by);
    }
    match bytes {
        [b'\r' | b'\n'] => Press::Enter,
        [CTRL_D] => Press::Eof,
        [ESC, b'[', b'Z'] => Press::BackTab,
        [n @ b'1'..=b'9'] => Press::Number(usize::from(n - b'1')),
        // 其他控制序列（功能鍵、Alt 組合）；貼上標記之後的內容要進草稿。
        [ESC, rest @ ..] if !bytes.starts_with(b"\x1b[200~") && one_sequence(rest) => Press::Nothing,
        _ => match std::str::from_utf8(bytes) {
            Ok(text) if text.chars().count() <= 1 => Press::Nothing,
            _ => Press::Draft,
        },
    }
}

/// 全部都是上下鍵時，合計移動幾項。
fn moves(mut bytes: &[u8]) -> Option<isize> {
    const KEYS: [(&[u8], isize); 6] =
        [(b"\x1b[A", -1), (b"\x1bOA", -1), (b"\x10", -1), (b"\x1b[B", 1), (b"\x1bOB", 1), (b"\x0e", 1)];
    let mut total = None;
    while !bytes.is_empty() {
        let (key, by) = KEYS.iter().find(|(key, _)| bytes.starts_with(key))?;
        bytes = &bytes[key.len()..];
        total = Some(total.unwrap_or(0) + by);
    }
    total
}

/// ESC 之後正好是一個序列：`[ … 結尾字元`、`O` 加一個字元，或 Alt 加一個字元。
fn one_sequence(rest: &[u8]) -> bool {
    match rest {
        [b'[', params @ .., last] => (0x40..=0x7e).contains(last) && params.iter().all(|b| (0x20..0x40).contains(b)),
        [b'O', _] | [_] => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests;
