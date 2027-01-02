//! 目前會話進入的 worktree（REQ-189 FR-189-17、18，D-235）。
//!
//! 主 session 的狀態放在行程內（[`SESSION`]），只在主 session 存檔。子代理在 [`scope_unit`] 內執行，
//! 進入或離開 worktree 只改寫自己的狀態（[`UNIT_STATE`]，D-284），主 session 的狀態不受影響。
//! `$HOME/.local/state/ommd/worktrees/<會話 id>.json` 只在綁定會話時讀一次，供 resume 使用。
//! repo 內的任何檔案都不採信。

use super::location::quoted;
use super::repo::{head_branch, head_commit, Repo, Worktrees};
use crate::cli_session_store::SessionStore;
use crate::exec_cwd;
use oh_my_moda_config::env::ensure_dir_700;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::future::Future;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use uuid::Uuid;

/// v0.10.0 以前的狀態檔，相對於庫的根目錄。repo 可以自帶，因此不讀也不改。
const OLD_FILE: &str = ".claude/worktrees/.enter_worktree_state.json";

/// 狀態檔的長度上限；三個路徑遠小於此。
const MAX_LEN: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Entry {
    /// ommd 為這個會話建立（`name`、`--worktree`）；離開時移除。
    Created,
    /// 以 `path` 切換到既有的 worktree；離開時保留。
    Existing,
}

/// 路徑都是解析過的絕對路徑。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeState {
    pub common_dir: PathBuf,
    pub worktree: PathBuf,
    pub original_dir: PathBuf,
    pub entry: Entry,
    /// ommd 為這個 worktree 建立的分支。D-249 之前的狀態檔沒有這兩個欄位。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// 建立時的 commit。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
}

struct Session {
    /// 已經綁定過會話；`--worktree` 在此之前就進入 worktree。
    bound: bool,
    /// `None` 表示不保存會話。
    id: Option<Uuid>,
    state: Option<WorktreeState>,
}

static SESSION: Mutex<Session> = Mutex::new(Session::new());

tokio::task_local! {
    /// 子代理執行單元進入的 worktree；只有在 [`scope_unit`] 之內才有值。
    static UNIT_STATE: Mutex<Option<WorktreeState>>;
}

fn session() -> MutexGuard<'static, Session> {
    SESSION.lock().unwrap_or_else(|e| e.into_inner())
}

fn unit_lock(state: &Mutex<Option<WorktreeState>>) -> MutexGuard<'_, Option<WorktreeState>> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

/// 在子代理的執行單元內執行 `fut`。工作目錄與進入的 worktree 都由這個單元持有，初始值沿用呼叫當時的狀態；
/// 單元內的 `EnterWorktree`、`ExitWorktree` 不影響主 session（D-284）。
/// 沿用的狀態一律降為 `Existing`：主 session 建立的 worktree 仍由主 session 使用，子代理只能 `keep` 離開，不能移除。
pub async fn scope_unit<F: Future>(fut: F) -> F::Output {
    let state = current().map(|state| WorktreeState { entry: Entry::Existing, ..state });
    exec_cwd::scope(UNIT_STATE.scope(Mutex::new(state), fut)).await
}

/// 以指定 worktree 狀態進入執行單元執行 `fut`（供背景工作在 spawn 前擷取並還原執行範圍）。
/// 不會讀取目前狀態，直接使用傳入的 `state`。
pub async fn scope_unit_state<F: Future>(state: Option<WorktreeState>, fut: F) -> F::Output {
    UNIT_STATE.scope(Mutex::new(state), fut).await
}

/// 換到會話 `id`，改用它自己的狀態。只在啟動與切換會話時呼叫；子代理沿用主會話，不呼叫。
/// 回傳要顯示給使用者的警告。
pub fn bind(id: Option<Uuid>) -> Option<String> {
    session().bind(id, dir().as_deref())
}

/// `/clear` 開始新會話 `id`：沿用行程內目前的狀態，並以新 id 另寫一份；原會話的檔案不變（FR-189-21）。
/// 回傳要顯示給使用者的警告。
pub fn carry(id: Option<Uuid>) -> Option<String> {
    session().carry(id, dir().as_deref())
}

