//! `ommd statusline` — 設定與查詢 statusLine（REQ-076 / FR-076-05）。
//!
//! `/statusline <描述>`：根據描述產生腳本並寫入 `statusLine` 設定區段；
//! `/statusline delete|clear|remove`：從設定中移除 `statusLine`。
//!
//! 設定檔寫入與腳本產生為領域邏輯，位於
//! `oh_my_moda_config::settings::statusline`；本模組僅做參數解析與輸出分派。

use crate::*;
use clap::Args;
use oh_my_moda_config::permission_rules::writable_settings_path;
use oh_my_moda_config::settings::statusline;

/// `ommd statusline <描述>|delete|clear|remove` 參數。
#[derive(Debug, Args)]
pub(crate) struct StatusLineArgs {
    /// 狀態列腳本描述（與 Claude Code `/statusline` 語意一致）；
    /// 省略或為 delete/clear/remove 時表示移除。
    #[arg(value_name = "DESCRIPTION")]
    pub(crate) description: Option<String>,
}

/// 執行 `ommd statusline` 子命令。
pub(crate) fn run(args: StatusLineArgs) {
    crate::setup::restricted_mode::exit_if_write_refused("statusline");
    let description = match args.description.as_deref() {
        Some("delete") | Some("clear") | Some("remove") | None => {
            match statusline::remove_status_line(&writable_settings_path()) {
                Ok(true) => println!("statusLine 已從設定中移除。"),
                Ok(false) => println!("設定中原本無 statusLine，無須移除。"),
                Err(e) => eprintln!("移除 statusLine 失敗：{e}"),
            }
            return;
        }
        Some(desc) => desc.to_string(),
    };

    match statusline::write_status_line(&writable_settings_path(), &description) {
        Ok(_) => println!("statusLine 已設定：{description}"),
        Err(e) => eprintln!("寫入 statusLine 失敗：{e}"),
    }
}
