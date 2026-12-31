//! D-114（REQ-293 FR-293-14、16、17）：背景工作階段的信任紀錄。
//!
//! 判定結果存在使用者目錄的工作階段紀錄，並綁定當時資料夾的實際路徑。行程之間只以環境變數
//! 傳遞紀錄的識別碼；[`take_link`] 在啟動時讀取並移除，Bash、hook 等子程序不會繼承。

use super::store::{BackgroundSessionRecord, BackgroundSessionStore};
use crate::workspace_trust::{decide, Refused};
use crate::Args;
use clap::Parser;
use oh_my_moda_config::settings::layer_merge::project_allow::{self, Scope};
use oh_my_moda_config::settings_env;
use oh_my_moda_config::trust::{self, TrustLevel};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Set on the worker child: the background record id it belongs to.
pub(super) const WORKER_ENV: &str = "OMMD_BG_WORKER";
/// Set by `ommd respawn`: reuse this record instead of creating a new one.
pub(super) const RESPAWN_ENV: &str = "OMMD_BG_RESPAWN";
/// `ommd attach` 啟動的互動行程：所接回的紀錄。
pub(super) const ATTACH_ENV: &str = "OMMD_BG_ATTACH";
/// 與上面三個變數一起設定：紀錄所在的目錄。
const STORE_ENV: &str = "OMMD_BG_STORE";

pub(super) const FLAG: &str = "--trust-workspace";
pub(super) const SAFE_MODE_FLAG: &str = "--safe-mode";
pub(super) const RESTRICTED_FLAG: &str = "--restricted";

/// 工作階段紀錄中的信任結果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustRecord {
    pub level: TrustLevel,
    /// 判定時資料夾的實際路徑。
    pub folder: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LinkKind {
    Worker,
    Respawn,
    Attach,
}

static LINK: OnceLock<Option<(LinkKind, String)>> = OnceLock::new();
static STORE: OnceLock<Option<PathBuf>> = OnceLock::new();

/// 讀取並移除上層 ommd 行程傳來的紀錄識別碼。
///
/// # Safety
/// 會改動行程環境，須在其他執行緒建立前呼叫。
pub(crate) unsafe fn take_link() {
    let mut link = None;
    for (kind, var) in [(LinkKind::Attach, ATTACH_ENV), (LinkKind::Respawn, RESPAWN_ENV), (LinkKind::Worker, WORKER_ENV)] {
        if let Ok(id) = std::env::var(var) {
            link = Some((kind, id));
        }
        // SAFETY: 由呼叫端保證此時只有單一執行緒。
        unsafe { std::env::remove_var(var) };
    }
    let store = std::env::var_os(STORE_ENV).filter(|dir| link.is_some() && !dir.is_empty());
    // SAFETY: 同上。
    unsafe { std::env::remove_var(STORE_ENV) };
    // 正式的呼叫端都經 `link_child`，一定同時帶紀錄目錄；沒有的是使用者自己設的變數，不成立。
    let link = link.filter(|_| store.is_some());
    let _ = STORE.set(store.map(PathBuf::from));
    let _ = LINK.set(link);
}

/// 上層 ommd 使用的紀錄目錄。設定檔的 `env` 可以改變預設目錄，本行程仍要找到同一份紀錄（D-145）。
pub(super) fn linked_store() -> Option<&'static Path> {
    STORE.get()?.as_deref()
}

/// 讓 `cmd` 啟動的 ommd 接上紀錄 `id`（`var` 是上面的其中一個變數），並由它自己重新套用設定檔的 `env`。
pub(super) fn link_child(cmd: &mut Command, var: &str, id: &str, store: &BackgroundSessionStore) {
    settings_env::restore_launch_env(cmd);
    cmd.env(var, id).env(STORE_ENV, store.dir());
}

/// 本行程以 `kind` 身分所屬的紀錄識別碼。
pub(super) fn link(kind: LinkKind) -> Option<&'static str> {
    LINK.get()?.as_ref().filter(|(k, _)| *k == kind).map(|(_, id)| id.as_str())
}

/// 本行程是背景工作階段的 worker，或 `respawn` 啟動的監督行程。
pub(crate) fn is_background_child() -> bool {
    link(LinkKind::Worker).or(link(LinkKind::Respawn)).is_some()
}

/// `attach` 已經問過「只信任上層」的問題，不再問第二次。
pub(crate) fn parent_already_asked(level: TrustLevel) -> bool {
    level == TrustLevel::Parent && link(LinkKind::Attach).is_some()
}

