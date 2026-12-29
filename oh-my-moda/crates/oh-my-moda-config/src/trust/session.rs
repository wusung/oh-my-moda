//! 本次執行的信任判定（REQ-293 NFR-293-04）。
//!
//! 啟動時判定一次並存在這裡；hooks、`statusLine`、MCP、git 與 allow 規則都查同一個結果，
//! 執行中不會改變。唯一的例外是使用者在詢問中回答 Yes（[`start`] 會再呼叫一次）。

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// 信任程度；順序由低到高。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrustLevel {
    #[default]
    Untrusted,
    /// 只經由上層資料夾取得信任：專案層的 `allow` 規則不生效。
    Parent,
    /// 確切受信任：清單列出信任單位，或單次信任。
    Exact,
}

struct Session {
    folder: PathBuf,
    level: TrustLevel,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<Session>> {
    SESSION.lock().unwrap_or_else(|e| e.into_inner())
}

fn current_folder() -> PathBuf {
    std::env::current_dir().and_then(|d| d.canonicalize()).unwrap_or_default()
}

/// 設定本次執行對目前工作目錄的判定結果。
pub fn start(level: TrustLevel) {
    *lock() = Some(Session { folder: current_folder(), level });
}

/// `--worktree` 切換目錄後呼叫：同一個 repo 的 worktree 沿用原本的結果。
pub fn rebind() {
    if let Some(session) = lock().as_mut() {
        session.folder = current_folder();
    }
}

/// 本次執行的判定結果。尚未判定時依清單判定目前的工作目錄。
pub fn session_level() -> TrustLevel {
    let known = lock().as_ref().map(|s| s.level);
    known.unwrap_or_else(|| super::evaluate(&current_folder()))
}

/// 專案層的 `allow` 規則是否生效。
pub fn project_allow_applies() -> bool {
    session_level() == TrustLevel::Exact
}

/// `dir` 就是本次執行的資料夾時，回傳判定結果。
pub(super) fn level_for(dir: &Path) -> Option<TrustLevel> {
    let dir = dir.canonicalize().ok()?;
    lock().as_ref().filter(|s| s.folder == dir).map(|s| s.level)
}

/// 本次執行的資料夾與判定結果；尚未判定時為 `None`。
pub(super) fn current() -> Option<(PathBuf, TrustLevel)> {
    lock().as_ref().map(|s| (s.folder.clone(), s.level))
}
