//! 在送出任何請求、寫出任何 stdout 之前，拒絕未信任專案指定的 endpoint（D-113／REQ-292 FR-292-04），
//! 以及把 moda 專用金鑰送往 `ANTHROPIC_BASE_URL`（D-242／REQ-184 FR-184-09）。
//!
//! 這裡只負責及早報錯；真正的把關在 `Settings::model_access`，漏掉的入口在請求時仍會被拒絕。

use crate::args::Args;
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use oh_my_moda_config::settings::Settings;

/// 會被拒絕時印出原因並以結束碼 1 結束。
pub(crate) fn exit_if_blocked(settings: &Settings) {
    if let Err(blocked) = settings.model_access_or_setup_token() {
        eprintln!("{blocked}");
        std::process::exit(1);
    }
}

/// `-p` 的用量指令（`/usage`、`/cost`、`/stats` 與其期間參數）：在本機處理，不送模型請求。
/// `/usage-credits` 已改為 `Unavailable`（REQ-296 第 2 批），由 `print_unavailable` 處理，不在此。
pub(crate) fn is_local_print(input: &str, output_format: &str) -> bool {
    output_format == "text" && crate::commands::usage::parse_slash(input).is_some()
}

/// 互動模式與 `-p` 啟動時的檢查；不使用模型的模式略過。
pub(crate) fn check_session_start(args: &Args) {
    let prompt = args.prompt.join(" ");
    let commands = args.print && !args.disable_slash_commands;
    let local_command = commands && is_local_print(prompt.trim(), &args.output_format);
    // 一定不會送給模型的指令。不去掉前面的空白：`"  /help"` 是一般訊息，會送給模型。
    // 「尚未支援的名稱」可能被使用者同名的技能蓋過而送出，不在此放行。
    let unavailable = commands
        && !args.run
        && args.output_format != "stream-json"
        && registry::from_prompt(&prompt).is_some_and(|c| c.print == PrintKind::Unavailable);
    let no_model = args.startup_download || args.ide || args.vscode_insiders;
    if no_model || local_command || unavailable {
        return;
    }
    // 警告由之後的正式載入印出，這裡不重複。
    if let Ok(settings) = Settings::load_with_safe_mode(args.safe_mode) {
        exit_if_blocked(&settings);
    }
}

/// `--remote-control` 伺服器啟動時的檢查；各連線與 `load_with_report(false)` 使用同一份設定。
pub(crate) fn check_remote_control() {
    let settings = Settings::load_with_report(false).settings;
    exit_if_hook_policy_invalid(&settings);
    exit_if_blocked(&settings);
}

/// managed 的 hook 政策鍵不合法時印出原因並以結束碼 1 結束（REQ-167 AC-167-07）。
pub(crate) fn exit_if_hook_policy_invalid(settings: &Settings) {
    if let Some(error) = settings.hook_policy.startup_error() {
        eprintln!("ommd: {error}");
        std::process::exit(1);
    }
}
