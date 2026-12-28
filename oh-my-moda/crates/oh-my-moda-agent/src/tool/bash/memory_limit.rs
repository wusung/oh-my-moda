//! Bash 命令的記憶體上限（SA-191 第 3 段，REQ-191 FR-191-10、11、NFR-191-05）。
//!
//! - 設定 `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 時才啟用；未設定時 [`launcher`] 等同 `sensitive_command(program)`，不呼叫 systemd。
//! - 會話第一次需要時探測一次（[`linux`]）。任何失敗都停用整個會話、寫一次 debug log，命令照原方式執行。
//! - 解析見 [`parse`]；參數組法與清理在 [`linux`]。
//! - 只有 Linux 有實作；其他平台 [`launcher`] 與 [`end_session`] 不做事。

pub mod parse;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use oh_my_moda_config::env::subprocess::sensitive_command;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

/// 記憶體上限（位元組數或 K／M／G／T 後綴）。
pub const LIMIT_VAR: &str = "CLAUDE_CODE_TOOL_MEMORY_LIMIT";
/// 排除清單（FR-191-11）。
pub const EXCLUDE_VAR: &str = "CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE";

/// 會話是否已結束清理（只做一次）。
static ENDED: AtomicBool = AtomicBool::new(false);

/// 建立執行 `program` 的命令。有上限時以 `systemd-run --user --scope` 包一層，否則與 `sensitive_command(program)` 相同。
/// 呼叫端接著加上參數（沙箱的 `bwrap …`、或 shell 的 `-c 命令`）。
#[cfg(target_os = "linux")]
pub fn launcher(program: &Path) -> Command {
    match linux::session() {
        Some(session) => {
            let mut cmd = sensitive_command(&session.systemd_run);
            cmd.args(linux::scope_args(&session.slice)).arg("--").arg(program);
            cmd
        }
        None => sensitive_command(program),
    }
}

/// 非 Linux 平台沒有實作，等同 `sensitive_command(program)`。
#[cfg(not(target_os = "linux"))]
pub fn launcher(program: &Path) -> Command {
    sensitive_command(program)
}

/// 停用的原因；未啟用或尚未探測時為 `None`。
#[cfg(target_os = "linux")]
pub fn disabled_reason() -> Option<String> {
    linux::disabled_reason()
}

/// 非 Linux 平台沒有實作。
#[cfg(not(target_os = "linux"))]
pub fn disabled_reason() -> Option<String> {
    None
}

/// 會話結束：停止並 revert 本會話的 slice。只做一次；`atexit` 與正常結束路徑都可呼叫。
pub fn end_session() {
    if ENDED.swap(true, Ordering::AcqRel) {
        return;
    }
    end_linux();
}

#[cfg(target_os = "linux")]
fn end_linux() {
    linux::end();
}

#[cfg(not(target_os = "linux"))]
fn end_linux() {}

/// 本會話的 slice 名稱；未啟用時為 `None`。
#[cfg(target_os = "linux")]
pub fn current_slice() -> Option<String> {
    linux::session().map(|session| session.slice.clone())
}
