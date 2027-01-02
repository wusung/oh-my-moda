//! 非行程項目的註冊表（MCP 呼叫、子代理）。
//!
//! 與 `tool/bash/tasks.rs` 的行程型背景命令不同，這裡的項目沒有行程群組、
//! pgid、output_file 等；它們以 `tokio::spawn` 執行 future，結果以 `Outcome` 記錄。
//! 同時最多 100 筆執行中；已滿時交還 `work`，由呼叫端繼續在前景等待。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use futures::future::BoxFuture;

pub(crate) use crate::tool::bash::tasks::{self, Starter, StopReason};

/// 背景項目的種類。
#[derive(Debug, Clone)]
pub enum Kind {
    Mcp { server: String, tool: String },
    Agent { agent_type: String, description: String, tool_use_id: Option<String> },
}

/// 背景項目的最終結果。
#[derive(Debug, Clone)]
pub enum Outcome {
    Completed { result: String, usage: Option<Usage> },
    Failed { error: String, partial: Option<String> },
}

/// 資源使用量。
#[derive(Debug, Clone)]
pub struct Usage {
    pub tokens: u64,
    pub tool_uses: u32,
    pub duration: Duration,
}

/// 項目狀態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Running,
    Stopping(StopReason),
    Completed,
    Failed,
    Stopped(StopReason),
}

/// 一筆背景項目。
#[derive(Debug, Clone)]
pub struct Job {
    pub id: String,
    pub kind: Kind,
    pub started_at: SystemTime,
    pub state: State,
    pub outcome: Option<Outcome>,
    pub notified: bool,
    pub starter: Starter,
    /// 已與主對話分離：`take_for_model` 跳過（不送模型），`take_main` 仍顯示結果。
    pub detached: bool,
}

/// 同時執行上限（筆）。
const MAX_JOBS: usize = 100;

static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());
static JOB_HANDLES: OnceLock<Mutex<HashMap<String, tokio::task::AbortHandle>>> = OnceLock::new();

fn job_handles() -> &'static Mutex<HashMap<String, tokio::task::AbortHandle>> {
    JOB_HANDLES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 測試專用鎖：會讀寫 `JOBS` 的測試開頭先取，避免並行測試互相清空全域註冊表。
#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 測試專用：清空全域 JOBS 與 JOB_HANDLES，避免跨測試汙染。
#[cfg(test)]
pub(crate) fn clear_all_for_test() {
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let _ = job_handles().lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// 登記並在背景執行 `work`。同時最多 100 筆執行中；已滿時交還 `work`，由呼叫端繼續在前景等待。
/// `work` panic 時記為 `Failed`，內容固定為 `internal error`，細節寫 debug log。
pub(crate) fn start(
    id: String,
    kind: Kind,
    started_at: SystemTime,
    work: BoxFuture<'static, Outcome>,
) -> Result<(), BoxFuture<'static, Outcome>> {
    let starter = tasks::current_starter();
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    // Stopping 已送訊號但 future 未完成，仍算執行中。
    let running = jobs
        .iter()
        .filter(|j| matches!(j.state, State::Running | State::Stopping(_)))
        .count();
    if running >= MAX_JOBS {
        return Err(work);
    }
    // 總數已達 100 但 running < 100：淘汰最舊的已通知結束項目。未通知的不可淘汰。
    // 若無可淘汰項目，交還 work 由呼叫端在前景等待。
    if jobs.len() >= MAX_JOBS {
        if let Some(pos) = jobs
            .iter()
            .position(|j| !matches!(j.state, State::Running | State::Stopping(_)) && j.notified)
        {
            jobs.remove(pos);
        } else {
            return Err(work);
        }
    }
    let job = Job {
        id: id.clone(),
        kind,
        started_at,
        state: State::Running,
        outcome: None,
        notified: false,
        starter: starter.clone(),
        detached: false,
    };
    jobs.push(job);
    // 在同一臨界區內 spawn 並插入 AbortHandle，避免 stop 在 push 後、insert 前搶先標 Stopping 卻找不到 handle。
    let work = Box::pin(tasks::scope_starter(starter, work));
    let handle = tokio::spawn(work);
    let abort_handle = handle.abort_handle();
    job_handles().lock().unwrap_or_else(|e| e.into_inner()).insert(id.clone(), abort_handle);
    drop(jobs);

    tokio::spawn(async move {
        let result = handle.await;
        // 工作自然結束時移除 job_handles 內的項目。
        let _ = job_handles().lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
        match result {
            Ok(outcome) => {
                let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
                    // 先寫入者有效：只有 Running/Stopping 才覆寫。
                    if matches!(job.state, State::Running | State::Stopping(_)) {
                        job.state = match &outcome {
                            Outcome::Completed { .. } => State::Completed,
                            Outcome::Failed { .. } => State::Failed,
                        };
                        job.outcome = Some(outcome);
                    }
                }
            }
            Err(err) => {
                // 被 abort 取消：future 已 drop，由監看 task 標記 Stopped(reason)。
                if err.is_cancelled() {
                    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
                        if let State::Stopping(stop_reason) = &job.state {
                            job.state = State::Stopped(stop_reason.clone());
                        }
                    }
                    return;
                }
                // 其他錯誤：記為 Failed(internal error)。
                let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
                    if matches!(job.state, State::Running | State::Stopping(_)) {
                        job.state = State::Failed;
                        job.outcome = Some(Outcome::Failed {
                            error: "internal error".to_string(),
                            partial: None,
                        });
                    }
                }
            }
        }
    });

    Ok(())
}

