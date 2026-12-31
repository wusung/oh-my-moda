//! managed 設定的啟動閘門（D-414）：檔案損毀時在任何動作前結束；型別錯誤的鍵只警告。

use super::version_gate::can_recover;
use crate::args::Args;
use oh_my_moda_config::managed_path::managed_settings_path;
use oh_my_moda_config::{managed_policy, terminal_output};

/// 損毀時印出原因並以 1 結束；通過時安裝快照。`main` 在讀取其他設定之前呼叫。
pub(crate) fn exit_if_broken(args: &Args) {
    if can_recover(args.command.as_ref()) {
        return;
    }
    match managed_policy::install() {
        Ok(snapshot) => {
            for warning in snapshot.iter().flat_map(|s| &s.warnings) {
                terminal_output::print(|| eprintln!("warning: {warning}"));
            }
        }
        Err(abort) => {
            terminal_output::print(|| eprintln!("{abort}"));
            std::process::exit(1);
        }
    }
}

/// `ommd doctor` 要列出的 managed 問題（只含路徑與鍵名）。
pub(crate) fn doctor_warnings() -> Vec<String> {
    let Some(path) = managed_settings_path() else { return Vec::new() };
    match managed_policy::load(&path) {
        Ok(snapshot) => snapshot.map(|s| s.warnings).unwrap_or_default(),
        Err(abort) => vec![format!("managed 設定 {}：{}（ommd 不會啟動）", abort.path.display(), abort.reason)],
    }
}
