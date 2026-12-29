//! 沙箱不可用或不完整的啟動警告（REQ-073 FR-073-08、FR-073-11）。

use oh_my_moda_agent::tool::sandbox::{self, availability};
use oh_my_moda_config::settings::Settings;
use std::sync::atomic::{AtomicBool, Ordering};

/// 本行程尚未印過的警告；設定會載入多次，只回傳一次。
pub(crate) fn once(enabled: bool) -> Option<String> {
    static SHOWN: AtomicBool = AtomicBool::new(false);
    // 未啟用時只看程式是否存在，不為此每次啟動都建立一次沙箱。
    let warning = if enabled { availability::get().warning() } else { availability::missing_program()?.warning() }?;
    (!SHOWN.swap(true, Ordering::SeqCst)).then_some(warning)
}

/// `--background`：工作行程的警告只寫進工作階段紀錄，所以啟動它的行程也要印在終端機。
pub(crate) fn print_before_background() {
    if Settings::load_with_report(false).settings.sandbox.enabled {
        if let Some(warning) = once(true) {
            eprintln!("{warning}");
        }
    }
}

/// `--remote-control` 伺服器開始監聽之前：必要時拒絕啟動，否則印出警告並固定沙箱路徑（D-229）。
pub(crate) fn start_remote_control() {
    let settings = Settings::load_with_report(false).settings.sandbox;
    if let Some(reason) = sandbox::startup_refusal(&settings) {
        eprintln!("ommd: {reason}");
        std::process::exit(1);
    }
    if let Some(warning) = once(settings.enabled) {
        eprintln!("{warning}");
    }
    sandbox::fix_paths(&settings);
}
