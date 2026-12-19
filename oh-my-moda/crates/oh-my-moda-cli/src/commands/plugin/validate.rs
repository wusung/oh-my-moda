use crate::*;
use std::path::Path;

mod bin_warning;

pub(crate) fn run(path: String, strict: bool) {
    let p = Path::new(&path);

    // 檔案路徑：驗證單一 manifest（marketplace.json / plugin.json），失敗時回報語法錯誤位置（FR-063-06 / AC-063-03）。
    if p.is_file() {
        let content = match std::fs::read_to_string(p) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error: PLG_VALIDATE_READ 無法讀取 '{}'：{}", path, e);
                std::process::exit(1);
            }
        };
        match serde_json::from_str::<serde_json::Value>(&content) {
            Ok(_) => {
                println!("✓ '{}' is a valid manifest", path);
            }
            Err(e) => {
                eprintln!(
                    "Error: PLG_VALIDATE_JSON '{}' 語法錯誤（line {}, column {}）：{}",
                    path,
                    e.line(),
                    e.column(),
                    e
                );
                std::process::exit(1);
            }
        }
        return;
    }

    // 目錄路徑：驗證外掛目錄內的 skills（既有行為）。
    if p.is_dir() {
        match oh_my_moda_agent::plugin::validate_plugin_dir(&path) {
            Ok(count) => {
                println!("✓ Plugin '{}' is valid", path);
                println!("  Found {} skill(s)", count);
            }
            Err(e) => {
                eprintln!("Error: PLG_VALIDATE {} 驗證失敗：{}", path, e);
                std::process::exit(1);
            }
        }
        // REQ-133：bin/ 內有檔案時發出 warning；--strict 時任何 warning 使退出碼非零。
        let warnings: Vec<String> = bin_warning::check(p).into_iter().collect();
        for w in &warnings {
            eprintln!("{}", w);
        }
        if strict && !warnings.is_empty() {
            eprintln!(
                "Error: PLG_VALIDATE_STRICT {} 有 {} 項 warning（--strict）",
                path,
                warnings.len()
            );
            std::process::exit(1);
        }
        return;
    }

    eprintln!("Error: PLG_VALIDATE_NOT_FOUND 路徑不存在：{}", path);
    std::process::exit(1);
}
