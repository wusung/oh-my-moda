//! SA-377：狀態列 git 欄位的背景查詢與快取（裁決 2、6）。
//!
//! 主執行緒只呼叫 [`GitWatch::submit`]：以快取的欄位立即更新狀態列，並留下一個查詢工作。
//! 背景執行緒一次做一個工作；查到的結果與已送出的不同時，再更新一次狀態列。

use super::git_info::{branch, git_worktree_name, repo_info, GitFields, Target, GIT_TIMEOUT};
use super::payload::set_git;
use super::worker::Msg;
use serde_json::Value;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

/// 查詢函式；單元測試換成假函式。
pub type QueryFn = dyn Fn(&Target) -> GitFields + Send + Sync;

struct Job {
    target: Target,
    payload: Value,
    /// `submit` 時已放進 `payload` 的欄位。
    embedded: GitFields,
}

#[derive(Default)]
struct State {
    /// 等待查詢的工作；新的 `submit` 直接取代舊的。
    job: Option<Job>,
    cache: Option<(Target, GitFields)>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// 背景 git 查詢；整個會話只有一個。
pub struct GitWatch {
    shared: Arc<Shared>,
    tx: Sender<Msg>,
}

impl GitWatch {
    pub fn spawn(tx: Sender<Msg>, query: Arc<QueryFn>) -> Self {
        let shared = Arc::new(Shared::default());
        let (worker_shared, worker_tx) = (shared.clone(), tx.clone());
        std::thread::Builder::new()
            .name("ommd-statusline-git".into())
            .spawn(move || run(&worker_shared, &worker_tx, &*query))
            .expect("spawn statusline git thread");
        Self { shared, tx }
    }

    /// 立即更新狀態列並排入查詢；不等待 git。
    /// 送出與排入在同一次鎖定內完成，查詢結果才不會先於這次更新送出。
    pub fn submit(&self, target: Target, mut payload: Value, immediate: bool) {
        let mut state = self.shared.lock();
        let cached = state.cache.as_ref().filter(|(cached, _)| *cached == target);
        let embedded = cached.map(|(_, fields)| fields.clone()).unwrap_or_default();
        set_git(&mut payload, &target, &embedded);
        let _ = self.tx.send(Msg::Trigger { payload: payload.clone(), immediate });
        state.job = Some(Job { target, payload, embedded });
        self.shared.wake.notify_one();
    }
}

fn run(shared: &Shared, tx: &Sender<Msg>, query: &QueryFn) {
    let mut state = shared.lock();
    loop {
        let Some(mut job) = state.job.take() else {
            state = shared.wake.wait(state).unwrap_or_else(|e| e.into_inner());
            continue;
        };
        drop(state);
        let fields = query(&job.target);
        state = shared.lock();
        // 查詢期間有新工作時不送：內容已過期，新工作會自己更新。
        if state.job.is_none() && fields != job.embedded {
            set_git(&mut job.payload, &job.target, &fields);
            let _ = tx.send(Msg::Trigger { payload: job.payload, immediate: true });
        }
        state.cache = Some((job.target, fields));
    }
}

/// 實際的 git 查詢；所有命令共用一個期限。分支只在會話進入 worktree 時查詢。
pub fn query_git(target: &Target) -> GitFields {
    let deadline = Instant::now() + GIT_TIMEOUT;
    let worktree = target.worktree.as_ref();
    GitFields {
        git_worktree: git_worktree_name(&target.cwd, deadline),
        repo: repo_info(&target.cwd, deadline),
        branch: worktree.and_then(|(path, _)| branch(path, deadline)),
        original_branch: worktree.and_then(|(_, original)| branch(original, deadline)),
    }
}

#[cfg(test)]
mod tests;
