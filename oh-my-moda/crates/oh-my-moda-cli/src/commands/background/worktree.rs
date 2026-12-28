//! `--worktree` 與背景工作階段（D-248，REQ-055、REQ-189 FR-189-17、18）。
//!
//! worktree 只由使用者執行的命令建立一次，並記在工作階段紀錄。`respawn` 啟動的行程與 worker 帶有
//! 相同的 `--worktree` 參數，但改用紀錄中的 worktree；紀錄的識別碼由 [`super::trust`] 傳遞。

use super::store::{BackgroundSessionRecord, BackgroundSessionStore};
use super::trust::{link, recorded_args, LinkKind};
use oh_my_moda_agent::tool::worktree_access::state::{self, WorktreeState};
use std::path::{Path, PathBuf};

/// `main` 處理 `--worktree`：背景工作階段的行程沿用紀錄中的 worktree，其他情況建立新的。
pub(crate) fn enter(requested: Option<String>) -> Result<(), String> {
    // 只有 respawn 子行程（OMMD_BG_RESPAWN 連同 OMMD_BG_STORE 由 respawn 命令設定）才會復用
    // 紀錄中的 worktree。--background 首次啟動時應建立新的 worktree；使用者手動設定
    // OMMD_BG_RESPAWN 不應影響（D-118：l5_background_ignores_a_respawn_variable_set_by_the_user）。
    if link(LinkKind::Respawn).is_some() && super::trust::linked_store().is_some() {
        if let Some(record) = own_record() {
            return state::adopt(recorded(&record)?.clone()).map_err(|reason| unusable(&record, &reason));
        }
    }
    crate::setup::setup_worktree(requested).map(drop)
}

/// 本行程所屬的紀錄。識別碼來自環境變數，使用者也可能自行設定，因此目前目錄須是紀錄的目錄才算。
pub(super) fn own_record() ->Option<BackgroundSessionRecord> {
    let id = link(LinkKind::Worker).or(link(LinkKind::Respawn))?;
    let record = BackgroundSessionStore::with_default_dir().find(id).filter(|record| record.id == id)?;
    let folder = Path::new(record.cwd.as_deref()?).canonicalize().ok()?;
    let here = std::env::current_dir().and_then(|dir| dir.canonicalize()).ok()?;
    (here == folder).then_some(record)
}

/// 本行程屬於以 `--worktree` 啟動的背景工作階段時，使用者當初執行命令的目錄（D-268）。
pub(crate) fn launch_dir() -> Option<PathBuf> {
    recorded_launch_dir(&own_record()?)
}

pub(super) fn recorded_launch_dir(record: &BackgroundSessionRecord) -> Option<PathBuf> {
    record.worktree.as_ref().map(|state| state.original_dir.clone())
}

/// 以 `--worktree` 啟動的工作階段，紀錄中的目錄必須還在。不執行 git，可在判定信任之前呼叫。
pub(super) fn check_folder(record: &BackgroundSessionRecord) -> Result<(), String> {
    if record.worktree.is_none() && !recorded_args(&record.argv).is_some_and(|args| args.worktree.is_some()) {
        return Ok(());
    }
    if !recorded(record)?.worktree.is_dir() {
        return Err(unusable(record, "the directory no longer exists"));
    }
    Ok(())
}

/// 紀錄中的 worktree（如果有）仍登記在原本的庫。
pub(super) fn verify(record: &BackgroundSessionRecord) -> Result<(), String> {
    let verified = record.worktree.as_ref().map_or(Ok(()), state::verify_at);
    verified.map_err(|reason| unusable(record, &reason))
}

fn recorded(record: &BackgroundSessionRecord) -> Result<&WorktreeState, String> {
    record.worktree.as_ref().ok_or_else(|| {
        format!(
            "background session \"{}\" was started with --worktree by an older version of ommd, which did not \
             record its worktree. Start a new background session instead.",
            record.short_id
        )
    })
}

fn unusable(record: &BackgroundSessionRecord, reason: &str) -> String {
    let worktree = record.worktree.as_ref().map(|state| state.worktree.display().to_string()).unwrap_or_default();
    format!("background session \"{}\" can't use its worktree {worktree}: {reason}", record.short_id)
}
