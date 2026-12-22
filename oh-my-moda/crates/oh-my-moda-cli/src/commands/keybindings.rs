//! `ommd keybindings` — 建立或開啟 `~/.claude/keybindings.json` 並列出驗證結果 (REQ-078 / FR-078-02).
//!
//! 建檔、驗證與報告位於 `oh-my-moda-config::settings::keybindings`（library crate），
//! 與互動模式 `/keybindings` 共用；CLI 只做分派與輸出。

use oh_my_moda_config::settings::keybindings;

/// 執行 `ommd keybindings`：檔案不存在則以範本建立，然後輸出路徑與逐條驗證警告。
pub(crate) fn run() {
    let Some(path) = keybindings::default_keybindings_path() else {
        eprintln!("Error: cannot determine home directory for keybindings file");
        std::process::exit(1);
    };
    match keybindings::keybindings_report(&path) {
        Ok(report) => println!("{report}"),
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}