/// 目前執行單元進入的 worktree（子代理為單元自己的狀態，主 session 為會話狀態）。使用前必須通過 [`verify`]。
pub fn current() -> Option<WorktreeState> {
    match UNIT_STATE.try_with(|state| unit_lock(state).clone()) {
        Ok(state) => state,
        Err(_) => session().state.clone(),
    }
}

/// 記錄目前執行單元已進入 `worktree`。主 session 會存檔；子代理只寫自己的單元。回傳要顯示給使用者的警告。
pub fn enter(worktree: &Path, original_dir: &Path, entry: Entry) -> Option<String> {
    let repo = Repo::at(worktree);
    if let Some(repo) = &repo {
        log_old_file(repo);
    }
    let resolved = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let created = entry == Entry::Created;
    let state = repo.map(|repo| WorktreeState {
        common_dir: repo.common_dir,
        worktree: resolved(worktree),
        original_dir: resolved(original_dir),
        entry,
        branch: created.then(|| head_branch(worktree)).flatten(),
        base: created.then(|| head_commit(worktree)).flatten(),
    });
    let missing = state.is_none().then(|| format!("ExitWorktree can't leave {}: its git repository could not be found", quoted(worktree)));
    if UNIT_STATE.try_with(|unit| *unit_lock(unit) = state.clone()).is_ok() {
        return missing;
    }
    let mut session = session();
    session.state = state;
    if session.state.is_none() {
        return missing;
    }
    session.save(dir().as_deref())
}

/// 沿用同一個工作階段的行程已經進入的 worktree（`--background`、`respawn`，D-248）。
/// 目前目錄必須就是它，並通過 [`verify`]；綁定會話時才寫入狀態檔。
pub fn adopt(state: WorktreeState) -> Result<(), String> {
    if !exec_cwd::current().and_then(fs::canonicalize).is_ok_and(|dir| dir == state.worktree) {
        return Err("it is not the current directory".into());
    }
    verify_at(&state)?;
    session().state = Some(state);
    Ok(())
}

/// 從 worktree 本身的目錄執行 [`verify`]，不看目前目錄。
pub fn verify_at(state: &WorktreeState) -> Result<(), String> {
    let repo = Repo::at(&state.worktree).ok_or("it is not in a git repository")?;
    verify(state, &repo).map(drop)
}

/// 已離開 worktree。主 session 的紀錄若建在這個 worktree（`--worktree` 啟動），改記原目錄，
/// `--continue` 才找得到（FR-189-30）。回傳要顯示給使用者的警告。
pub fn clear() -> Option<String> {
    if UNIT_STATE.try_with(|unit| *unit_lock(unit) = None).is_ok() {
        return None;
    }
    let left = {
        let mut session = session();
        let left = session.id.zip(session.state.clone());
        session.clear(dir().as_deref());
        left
    };
    let (id, state) = left?;
    let error = SessionStore::with_default_dir().rehome(&id, &state.worktree, &state.original_dir).err()?;
    Some(format!(
        "the session record was not updated ({error}). `--continue` in {} may not find this session.",
        quoted(&state.original_dir)
    ))
}

/// 會話 `id` 的狀態檔內容，**未驗證**；採信前必須通過 [`verify_at`]。只讀，不改行程狀態。
pub fn peek(id: Uuid) -> Option<WorktreeState> {
    load(&file_in(&dir()?, id))
}

/// 使用狀態前的驗證，寫入隔離與 `ExitWorktree` 共用：目前目錄屬於同一個庫，而且記錄的 worktree 存在，
/// 並與庫登記的一筆 linked worktree 完全相同。成功時回傳登記清單，呼叫端不必再查一次。
pub fn verify(state: &WorktreeState, repo: &Repo) -> Result<Worktrees, String> {
    if repo.common_dir != state.common_dir {
        return Err("the current directory belongs to a different git repository".into());
    }
    if !fs::canonicalize(&state.worktree).is_ok_and(|real| real == state.worktree) {
        return Err("the worktree directory no longer exists or was replaced by a link".into());
    }
    let worktrees = repo.worktrees()?;
    if !worktrees.linked.contains(&state.worktree) {
        return Err("it is not a linked worktree of this repository".into());
    }
    Ok(worktrees)
}

