//! `--continue` 挑選會話（FR-010-10、FR-189-30）。

use oh_my_moda_agent::cli_session_store::{SessionRecord, SessionStore};
use oh_my_moda_agent::session_task::{task_compatible, task_from_cwd};
use oh_my_moda_agent::tool::worktree_access::state;
use std::path::Path;
use uuid::Uuid;

/// `cwd` 中最近使用的會話。會話歸屬於它結束時所在的目錄：停在 worktree 內且狀態驗證通過的
/// 屬於該 worktree，其他屬於紀錄的目錄。
pub fn most_recent(store: &SessionStore, cwd: &str) -> Option<SessionRecord> {
    let cwd_task = task_from_cwd(Path::new(cwd));
    store.list_sessions().into_iter().find(|session| {
        session.id != SessionStore::PLACEHOLDER_ID && task_compatible(&session.task, &cwd_task) && belongs_to(session, cwd)
    })
}

fn belongs_to(session: &SessionRecord, cwd: &str) -> bool {
    let recorded = session.cwd.as_deref() == Some(cwd);
    let Some(state) = Uuid::parse_str(&session.id).ok().and_then(state::peek) else {
        return recorded;
    };
    let in_worktree = state.worktree == Path::new(cwd);
    // 兩個目錄都不是 `cwd` 時結果必為否，不必啟動 git 驗證。
    if !recorded && !in_worktree {
        return false;
    }
    if state::verify_at(&state).is_ok() { in_worktree } else { recorded }
}