/// 停止指定子代理擁有的所有背景項目（子代理完成／失敗／中斷時呼叫）。
/// 主對話（Starter::Main）的項目不受影響。
pub(crate) async fn stop_owned_by(agent: uuid::Uuid) {
    let target = Starter::Subagent(agent);
    stop_matching(|j| j.starter == target, StopReason::SubagentEnd).await;
}

/// 同步停止指定子代理擁有的所有背景項目（供 Drop guard 用，可能沒有 runtime）。
/// AbortHandle::abort() 是同步的，不需要 runtime。
pub(crate) fn stop_owned_by_sync(agent: uuid::Uuid) {
    let target = Starter::Subagent(agent);
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    let mut ids: Vec<String> = Vec::new();
    for j in jobs.iter_mut() {
        if j.starter == target && matches!(j.state, State::Running | State::Stopping(_)) {
            j.state = State::Stopping(StopReason::SubagentEnd);
            ids.push(j.id.clone());
        }
    }
    drop(jobs);
    if !ids.is_empty() {
        let mut handles_map = job_handles().lock().unwrap_or_else(|e| e.into_inner());
        for id in &ids {
            if let Some(ah) = handles_map.remove(id) {
                ah.abort();
            }
        }
    }
    // sync 版只 abort，不等待 future 釋放；監看 task 會在有 runtime 時標 Stopped。
}

/// 停止所有 Running/Stopping 的背景項目（離開 ommd 等）。
pub(crate) async fn stop_all() {
    stop_matching(|_| true, StopReason::Leave).await;
}

/// 停止指定單一項目（供 `mod.rs::stop` 呼叫）。
pub(crate) async fn stop(id: &str, reason: StopReason) -> Result<(), String> {
    stop_matching(|j| j.id == id, reason).await;
    let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    if jobs.iter().any(|j| j.id == id) {
        Ok(())
    } else {
        Err(format!("找不到背景項目 {id}"))
    }
}

/// 先全部標記 `Stopping`＋原因，然後 abort future、最多等 2 秒釋放，再標記 `Stopped`。
/// 停止與完成並發時先寫入者有效：已完成的保留其結果。
async fn stop_matching<F>(pred: F, reason: StopReason)
where
    F: Fn(&Job) -> bool + Send + Sync,
{
    // 先全部標「停止中＋原因」，收集要 abort 的 job id。
    let ids: Vec<String> = {
        let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
        let mut ids = Vec::new();
        for j in jobs.iter_mut() {
            if pred(j) && matches!(j.state, State::Running | State::Stopping(_)) {
                j.state = State::Stopping(reason.clone());
                ids.push(j.id.clone());
            }
        }
        ids
    };

    if ids.is_empty() {
        return;
    }

    // 取出對應的 AbortHandle 並 abort。
    {
        let mut handles_map = job_handles().lock().unwrap_or_else(|e| e.into_inner());
        for id in &ids {
            if let Some(ah) = handles_map.remove(id) {
                ah.abort();
            }
        }
    }

    // 等到沒有 Stopping（監看 task 會在 is_cancelled() 時標 Stopped(reason)），
    // 最多等 2 秒；超過也返回，監看 task 之後會補標。
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        let still_stopping = {
            let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
            jobs.iter().any(|j| ids.iter().any(|stop_id| j.id == *stop_id) && matches!(j.state, State::Stopping(_)))
        };
        if !still_stopping {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 主對話的一筆已結束背景項目需要喚醒主對話。
pub(crate) fn wakes_main() -> bool {
    let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    jobs.iter().any(|j| {
        j.starter == Starter::Main
            && !j.notified
            && !j.detached
            && matches!(j.state, State::Completed | State::Failed | State::Stopped(_))
    })
}

/// 主對話有背景項目還在執行。
pub(crate) fn running_main() -> bool {
    let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    jobs.iter()
        .any(|j| j.starter == Starter::Main && matches!(j.state, State::Running | State::Stopping(_)))
}

/// 取出主對話所有已結束的項目（含先前對話的）。
pub(crate) fn take_main() -> Vec<Job> {
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    let due: Vec<Job> = jobs
        .iter_mut()
        .filter(|j| {
            j.starter == Starter::Main
                && !j.notified
                && matches!(j.state, State::Completed | State::Failed | State::Stopped(_))
        })
        .map(|j| {
            j.notified = true;
            j.clone()
        })
        .collect();
    due
}

/// 取出要附在 `starter` 下一次請求的通知。先前對話的項目留給 [`take_main`] 顯示。
/// `detached` 的項目不送模型。
pub(crate) fn take_for_model(starter: &Starter) -> Vec<String> {
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    let notices: Vec<String> = jobs
        .iter_mut()
        .filter(|j| {
            j.starter == *starter
                && !j.notified
                && !j.detached
                && matches!(j.state, State::Completed | State::Failed | State::Stopped(_))
        })
        .map(|j| {
            j.notified = true;
            super::notice::text(j)
        })
        .collect();
    notices
}

/// 切換對話：現有的項目之後只顯示結果，不送給模型。
pub(crate) fn detach_main() {
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    jobs.iter_mut()
        .filter(|j| j.starter == Starter::Main)
        .for_each(|j| j.detached = true);
}

/// 列出所有項目（只讀）。
pub(crate) fn list() -> Vec<Job> {
    let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    jobs.clone()
}

/// 依 id 取得一筆。
pub(crate) fn entry(id: &str) -> Option<Job> {
    let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    jobs.iter().find(|j| j.id == id).cloned()
}

/// 從註冊表移除一筆（spawn 失敗時釋放名額）。
pub(crate) fn remove_entry(id: &str) -> bool {
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(pos) = jobs.iter().position(|j| j.id == id) {
        jobs.remove(pos);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests;
