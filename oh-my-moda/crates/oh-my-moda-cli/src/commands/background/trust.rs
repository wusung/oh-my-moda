//! D-113（FR-292-06）：同一資料夾的背景工作階段沿用啟動時的單次信任。
//!
//! 環境變數在啟動時已從行程移除，不依賴繼承；改以 `--trust-workspace` 旗標傳給 worker 並記在 argv。

use crate::Args;

pub(crate) const FLAG: &str = "--trust-workspace";

/// 以環境變數表示信任時，需要補給 worker 的旗標；命令列已有旗標時不重複。
pub(super) fn inherited(args: &Args) -> impl Iterator<Item = String> + use<> {
    let needed = oh_my_moda_config::trust::run_requested() && !args.trust_workspace;
    needed.then(|| FLAG.to_string()).into_iter()
}

/// 記錄的命令是否表示信任（`--` 之後是提示文字，不算）。
pub(super) fn recorded(argv: &[String]) -> bool {
    argv.iter().take_while(|a| *a != "--").any(|a| a == FLAG)
}

/// 從命令移除信任旗標（`--` 之後的提示文字不動）。
pub(super) fn forget(argv: &mut Vec<String>) {
    let mut options = true;
    argv.retain(|a| {
        options &= a != "--";
        !(options && a == FLAG)
    });
}

#[cfg(test)]
mod tests;
