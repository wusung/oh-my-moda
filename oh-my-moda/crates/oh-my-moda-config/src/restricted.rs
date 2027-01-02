//! REQ-050 FR-050-01（SA-050）：本行程是否為 `--restricted`。
//!
//! 啟動時決定一次（cli `args/launch_paths.rs`，早於任何設定檔的 `env` 寫進行程），之後只讀；
//! 設定檔的 `env` 不能啟用或關閉。受限時不讀的設定來源見各讀取點的 [`active`]。

use std::sync::atomic::{AtomicBool, Ordering};

const VARS: [&str; 2] = ["OMMD_RESTRICTED", "CLAUDE_CODE_RESTRICTED"];

static ACTIVE: AtomicBool = AtomicBool::new(false);

/// 受限時拒絕寫入設定檔的說明。
pub const WRITE_REFUSED: &str = "受限模式（--restricted）不寫入設定檔";

/// 寫入使用者、專案、local 設定或外掛登錄之前呼叫（REQ-050 FR-050-06）。
pub fn check_write() -> Result<(), &'static str> {
    if active() { Err(WRITE_REFUSED) } else { Ok(()) }
}

/// 依旗標與啟動環境決定，回傳結果。旗標優先，環境設為 `0` 不能關閉旗標。
pub fn init(flag: bool) -> bool {
    let value = requested(flag, |name| std::env::var(name).ok());
    ACTIVE.store(value, Ordering::SeqCst);
    value
}

/// 受限模式啟用中。
pub fn active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

/// 環境變數只認 `1`。
fn requested(flag: bool, var: impl Fn(&str) -> Option<String>) -> bool {
    flag || VARS.iter().any(|name| var(name).is_some_and(|v| v == "1"))
}

#[cfg(test)]
mod tests;
