//! 帶進背景工作的執行範圍。
//!
//! `task_local` 不會帶進 `tokio::spawn`。必須在 `spawn` 之前以 [`Captured::now`] 建立執行範圍，
//! 再以 [`Captured::scope`] 在新的工作內還原；新的工作內只會讀到主會話的值，不能直接使用
//! `scope_unit` 等會在第一次執行時讀目前狀態的函式。
//!
//! 沙箱與讀取範圍（`tool/sandbox.rs`、`read_fence.rs`）由每次工具呼叫自行設定，不必帶入。

use std::future::Future;
use std::io;
use std::path::PathBuf;

use crate::exec_cwd;
use crate::retry_event;
use crate::tool::agent::depth;
use crate::tool::output_limit;
use crate::tool::worktree_access::state as worktree_state;
use super::Starter;
use crate::tool::bash::tasks;

/// 啟動當時的執行範圍。必須在 `spawn` 之前建立。
pub(crate) struct Captured {
    /// 啟動者：主對話或子代理。
    pub starter: Starter,
    /// 巢狀深度。
    pub depth: usize,
    /// 工作目錄。
    pub cwd: PathBuf,
    /// 進入的 worktree。
    pub worktree: Option<worktree_state::WorktreeState>,
    /// 工具輸出上下文。
    pub output: Option<output_limit::OutputContext>,
    /// 主對話的 session id。
    pub main_session: Option<String>,
}

impl Captured {
    /// 擷取目前的執行範圍。
    pub(crate) fn now() -> io::Result<Self> {
        Ok(Self {
            starter: tasks::current_starter(),
            depth: depth::current(),
            cwd: exec_cwd::current()?,
            worktree: worktree_state::current(),
            output: output_limit::current(),
            main_session: retry_event::main_session(),
        })
    }

    /// 在捕獲的執行範圍內執行 `work`。啟動者由呼叫端（`jobs::start`）透過 `STARTER.scope` 預先設定，
    /// 此處只還原 depth／cwd／worktree／output／main_session。
    pub(crate) async fn scope<F: Future>(self, work: F) -> F::Output {
        let Captured {
            starter,
            depth,
            cwd,
            worktree,
            output,
            main_session,
        } = self;
        // 還原啟動者，使 scope 內的 current_starter() 回傳捕獲的值（不再誤為 Main）。
        let work = tasks::scope_starter(starter, work);
        depth::scope_depth(depth, async {
            exec_cwd::scope_in(&cwd, async {
                worktree_state::scope_unit_state(worktree, async {
                    let result = match output {
                        Some(ctx) => output_limit::scope(ctx, work).await,
                        None => work.await,
                    };
                    retry_event::main_request(main_session, async { result }).await
                }).await
            }).await
        }).await
    }
}

#[cfg(test)]
mod tests;
