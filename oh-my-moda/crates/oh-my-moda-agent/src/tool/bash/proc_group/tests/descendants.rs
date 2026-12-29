//! D-317：停止命令時，行程群組外的子孫也要停止；已脫離的行程保留。
//!
//! 每個行程由測試自己產生、把 pid 寫進暫存檔，測試結束（含失敗）時清掉。

use super::*;
use crate::tool::bash::proc_tree::{self, Proc};

/// 命令所產生、要觀察的行程。
struct Target {
    dir: tempfile::TempDir,
    proc: Option<Proc>,
}

impl Target {
    fn new() -> Self {
        Self { dir: tempfile::tempdir().unwrap(), proc: None }
    }

    /// 寫出自己的 pid 後長時間執行的命令；`setup` 先執行。
    fn script(&self, setup: &str) -> String {
        format!("sh -c '{setup} echo $$ > {}; exec sleep 300'", self.dir.path().join("pid").display())
    }

    /// 等行程啟動。
    async fn started(&mut self) {
        for _ in 0..200 {
            let pid = std::fs::read_to_string(self.dir.path().join("pid")).ok().and_then(|text| text.trim().parse::<u32>().ok());
            if let Some(pid) = pid {
                self.proc = proc_tree::snapshot_procs().into_iter().find(|p| p.pid == pid);
                assert!(self.proc.is_some(), "行程 {pid} 啟動後就不在了");
                return;
            }
            tokio::time::sleep(POLL).await;
        }
        panic!("行程沒有啟動");
    }

    fn running(&self) -> bool {
        proc_tree::alive(self.proc.as_ref().expect("先呼叫 started"))
    }

    async fn assert_stops(&self) {
        for _ in 0..100 {
            if !self.running() {
                return;
            }
            tokio::time::sleep(POLL).await;
        }
        panic!("5 秒後仍在執行");
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        if let Some(proc) = self.proc.as_ref().filter(|p| proc_tree::alive(p)) {
            unsafe { libc::kill(proc.pid as libc::pid_t, libc::SIGKILL) };
        }
    }
}

fn sh(script: &str) -> Command {
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(script);
    cmd
}

/// 執行到逾時；行程須在逾時前啟動。
async fn time_out(script: &str, target: &mut Target) {
    let (result, ()) = tokio::join!(output_with_timeout(sh(script), Duration::from_secs(3)), target.started());
    assert!(result.unwrap_err().to_string().contains("timed out"));
}

/// 後面接 `true`，shell 才不會直接換成該命令（那樣它就在原本的群組內）。
#[tokio::test]
async fn timeout_stops_descendants_in_other_groups() {
    for (prefix, setup, suffix) in [
        ("timeout 300 ", "", "; true"),
        ("setsid ", "", " & wait"),
        // 不理會 SIGTERM：shell 已結束後，仍要找得到並強制停止。
        ("setsid ", "trap \"\" TERM;", " & wait"),
    ] {
        let mut target = Target::new();
        let script = format!("{prefix}{}{suffix}", target.script(setup));
        time_out(&script, &mut target).await;
        target.assert_stops().await;
    }
}

#[tokio::test]
async fn timeout_keeps_a_process_that_already_detached() {
    let mut target = Target::new();
    let script = format!("(setsid {} >/dev/null 2>&1 &); sleep 300", target.script(""));
    time_out(&script, &mut target).await;
    assert!(target.running());
}

#[tokio::test]
async fn normal_exit_keeps_background_processes() {
    let mut target = Target::new();
    let script = format!("setsid {} >/dev/null 2>&1 &", target.script(""));
    output_with_timeout(sh(&script), Duration::from_secs(10)).await.unwrap();
    target.started().await;
    assert!(target.running());
}

/// 中斷回合時，執行命令的 future 直接被丟棄。
#[tokio::test]
async fn dropping_the_command_stops_descendants() {
    let mut target = Target::new();
    let script = format!("timeout 300 {}; true", target.script(""));
    let task = tokio::spawn(async move { output_with_timeout(sh(&script), Duration::from_secs(300)).await.map(|_| ()) });
    target.started().await;
    assert!(target.running());
    task.abort();
    let _ = task.await;
    target.assert_stops().await;
}

/// 停止到一半被取消：shell 已經結束，仍要停止不理會 SIGTERM 的子孫。
#[tokio::test]
async fn cancelling_a_stop_leaves_no_descendants() {
    let mut target = Target::new();
    let script = format!("setsid {} & wait", target.script("trap \"\" TERM;"));
    let mut child = sh(&script).process_group(0).kill_on_drop(true).spawn().unwrap();
    target.started().await;
    let stop = terminate_tree(child.id().unwrap(), &mut child);
    assert!(tokio::time::timeout(Duration::from_millis(500), stop).await.is_err(), "應該還在寬限時間內");
    target.assert_stops().await;
}

/// 命令馬上結束時不必等滿寬限（shell 有被回收）。
#[tokio::test]
async fn stopping_returns_as_soon_as_everything_ended() {
    let mut child = sh("sleep 300; true").process_group(0).kill_on_drop(true).spawn().unwrap();
    let start = Instant::now();
    terminate_tree(child.id().unwrap(), &mut child).await;
    assert!(start.elapsed() < GRACE, "{:?}", start.elapsed());
}
