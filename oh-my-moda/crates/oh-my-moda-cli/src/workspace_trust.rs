//! D-114（REQ-293）：啟動時的資料夾信任判定。
//!
//! [`at_startup`] 在讀取專案設定、執行 git 或任何子程序之前判定一次，結果存在
//! `oh_my_moda_config::trust`。`attach` 與 `respawn` 對各自的資料夾使用同一個 [`decide`]。

use crate::commands::background::trust as record;
use crate::Args;
use oh_my_moda_agent::prompt_text::prompt_text;
use oh_my_moda_config::settings::layer_merge::project_allow;
use oh_my_moda_config::trust::{self, TrustLevel};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

pub(crate) mod arg_errors;
mod dialog;
mod keys;

use dialog::{Choice, Dialog};

/// 沒有取得信任的原因。
pub(crate) enum Refused {
    No,
    Cancelled,
    NoTerminal(PathBuf),
}

impl Refused {
    /// FR-293-04、07 的說明文字。
    pub(crate) fn print(&self) {
        match self {
            Self::No | Self::Cancelled => eprintln!(
                "ommd didn't start because this folder isn't trusted.\n\
                 Run ommd again and choose Yes, or run it in another folder."
            ),
            Self::NoTerminal(folder) => eprintln!(
                "{}\nRun ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.",
                prompt_text("Error: this folder is not trusted: ", &folder.to_string_lossy())
            ),
        }
    }

    pub(crate) fn exit(self) -> ! {
        self.print();
        std::process::exit(if matches!(self, Self::Cancelled) { 0 } else { 1 });
    }
}

/// 判定結果；`confirmed` 表示使用者剛在對話框選了 Yes。
pub(crate) struct Decision {
    pub(crate) level: TrustLevel,
    pub(crate) confirmed: bool,
}

/// `main` 在建立其他執行緒之前呼叫；未取得信任時不返回。
pub(crate) fn at_startup(args: &Args) {
    // SAFETY: 由呼叫端保證此時只有單一執行緒。
    unsafe { record::take_link() };
    let folder = std::env::current_dir().and_then(|d| d.canonicalize()).unwrap_or_default();
    // 背景行程以紀錄為準：命令列上的旗標屬於當初的啟動，不再採用。
    let level = match record::process_level(&folder) {
        Some(level) => level,
        None => {
            if args.trust_workspace {
                trust::request_run_trust();
            }
            trust::evaluate(&folder)
        }
    };
    let level = if needs_trust(args) {
        if level != TrustLevel::Exact {
            arg_errors::exit_if_invalid(args);
        }
        if record::parent_already_asked(level) {
            level
        } else {
            decide(&folder, level).unwrap_or_else(|refused| refused.exit()).level
        }
    } else {
        level
    };
    trust::start(level);
    if args.background && !record::is_background_child() {
        // 背景行程的 stderr 只進記錄檔，由啟動命令告知使用者。
        project_allow::ignored_lines_once().iter().for_each(|line| eprintln!("{line}"));
    }
}

/// 是否會讓專案內容生效，因此須先取得信任（FR-293-01、03、14、18）。
fn needs_trust(args: &Args) -> bool {
    let print = args.print && !args.run; // `--run` 優先於 `--print`，會進入互動迴圈
    if args.background {
        return !print;
    }
    if args.command.is_some() || args.list_models || args.device_code_flow {
        return false;
    }
    if args.remote_control.is_some() {
        return true;
    }
    let other_mode = args.remote_control_client.is_some() || args.startup_download || args.from_pr.is_some() || args.ide;
    !other_mode && !print
}

/// 需要時詢問使用者是否信任 `folder`；`level` 為詢問前的判定。
pub(crate) fn decide(folder: &Path, level: TrustLevel) -> Result<Decision, Refused> {
    let unchanged = Ok(Decision { level, confirmed: false });
    let terminal = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    let parent_only = match level {
        TrustLevel::Exact => return unchanged,
        TrustLevel::Parent => {
            if !terminal || project_allow::find(folder, &Default::default()).is_empty() {
                return unchanged;
            }
            true
        }
        TrustLevel::Untrusted => false,
    };
    let unit = trust::trust_unit(folder);
    if !terminal {
        return Err(Refused::NoTerminal(unit));
    }
    let session_only = dirs::home_dir().is_some_and(|h| h.canonicalize().is_ok_and(|h| h == unit));
    // 讀取失敗（終端機已關閉等）視同取消。
    match dialog::run(&Dialog { folder: &unit, parent_only, session_only }).unwrap_or(Choice::Cancel) {
        Choice::Yes => {
            remember(&unit);
            Ok(Decision { level: TrustLevel::Exact, confirmed: true })
        }
        Choice::No if parent_only => unchanged,
        Choice::No => Err(Refused::No),
        Choice::Cancel => Err(Refused::Cancelled),
    }
}

/// 寫入信任清單；失敗時本次仍視為信任（FR-293-06）。家目錄不會寫入。
fn remember(unit: &Path) {
    let saved = match dirs::home_dir() {
        Some(home) => trust::remember(&home, unit).map(|_| ()),
        None => Err(std::io::Error::other("no home directory")),
    };
    if let Err(e) = saved {
        eprintln!("Warning: could not save the trusted folder, so Yes lasts for this session only: {e}");
    }
}

#[cfg(test)]
mod tests;
