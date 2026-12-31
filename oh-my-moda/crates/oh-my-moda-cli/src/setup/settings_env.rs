//! D-145（REQ-297 階段 A）：啟動時套用設定檔的 `env`。

use crate::args::Args;
use crate::commands::doctor::truthy;
use oh_my_moda_config::settings_env;

const SAFE_MODE: &str = "CLAUDE_CODE_SAFE_MODE";

/// 在 `launch_paths::apply` 決定 `--settings` 的檔案之後、讀取其他設定與環境變數之前呼叫。
/// 之後由旗標寫入環境的值不會被蓋掉。
pub(crate) fn apply(args: &mut Args) {
    // SAFETY: `main` 在建立其他執行緒之前呼叫。
    let warnings = unsafe {
        if let Some(sources) = &args.setting_sources {
            std::env::set_var("OMMD_SETTING_SOURCES", sources);
        }
        settings_env::apply()
    };
    for warning in warnings {
        eprintln!("{warning}");
    }
    // 只能啟用；旗標已啟用時，設定檔不能關閉。
    if settings_env::source(SAFE_MODE).is_some() && std::env::var(SAFE_MODE).is_ok_and(|v| truthy(&v)) {
        args.safe_mode = true;
    }
    // REQ-051 FR-051-01：行程環境變數 CLAUDE_CODE_SAFE_MODE 亦啟用 safe mode，並寫入子程序繼承。
    apply_safe_mode_env(args);
    apply_bare_env(args);
}

/// D-358（FR-021-01）：裸模式在啟動時判定一次寫回 `args.bare`，之後只看它。
/// 兩個變數都寫成 `1`，讓子程序與 hook 看到相同的值。只能啟用，不可關閉旗標。
fn apply_bare_env(args: &mut Args) {
    if args.bare || settings_env::bare_requested() {
        args.bare = true;
        for name in ["OMMD_SIMPLE", "CLAUDE_CODE_SIMPLE"] {
            // SAFETY：main 在建立其他執行緒之前呼叫。
            unsafe { std::env::set_var(name, "1") };
        }
    }
}

/// REQ-051 FR-051-01：行程環境變數 `CLAUDE_CODE_SAFE_MODE`（`1`/`true`/`yes`/`on`，
/// 不分大小寫；`on` 為 ommd 自訂）亦啟用 safe mode。只能啟用，不可關閉旗標。
/// 安全模式啟用後，將 `CLAUDE_CODE_SAFE_MODE=1` 寫入行程環境，讓子程序繼承。
/// 於 `apply`（設定檔 env 已寫入行程環境）之後呼叫。
pub(crate) fn apply_safe_mode_env(args: &mut Args) {
    let env_on = std::env::var(SAFE_MODE).is_ok_and(|v| truthy(&v));
    if args.safe_mode || env_on {
        args.safe_mode = true;
        // SAFETY：main 在建立其他執行緒之前呼叫。
        let _ = unsafe { std::env::set_var(SAFE_MODE, "1") };
    }
}
