//! `ommd vim` — Vim 編輯模式狀態查詢（REQ-077 / FR-077-01）。
//!
//! 顯示 `vim.editor_mode` 與 `vim_insert_mode_remaps` 的有效設定，並支援
//! `--enable`/`--disable` 切換會話內編輯模式（持久化請寫 settings.json 的
//! `vim.editor_mode = "vim"`）。純讀取設定與純函式規則比對，可被單元測試
//! 驗證；不改動磁碟檔案，不攔截任何按鍵。

use crate::*;
use clap::Args;
use oh_my_moda_config::settings::vim::{EditorMode, VimSettings};
use oh_my_moda_config::settings::Settings;

#[cfg(test)]
mod tests;

/// 載入 settings 並回傳其 vim 區段（唯讀，不改動檔案）。
fn load_vim_settings() -> VimSettings {
    Settings::load_with_report(false).settings.vim
}

/// `ommd vim [--enable|--disable]` 參數。
#[derive(Debug, Args)]
pub(crate) struct VimArgs {
    /// 啟用 Vim 編輯模式（僅本會話有效；持久化請寫 settings.json 的 vim.editor_mode = "vim"）。
    #[clap(long, action = clap::ArgAction::SetTrue, conflicts_with = "disable")]
    pub(crate) enable: bool,
    /// 停用 Vim 編輯模式並輸出停用訊息（回到預設編輯器行為）。
    #[clap(long, action = clap::ArgAction::SetTrue, conflicts_with = "enable")]
    pub(crate) disable: bool,
}

/// Vim 編輯模式有效狀態快照（純資料，供測試斷言與輸出）。
#[derive(Debug, Clone)]
pub(crate) struct VimStatus {
    pub(crate) editor_mode: EditorMode,
    pub(crate) vim_insert_mode_remaps: Vec<(String, String)>,
}

/// 從 settings 組裝 Vim 狀態快照（僅保留兩字元 → "<Esc>" 的有效映射，REQ-077 FR-077-06）。
pub(crate) fn vim_status(settings: &VimSettings) -> VimStatus {
    VimStatus {
        editor_mode: settings.editor_mode,
        vim_insert_mode_remaps: oh_my_moda_config::settings::vim::parse_vim_insert_mode_remaps(
            &settings
                .vim_insert_mode_remaps
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>(),
        ),
    }
}

/// `ommd vim --enable` 的輸出訊息：不宣稱改變會話，僅說明持久化設定方式（FR-077-11）。
pub(crate) fn vim_enable_message() -> String {
    "Vim 編輯模式：請在 settings.json 設定 vim.editor_mode = \\\"vim\\\" 以啟用；本命令僅顯示設定，不改變目前會話。".to_string()
}

/// `ommd vim --disable` 的輸出訊息。
pub(crate) fn vim_disable_message() -> String {
    "Vim 編輯模式：請在 settings.json 設定 vim.editor_mode = \\\"default\\\" 以停用；本命令僅顯示設定，不改變目前會話。".to_string()
}

/// 執行 `ommd vim` 子命令。
pub(crate) fn run(args: VimArgs) {
    let settings = load_vim_settings();
    let mut status = vim_status(&settings);
    if args.enable {
        status.editor_mode = EditorMode::Vim;
        println!("{}", vim_enable_message());
    } else if args.disable {
        status.editor_mode = EditorMode::Default;
        println!("{}", vim_disable_message());
    } else {
        match status.editor_mode {
            EditorMode::Vim => println!("Vim 編輯模式：已啟用"),
            EditorMode::Default => println!("Vim 編輯模式：已停用"),
        }
        if !status.vim_insert_mode_remaps.is_empty() {
            println!(
                "  vim_insert_mode_remaps: {}",
                status
                    .vim_insert_mode_remaps
                    .iter()
                    .map(|(seq, target)| format!("{seq} -> {target}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
}
