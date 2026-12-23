//! D-179（REQ-115 FR-115-13）：設定檔損毀時，禁止規則可能遺失，因此不啟動也不連線任何 MCP 伺服器。
//! 是否損毀由 `oh_my_moda_config` 判定；本檔只決定會話與子命令怎麼反應。

use crate::{Args, Commands};
use anyhow::{bail, Result};
use oh_my_moda_config::denied_mcp::DeniedMcpServers;
use std::path::PathBuf;

/// `list`、`get` 的健康檢查狀態。
pub(super) const NOT_CHECKED: &str = "未檢查（設定檔損毀，未啟動也未連線）";

fn join(files: &[PathBuf]) -> String {
    files.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("、")
}

/// 會話是否不得啟動 MCP 伺服器；是則在 stderr 印一行警告（每次執行只由 `resolve_mcp_config` 呼叫一次）。
/// 不會啟動伺服器的子命令不印。
pub(crate) fn blocks_session(args: &Args, denied: &DeniedMcpServers) -> bool {
    let files = denied.broken_files();
    if files.is_empty() {
        return false;
    }
    if matches!(args.command, None | Some(Commands::Plugin(_))) {
        eprintln!("warning: MCP 伺服器未啟動：設定檔無法讀取或解析：{}；請修正後重新啟動 ommd", join(files));
    }
    true
}

/// `list`、`get`：說明為什麼沒有檢查。
pub(super) fn print_not_checked(files: &[PathBuf]) {
    if !files.is_empty() {
        println!("注意：設定檔無法讀取或解析：{}；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。", join(files));
    }
}

/// 會連線的子命令（`login`）：損毀時報錯。
pub(super) fn ensure_can_connect(files: &[PathBuf]) -> Result<()> {
    if !files.is_empty() {
        bail!("設定檔無法讀取或解析：{}；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試", join(files));
    }
    Ok(())
}
