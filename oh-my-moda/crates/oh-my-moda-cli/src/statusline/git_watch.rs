//! SA-377 第 2 批：背景 git 欄位查詢與快取（裁決 2、6）。
//!
//! `GitWatch` 管理一個背景執行緒，整個會話只啟動一次。`submit` 在一次鎖定內
//! 完成：取快取/預設、寫入 `payload`、送出 `Trigger`、替換工作；背景執行緒
//! 執行查詢、更新快取、必要時再送 `Trigger`。

use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use serde_json::Value;

use super::git_info::{branch, git_worktree_name, repo_info, GIT_TIMEOUT, GitFields, Target};
use super::payload::set_git;
use super::worker::{self, Msg};

/// 執行查詢的函式：傳入 target，回傳欄位；單元測試可換成假函式。
pub type QueryFn = dyn Fn(&Target) -> GitFields + Send + Sync;

/// 執行中的一次查詢工作。
struct Job {
    target: Target,
    payload: Value,
    embedded: GitFields,
}

/// 共用狀態：目前的工作與快取。
struct Shared {
    job: Option<Job>,
    cache: Option<(Target, GitFields)>,
}

/// 背景 git 欄位查詢：整個會話只啟動一個 `GitWatch`。
pub struct GitWatch {
    shared: Arc<(Mutex<Shared>, Condvar)>,
    tx: mpsc::Sender<worker::Msg>,
}

impl GitWatch {
    /// 啟動背景執行緒，整個會話只有一個。正式使用時 `query` 傳 `query_git`。
    pub fn spawn(tx: mpsc::Sender<worker::Msg>, query: Arc<QueryFn>) -> GitWatch {
        let shared = Arc::new((
            Mutex::new(Shared { job: None, cache: None }),
            Condvar::new(),
        ));
        let worker_shared = shared.clone();
        let worker_tx = tx.clone();
        let worker_query = query;
        std::thread::Builder::new()
            .name("ommd-statusline-git".into())
            .spawn(move || worker_loop(worker_shared, worker_tx, worker_query))
            .expect("spawn statusline git watch");
        GitWatch { shared, tx }
    }

    /// 提交一次查詢：在一次鎖定內取快取、寫入 payload、送出 Trigger、替換工作。
    pub fn submit(&self, target: Target, payload: Value, immediate: bool) {
        let (lock, cvar) = &*self.shared;
        let mut shared = lock.lock().unwrap_or_else(|e| e.into_inner());
        let embedded = if shared
            .cache
            .as_ref()
            .is_some_and(|(t, _)| t == &target)
        {
            shared.cache.as_ref().unwrap().1.clone()
        } else {
            GitFields::default()
        };
        let mut payload = payload;
        set_git(&mut payload, &target, &embedded);
        let _ = self.tx.send(Msg::Trigger { payload: payload.clone(), immediate });
        shared.job = Some(Job { target, payload, embedded });
        cvar.notify_one();
    }
}

fn worker_loop(
    shared: Arc<(Mutex<Shared>, Condvar)>,
    tx: mpsc::Sender<worker::Msg>,
    query: Arc<QueryFn>,
) {
    loop {
        let job = {
            let lock = &shared.0;
            let mut s = lock.lock().unwrap_or_else(|e| e.into_inner());
            while s.job.is_none() {
                s = shared.1.wait(s).unwrap_or_else(|e| e.into_inner());
            }
            s.job.take().unwrap()
        }; // 放開鎖
        let fields = query(&job.target);
        let lock = &shared.0;
        let mut s = lock.lock().unwrap_or_else(|e| e.into_inner());
        s.cache = Some((job.target.clone(), fields.clone()));
        // 沒有新工作，且結果與 embedded 不同才送；否則直接處理新的工作。
        if s.job.is_none() && fields != job.embedded {
            let mut payload = job.payload.clone();
            set_git(&mut payload, &job.target, &fields);
            let _ = tx.send(Msg::Trigger { payload, immediate: true });
        }
    }
}

/// 執行 git 查詢，回傳 `GitFields`；四個查詢共用一次 deadline。
/// `branch`、`original_branch` 只在 `target.worktree` 有值時查詢。
pub fn query_git(target: &Target) -> GitFields {
    let deadline = Instant::now() + GIT_TIMEOUT;
    let cwd = &target.cwd;
    GitFields {
        git_worktree: git_worktree_name(cwd, deadline),
        repo: repo_info(cwd, deadline),
        branch: target
            .worktree
            .as_ref()
            .and_then(|(wt, _)| branch(wt, deadline))
            .or_else(|| branch(cwd, deadline)),
        original_branch: target
            .worktree
            .as_ref()
            .and_then(|(_, od)| branch(od, deadline)),
    }
}