/// 本行程由紀錄決定的信任結果；`None`＝不是背景工作階段的行程，或接回時紀錄不適用。
pub(crate) fn process_level(folder: &Path) -> Option<TrustLevel> {
    let (kind, id) = LINK.get()?.as_ref()?;
    let recorded = BackgroundSessionStore::with_default_dir().find(id).and_then(|r| recorded_level(&r, folder));
    match kind {
        LinkKind::Worker | LinkKind::Respawn => Some(recorded.unwrap_or_default()),
        // 接回時旗標優先；紀錄不適用就照一般啟動判定。
        LinkKind::Attach => recorded.filter(|_| !std::env::args().any(|a| a == FLAG)),
    }
}

/// 紀錄對 `folder` 的信任結果。沒有欄位、未信任或路徑不同時為 `None`。
fn recorded_level(record: &BackgroundSessionRecord, folder: &Path) -> Option<TrustLevel> {
    let trust = record.trust.as_ref()?;
    (trust.level != TrustLevel::Untrusted && trust.folder == folder).then_some(trust.level)
}

/// 本次啟動要寫入新紀錄的結果。
pub(super) fn for_new_record() -> Option<TrustRecord> {
    let folder = std::env::current_dir().and_then(|d| d.canonicalize()).ok()?;
    Some(TrustRecord { level: trust::session_level(), folder })
}

/// 接回或重啟時使用的資料夾：紀錄的資料夾，已不存在時為目前資料夾。
pub(super) fn session_folder(record: &BackgroundSessionRecord) -> PathBuf {
    let recorded = record.cwd.as_deref().map(PathBuf::from).filter(|d| d.is_dir());
    let folder = recorded.or_else(|| std::env::current_dir().ok()).unwrap_or_default();
    folder.canonicalize().unwrap_or(folder)
}

/// 依紀錄判定 `folder`，需要時詢問。回傳 (結果, 是否剛選了 Yes)。
pub(super) fn resolve(record: &BackgroundSessionRecord, folder: &Path) -> Result<(TrustLevel, bool), Refused> {
    if trust::run_requested() {
        return Ok((TrustLevel::Exact, false));
    }
    if let Some(level) = recorded_level(record, folder) {
        return Ok((level, false));
    }
    decide(folder, trust::evaluate(folder)).map(|d| (d.level, d.confirmed))
}

/// 信任結果與資料夾一起寫入紀錄。
pub(super) fn save(store: &BackgroundSessionStore, id: &str, level: TrustLevel, folder: &Path) -> Result<(), String> {
    let mut record = store.find_or_err(id)?;
    record.cwd = Some(folder.to_string_lossy().into_owned());
    record.trust = Some(TrustRecord { level, folder: folder.to_path_buf() });
    store.save(&record)
}

/// 解析紀錄中的命令；無法解析（舊版參數）時為 `None`。
pub(super) fn recorded_args(argv: &[String]) -> Option<Args> {
    let argv = std::iter::once("ommd".to_string()).chain(argv.iter().cloned()).collect();
    Args::try_parse_from(crate::preprocess_print_argv(argv).0).ok()
}

/// REQ-051 FR-051-09：以環境變數或設定檔啟用的 safe mode 也寫進記錄的命令，重啟時環境不同仍然有效。
pub(super) fn keep_safe_mode(argv: &mut Vec<String>, safe_mode: bool) {
    if safe_mode && recorded_args(argv).is_some_and(|args| !args.safe_mode) {
        argv.insert(0, SAFE_MODE_FLAG.to_string());
    }
}

/// REQ-050：受限狀態寫進命令，之後由不受限的 shell `respawn`、`attach` 仍然受限。
pub(super) fn keep_restricted(argv: &mut Vec<String>, restricted: bool) {
    if restricted && !recorded_args(argv).is_some_and(|args| args.restricted) {
        argv.insert(0, RESTRICTED_FLAG.to_string());
    }
}

/// 重啟後會被忽略的專案 allow 規則，由 `respawn` 印出。
pub(super) fn print_ignored(folder: &Path, args: Option<&Args>) {
    let scope = Scope {
        sources: args.and_then(|a| a.setting_sources.as_deref()),
        custom: args.and_then(|a| a.settings.as_deref()),
        restricted: args.is_some_and(|a| a.restricted),
    };
    for allow in project_allow::find(folder, &scope) {
        eprintln!("{}", allow.ignored_line());
    }
}

/// 從命令移除信任旗標（`--` 之後的提示文字不動）：信任以紀錄為準，不留在命令裡。
pub(super) fn forget(argv: &mut Vec<String>) {
    let mut options = true;
    argv.retain(|a| {
        options &= a != "--";
        !(options && a == FLAG)
    });
}

#[cfg(test)]
mod tests;
