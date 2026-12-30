//! 一個 Bash 命令在沙箱網路上可用的使用者同意（SA-336 批次 2b）。

use crate::network_asks::Ticket;

/// `granted` 是命令啟動時的快照：之後的同意不影響執行中的命令。
#[derive(Debug, Clone, Default)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) struct Consent {
    /// 使用者在本次會話中允許的網域。
    pub granted: Vec<String>,
    /// 可以在回合結束後詢問時才有；沒有時未列入的主機直接拒絕。
    pub ticket: Option<Ticket>,
}