/// 舊位置有檔案時只寫 debug log。
pub fn log_old_file(repo: &Repo) {
    let Some(file) = repo.common_dir.parent().map(|root| root.join(OLD_FILE)) else { return };
    if file.symlink_metadata().is_ok() {
        tracing::debug!("ignored {}: worktree state is no longer read from the repository", quoted(&file));
    }
}

/// `home` 下存放狀態檔的目錄；沙箱內一律唯讀。
pub fn dir_in(home: &Path) -> PathBuf {
    home.join(".local/state/ommd/worktrees")
}

fn dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from).filter(|home| home.is_absolute()).map(|home| dir_in(&home))
}

/// 檔名由 `Uuid` 產生，不可能含路徑分隔字元或 `..`。
fn file_in(dir: &Path, id: Uuid) -> PathBuf {
    dir.join(format!("{id}.json"))
}

impl Session {
    const fn new() -> Self {
        Self { bound: false, id: None, state: None }
    }

    fn bind(&mut self, id: Option<Uuid>, dir: Option<&Path>) -> Option<String> {
        let same = self.bound && id.is_some() && id == self.id;
        let entered_at_startup = !self.bound && self.state.is_some();
        (self.bound, self.id) = (true, id);
        if entered_at_startup {
            return self.save(dir);
        }
        if !same {
            self.state = id.zip(dir).and_then(|(id, dir)| load(&file_in(dir, id)));
        }
        None
    }

    fn carry(&mut self, id: Option<Uuid>, dir: Option<&Path>) -> Option<String> {
        (self.bound, self.id) = (true, id);
        self.save(dir)
    }

    fn save(&self, dir: Option<&Path>) -> Option<String> {
        let (Some(id), Some(state)) = (self.id, &self.state) else { return None };
        let saved = dir.ok_or_else(|| io::Error::other("HOME is not set")).and_then(|dir| store(dir, id, state));
        let error = saved.err()?;
        Some(format!(
            "the worktree state was not saved ({error}). If you resume this session later, ExitWorktree can't leave {}.",
            quoted(&state.worktree)
        ))
    }

    fn clear(&mut self, dir: Option<&Path>) {
        self.state = None;
        if let (Some(id), Some(dir)) = (self.id, dir) {
            let _ = fs::remove_file(file_in(dir, id)); // 留下的檔案在 resume 後過不了 `verify`
        }
    }
}

fn store(dir: &Path, id: Uuid, state: &WorktreeState) -> io::Result<()> {
    ensure_dir_700(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?; // 權限為 0600
    file.write_all(&serde_json::to_vec_pretty(state)?)?;
    file.persist(file_in(dir, id))?;
    Ok(())
}

/// 不可信或格式不符時視為沒有狀態。
fn load(path: &Path) -> Option<WorktreeState> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)] // 不跟隨連結；遇到 FIFO 不等待
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.open(path).ok()?;
    let meta = file.metadata().ok()?;
    #[cfg(unix)]
    // SAFETY: geteuid 沒有前置條件。
    let owned = std::os::unix::fs::MetadataExt::uid(&meta) == unsafe { libc::geteuid() };
    #[cfg(not(unix))]
    let owned = path.symlink_metadata().is_ok_and(|m| !m.is_symlink());
    if !meta.is_file() || !owned {
        return None;
    }
    let mut text = Vec::new();
    file.take(MAX_LEN).read_to_end(&mut text).ok()?;
    let state: WorktreeState = serde_json::from_slice(&text).ok()?;
    [&state.common_dir, &state.worktree, &state.original_dir].iter().all(|p| p.is_absolute()).then_some(state)
}

#[cfg(all(test, unix))]
mod tests;
