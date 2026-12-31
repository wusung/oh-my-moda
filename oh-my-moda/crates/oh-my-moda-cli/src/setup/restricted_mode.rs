//! REQ-050（SA-050）：`--restricted` 下直接結束的情況。受限狀態本身見 `oh_my_moda_config::restricted`。

use crate::args::Args;
use oh_my_moda_config::permission_mode::PermissionMode;
use oh_my_moda_config::restricted;

const BYPASS_REFUSED: &str = "Error: bypassPermissions not supported in restricted mode";

/// FR-050-08：旗標指定 bypassPermissions。在任何請求、背景化之前呼叫。
pub(crate) fn exit_if_bypass_flags(args: &Args) {
    if args.dangerously_skip_permissions {
        exit_if_bypass(PermissionMode::BypassPermissions);
    }
    if let Some(mode) = args.permission_mode {
        exit_if_bypass(mode);
    }
}

pub(crate) fn exit_if_bypass(mode: PermissionMode) {
    if restricted::active() && mode == PermissionMode::BypassPermissions {
        eprintln!("{BYPASS_REFUSED}");
        std::process::exit(1);
    }
}

/// 會改寫設定或外掛登錄的一次性子命令：結束碼 1、檔案不變。
pub(crate) fn exit_if_write_refused(command: &str) {
    if let Err(reason) = restricted::check_write() {
        eprintln!("Error: ommd {command}: {reason}");
        std::process::exit(1);
    }
}
