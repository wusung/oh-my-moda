//! D-422：組系統提示用的 git 以非同步方式執行：回合被中斷（future 被丟棄）或逾時時，
//! 停止整個行程群組（含 fsmonitor、外部 diff 等 git 啟動的子行程）。

use super::{capture_environment_no_git, EnvironmentInfo};
use crate::repo_git::{self, Plan};
use crate::tool::bash::proc_group::TreeGuard;
use std::path::Path;
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::process::{Child, Command};
use tokio::time::Instant;

/// 分支與工作區狀態（含前置的設定檢查）合計的等待上限。
const LIMIT: Duration = Duration::from_secs(10);
const UNAVAILABLE: &str = "- git: status unavailable (git did not respond within 10s)\n";

struct TimedOut;

/// 在自己的行程群組啟動；回傳的守衛被丟棄時停止整個群組。
pub(crate) fn spawn(cmd: std::process::Command) -> std::io::Result<(Child, TreeGuard)> {
    let mut cmd = Command::from(cmd);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    let child = cmd.spawn()?;
    let guard = TreeGuard::watch(child.id());
    Ok((child, guard))
}

/// 執行到結束；無法執行時為 `None`。
async fn run(cmd: std::process::Command, deadline: Instant) -> Result<Option<Output>, TimedOut> {
    let Ok((child, guard)) = spawn(cmd) else { return Ok(None) };
    let output = tokio::time::timeout_at(deadline, child.wait_with_output()).await.map_err(|_| TimedOut)?;
    guard.disarm();
    Ok(output.ok())
}

/// `git <args>` 成功時的標準輸出（去頭尾空白）。
async fn git(cwd: &Path, args: &[&str], deadline: Instant) -> Result<Option<String>, TimedOut> {
    let cmd = match repo_git::plan(cwd, args) {
        Err(_) => return Ok(None),
        Ok(Plan::Run(cmd)) => cmd,
        Ok(Plan::Check { query, then }) => {
            if repo_git::names_program(run(query, deadline).await?) {
                return Ok(None);
            }
            then
        }
    };
    let output = run(cmd, deadline).await?.filter(|o| o.status.success());
    Ok(output.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()))
}

async fn fill_git(info: &mut EnvironmentInfo, cwd: &Path) -> Result<(), TimedOut> {
    let deadline = Instant::now() + LIMIT;
    let branch = git(cwd, &["rev-parse", "--abbrev-ref", "HEAD"], deadline).await?;
    info.git_branch = branch.filter(|b| !b.is_empty());
    info.git_dirty = git(cwd, &["status", "--porcelain"], deadline).await?.map(|out| !out.is_empty());
    Ok(())
}

/// [`super::capture_environment`] 加 [`super::render`] 的非同步版本；逾時時寫明 git 狀態無法取得。
pub(crate) async fn environment_block() -> String {
    let mut info = capture_environment_no_git();
    let mut timed_out = false;
    if let Ok(cwd) = crate::exec_cwd::current() {
        timed_out = fill_git(&mut info, &cwd).await.is_err();
    }
    let mut block = super::render(&info);
    if timed_out {
        block.push_str(UNAVAILABLE);
    }
    block
}
