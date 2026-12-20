use std::path::{Path, PathBuf};

/// REQ-196：`--max-turns` 僅 `--print` 模式可用；`print` 為 true 時設定 `-p` 上限（旗標 > `OMMD_MAX_ITERATIONS` > `-p` 預設無上限）；純互動模式下印出錯誤並 `exit 2`，指引使用者改用 `-p` 或 `OMMD_MAX_ITERATIONS`。
pub(crate) fn apply_max_turns(print: bool, max_turns: Option<u32>) {
    if print {
        oh_my_moda_agent::loop_::configure_print_mode(max_turns);
    } else if max_turns.is_some() {
        eprintln!("Error: --max-turns is only supported with --print (-p). Use 'ommd -p \"<prompt>\" --max-turns N' or set OMMD_MAX_ITERATIONS to override the iteration limit in interactive mode.");
        std::process::exit(2);
    }
}

/// `--settings` 的 file-or-json 解析（Claude Code parity：main.rs 僅保留分派）。
/// JSON 物件字串寫入臨時檔案，作為 custom（最高優先級）settings source 載入；
/// 否則原樣回傳為檔案路徑。在 tokio 執行緒啟動前由 main.rs 呼叫。
pub(crate) fn apply_settings_arg(settings: &Option<PathBuf>) {
    if let Some(value) = settings {
        let resolved = resolve_settings_file(value);
        // SAFETY: tokio runtime 與任何子執行緒啟動前呼叫，
        // 環境變數不會被並行存取。
        unsafe {
            std::env::set_var("OMMD_SETTINGS_FILE", resolved.as_os_str());
        }
    }
}

/// 解析 `--settings` 值（Claude Code parity：file-or-json）。
/// 若值為 JSON 物件字串（以 `{` 開頭且可解析），寫入臨時檔案並回傳該路徑，
/// 使其作為 custom（最高優先級）settings source 載入；否則原樣回傳為檔案路徑。
fn resolve_settings_file(value: &Path) -> PathBuf {
    let trimmed = value.to_str().unwrap_or("").trim();
    if trimmed.starts_with('{') && serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
        let tmp_path = std::env::temp_dir().join("ommd-settings-override.json");
        if std::fs::write(&tmp_path, trimmed).is_ok() {
            return tmp_path;
        }
    }
    value.to_path_buf()
}
