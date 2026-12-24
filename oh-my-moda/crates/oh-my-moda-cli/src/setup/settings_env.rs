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
}
