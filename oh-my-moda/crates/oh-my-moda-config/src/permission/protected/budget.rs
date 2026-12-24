//! 展開後內容的總量上限（D-194）。變數、位置參數與大括號會讓很短的命令展開成很長的內容，
//! 而且逐層加倍；一律先計量再複製，超過時停止展開，由呼叫端從嚴處理。

use std::cell::Cell;
use std::rc::Rc;

/// 還可以使用的字元數；複製出來的每一份共用同一個總量。
#[derive(Clone)]
pub(in crate::permission) struct Budget(Rc<Cell<usize>>);

impl Budget {
    pub fn new(chars: usize) -> Self {
        Budget(Rc::new(Cell::new(chars)))
    }

    /// 先扣除再使用；不夠時回傳 `false`，之後也都不夠。
    #[must_use]
    pub fn take(&self, chars: usize) -> bool {
        let left = self.0.get().checked_sub(chars);
        self.0.set(left.unwrap_or(0));
        left.is_some()
    }
}

/// 一個命令中各種展開的總量；各層內嵌腳本共用。
#[derive(Clone)]
pub(in crate::permission) struct Budgets {
    /// 內嵌腳本、引數與環境變數。
    pub scripts: Budget,
    /// 刪除目標與檔案引數中的變數。
    pub targets: Budget,
    /// 沒有走訪的腳本：只為了找出其中是否有刪除命令。
    pub skimmed: Budget,
}

impl Budgets {
    pub fn new() -> Self {
        Budgets { scripts: Budget::new(50_000), targets: Budget::new(50_000), skimmed: Budget::new(200_000) }
    }
}
