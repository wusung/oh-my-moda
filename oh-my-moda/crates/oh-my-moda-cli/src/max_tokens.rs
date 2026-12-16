/// REQ-015：`--max-tokens` 驗證與環境變數注入。
/// 值小於 1 或非整數時印出 `Error: invalid max-tokens value` 並結束（非零碼）。
/// 有效時寫入 `OMMD_MAX_TOKENS` 供模型層讀取；呼叫必在 tokio runtime 啟動前完成。
pub(crate) fn apply_max_tokens(_print: bool, max_tokens: &Option<String>) {
    if let Some(value) = max_tokens {
        match value.parse::<u32>() {
            Ok(n) if n >= 1 => {
                // SAFETY: 呼叫於 tokio 執行緒啟動前，環境變數不會被並行存取。
                unsafe {
                    std::env::set_var("OMMD_MAX_TOKENS", n.to_string());
                }
            }
            _ => {
                eprintln!("Error: invalid max-tokens value");
                std::process::exit(1);
            }
        }
    }
}
