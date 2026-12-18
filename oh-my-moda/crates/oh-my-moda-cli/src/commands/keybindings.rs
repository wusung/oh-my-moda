//! `/keybindings` — 建立或開啟 `~/.claude/keybindings.json` (REQ-078 / FR-078-02).
//!
//! 指令僅處理檔案建立與路徑輸出；關聯的資料模型與解析驗證位於
//! `oh-my-moda-config::settings::keybindings`（library crate），CLI 只做分派與輸出。

use crate::*;
use oh_my_moda_config::settings::keybindings;
use std::fs;
use std::io::Write;

/// 預設寫入的 keybindings 範本（供首次建立時使用）。
const TEMPLATE: &str = r#"{
  "$schema": "https://oh-my-moda.dev/schemas/keybindings.json",
  "$docs": "https://oh-my-moda.dev/docs/keybindings",
  "bindings": [
    { "context": "Global", "bindings": { "ctrl+e": "chat:externalEditor" } }
  ]
}"#;

/// 執行 `ommd keybindings`：若檔案已存在則直接輸出其路徑，否則建立
/// `~/.claude/keybindings.json` 並寫入預設範本。
pub(crate) fn run() {
    let path = match keybindings::default_keybindings_path() {
        Some(p) => p,
        None => {
            eprintln!("Error: cannot determine home directory for keybindings file");
            std::process::exit(1);
        }
    };

    if path.exists() {
        println!("{}", path.display());
        return;
    }

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut file = match fs::File::create(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error: cannot create {}: {e}", path.display());
            std::process::exit(1);
        }
    };
    if let Err(e) = file.write_all(TEMPLATE.as_bytes()) {
        eprintln!("Error: cannot write {}: {e}", path.display());
        std::process::exit(1);
    }
    println!("{}", path.display());
}
