//! 核准選單的按鍵（REQ-316 B 階段，SA-355）。畫面由 [`Host`]（CLI 的固定底部區）負責。
//!
//! 哪些輸入算回答（FR-316-19、20）：
//! - 只有選單顯示之後、輸入列為空時，單獨送達的按鍵才算；游標出現後的按鍵一定採用（D-300）；
//! - 貼上、一次送達的多個字、輸入列有草稿時的所有按鍵，都交給 [`Host::absorb`] 編輯草稿；
//! - 草稿剛清空的 [`COOLDOWN`] 內，按鍵仍算草稿：使用者可能還在打字。
//!
//! 選單只回報選了第幾項，意義由呼叫端決定。

use super::*;
use std::sync::OnceLock;

/// 草稿清空後多久才接受回答。
const COOLDOWN: Duration = Duration::from_millis(500);

/// 問題與選項；都是程式自己的文字，或已轉換過的內容，各為一行。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Menu {
    pub question: String,
    pub options: Vec<String>,
    /// Shift+Tab（`ESC [ Z`）選定的項目；`None` 表示沒有對應選項，Shift+Tab 不作用（REQ-316 FR-316-10）。
    pub back_tab: Option<usize>,
}

/// 選單顯示的狀態。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shown {
    /// 剛畫出，還沒清掉更早的按鍵：不接受選擇，沒有游標與按鍵提示。
    #[default]
    Opening,
    /// 輸入列有草稿：按鍵都屬於草稿，沒有游標。
    Drafting,
    /// 游標在第幾項；可以回答。
    Cursor(usize),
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
/// 被 [`cancel_prompts`] 或 Esc 中斷、EOF、Ctrl+D 時為錯誤，一律視為拒絕；Esc 的處理同 [`ask_line`]。
pub fn ask_menu(menu: &Menu, show: impl FnOnce() -> io::Result<()>) -> io::Result<Option<usize>> {
    let Some(host) = HOST.get().filter(|host| (host.rows_above)(menu).is_some()) else { return Ok(None) };
    let mut prompt = Prompt::start(Kind::Menu)?;
    (host.absorb)();
    show()?;
    let mut asking = Asking { cursor: 0, drafting: has_pending(), cleared: None };
    // 先畫沒有游標的選單，清掉更早的按鍵後才顯示游標：畫面已可回答卻丟棄按鍵的話，回答會遺失（D-300）。
    if !(host.draw)(menu, if asking.drafting { Shown::Drafting } else { Shown::Opening }) {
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
        if !(host.draw)(menu, asking.shown()) {
            return Ok(None);
        }
        let Some(bytes) = prompt.read_ready(host.idle)? else { return Ok(None) };
        if bytes.is_empty() {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if let Some(chosen) = asking.press(host, &bytes, menu.options.len(), menu.back_tab)? {
            return Ok(Some(chosen));
        }
    }
}

struct Asking {
    cursor: usize,
    /// 輸入列有草稿。
    drafting: bool,
    /// 草稿清空的時間。
    cleared: Option<Instant>,
}

impl Asking {
    fn shown(&self) -> Shown {
        if self.drafting { Shown::Drafting } else { Shown::Cursor(self.cursor) }
    }

    /// 處理一次送達的位元組；選定時回傳項目。
    fn press(&mut self, host: &Host, bytes: &[u8], options: usize, back_tab: Option<usize>) -> io::Result<Option<usize>> {
        let (esc, rest) = split_esc(bytes);
        if esc {
            if self.drafting {
                self.draft(host, &rest);
            }
            report_esc();
            return Err(cancelled());
        }
        let settling = self.cleared.is_some_and(|at| at.elapsed() < COOLDOWN);
        match if self.drafting || settling { Press::Draft } else { classify(&rest) } {
            Press::Draft => self.draft(host, &rest),
            Press::Move(by) => self.cursor = (self.cursor as isize + by).rem_euclid(options as isize) as usize,
            Press::Enter => return Ok(Some(self.cursor)),
            Press::Number(n) if n < options => return Ok(Some(n)),
            Press::BackTab => {
                if let Some(chosen) = back_tab {
                    return Ok(Some(chosen));
                }
            }
            Press::Eof => return Err(io::ErrorKind::UnexpectedEof.into()),
            Press::Number(_) | Press::Nothing => {}
        }
        Ok(None)
    }

    fn draft(&mut self, host: &Host, bytes: &[u8]) {
        // Ctrl+D 只在輸入列為空時有意義。
        let bytes: Vec<u8> = bytes.iter().copied().filter(|&b| b != CTRL_D).collect();
        if bytes.is_empty() {
            return;
        }
        push_pending(&bytes);
        (host.absorb)();
        let before = std::mem::replace(&mut self.drafting, has_pending());
        if before && !self.drafting {
            self.cleared = Some(Instant::now());
        }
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
