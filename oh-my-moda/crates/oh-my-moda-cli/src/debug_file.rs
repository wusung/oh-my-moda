//! `--debug-file` 設定（REQ-180 / FR-180-07）：將分類器稽核 log 導向指定檔案。

use oh_my_moda_agent::classifier::{set_debug_sink, DebugSink};
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

/// 建立 `--debug-file` 指定的除錯輸出檔案，並註冊為分類器的全域 debug sink。
/// 建立失敗時印錯誤並 `exit 1`（與 main.rs 原本行為一致）。
pub(crate) fn setup_debug_file(path: &Path) {
    match File::create(path) {
        Ok(f) => set_debug_sink(Some(Arc::new(DebugSink::File(Arc::new(
            std::sync::Mutex::new(f),
        ))))),
        Err(e) => {
            eprintln!("ommd: --debug-file: cannot create '{}': {}", path.display(), e);
            std::process::exit(1);
        }
    }
}
