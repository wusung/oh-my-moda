//! SA-191 第 2 段：接手執行中的命令（背景啟動與前景逾時移入共用）。
//!
//! 接手時交接同一個 `Child`、行程群組與 `SandboxRun`，不重新啟動命令。
//! 監控 task 活到命令結束（或到期）後才釋放沙箱（lead 督導 6）。

use crate::tool::bash::proc_group;
use crate::tool::bash::tasks;
use crate::tool::output_limit::cleanup;
use crate::tool::sandbox::SandboxRun;
use std::time::Duration;
use tokio::process::Child;

/// 接手 `child`：記錄行程群組、登記清理，並啟動監控 task（lead 督導 1）。
/// 監控 task 先看到命令結束或到期者決定結果；結束後看到群組清空或到期為止。
pub(crate) fn adopt(child: Child, sandbox: Option<SandboxRun>, pgid: u32, limit_ms: Option<u64>, task_id: &str) {
    tasks::set_pgid(task_id, pgid);
    cleanup::register_pgid(pgid);
    monitor_child(child, sandbox, pgid, limit_ms, task_id);
}

fn monitor_child(
    mut child: Child,
    sandbox: Option<SandboxRun>,
    pgid: u32,
    limit_ms: Option<u64>,
    task_id: &str,
) {
    let task_id_w = task_id.to_string();
    let pgid_w = pgid;
    let sandbox_w = sandbox;
    tokio::task::spawn(async move {
        let deadline = limit_ms.map(|ms| tokio::time::Instant::now() + Duration::from_millis(ms));
        let expired = async {
            match deadline {
                Some(at) => tokio::time::sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            status = child.wait() => tasks::mark_exited(&task_id_w, status.ok().and_then(|s| s.code())),
            _ = expired => {
                tasks::mark_stopping(&task_id_w, tasks::StopReason::Timeout);
                proc_group::terminate_tree(pgid_w, &mut child).await;
                tasks::mark_stopped(&task_id_w, tasks::StopReason::Timeout);
            }
        }
        // shell 已結束，孫行程可能還在同一群組：看到清空或到期為止（T5）。
        while proc_group::is_running(pgid_w) {
            if deadline.is_some_and(|at| tokio::time::Instant::now() >= at) {
                proc_group::stop_group(pgid_w).await;
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        tasks::set_group_alive(&task_id_w, false);
        cleanup::unregister_pgid(pgid_w);
        drop(sandbox_w); // 沙箱活到命令結束再釋放
        // lead 督導 A-6：暫存輸出檔不在命令結束時刪除，改在會話結束時清理。
    });
}
