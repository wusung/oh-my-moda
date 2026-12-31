//! 寫入受保護路徑與刪除關鍵路徑的判定（D-135；REQ-289 FR-289-05 c、d、f，REQ-153 FR-153-26）。
//!
//! [`check`] 只回答「這次呼叫會碰到什麼」，不含權限模式；各模式如何處理由呼叫端決定
//! （[`decision`]；auto 模式見 `auto_scope`）。每次都依檔案系統現況判定。
//!
//! - `names`：清單與名稱比對；`session`：例外與額外保護的路徑。
//! - `check`：單一路徑；`expand`：大括號、`~`、萬用字元。
//! - `unknown`：刪除目標含變數或命令替換；`vars`：命令內的變數設定；`wild`：無法預知結果的萬用字元。
//! - `later`：之後才計算或執行的命令；也是同一段文字各種讀法的入口。
//! - `inline`：`sh -c` 等內嵌腳本；`budget`：展開後內容的總量上限。
//! - `found`：`find`、`xargs` 執行時才決定的引數。
//! - `bash_only`、`ampersand`：只有 bash 或 dash 才有的解讀。
//! - `walk`：走訪 Bash 各段命令並追蹤目前目錄（與 `bash_files` 共用）；`command`：各段命令的判定；
//!   `wrapper`、`options`：包裝指令與選項。

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Decision, ToolClass};
use crate::settings::PermissionMode;

mod ampersand;
pub(crate) mod bash_only;
mod budget;
mod check;
pub(super) mod later;
pub(super) mod command;
pub(crate) mod expand;
mod found;
mod inline;
pub(crate) mod names;
pub(super) mod options;
mod session;
mod unknown;
mod vars;
pub(super) mod walk;
mod wild;
mod wrapper;

pub use session::{register_startup, startup, startup_paths, Session};

/// `path` 是否在受保護路徑內；`cwd` 所在的 `.claude/worktrees/<名>` 視為一般路徑。
pub fn is_protected_path(path: &std::path::Path, cwd: &std::path::Path) -> bool {
    names::is_protected(path, names::Worktrees::Containing(cwd))
}

/// 判定結果；內容為命中的路徑（含展開時是命令中的寫法），供訊息顯示。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hit {
    ProtectedWrite(PathBuf),
    CriticalRemoval(PathBuf),
    /// 刪除目標含變數或命令替換，執行前無法判斷；allow 規則可以核准（FR-153-26）。
    UnknownRemoval(PathBuf),
}

/// 工具呼叫是否寫入受保護路徑、刪除關鍵路徑，或刪除無法判斷的目標；都不是時回 `None`。
/// 命中多項時依序取關鍵路徑、受保護路徑、無法判斷。
pub fn check(tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>, session: &Session) -> Option<Hit> {
    let checker = check::Checker::new(cwd, home, session);
    let text = |keys: &[&str]| keys.iter().find_map(|k| args.get(*k).and_then(Value::as_str));
    match tool_name.to_ascii_lowercase().as_str() {
        "write" | "edit" => checker.edit(text(&["path", "file_path"])?),
        "notebookedit" => checker.edit(text(&["notebook_path"])?),
        "bash" => command::check(text(&["command"])?, &checker),
        _ => None,
    }
}

/// 不能由 allow 規則核准的呼叫在 Manual、AcceptEdits、DontAsk 的結果；其他模式與其他呼叫回
/// `None`，照原流程。Auto 模式由 `auto_scope::decision` 處理（D-133）。Plan 對 Guarded 命中
/// 回 Prompt；BypassPermissions 對 ProtectedWrite 回 None（原流程放行）、對 CriticalRemoval 回
/// Prompt。[`ToolClass::AlwaysAsk`] 在 Plan、BypassPermissions 也要詢問。
pub fn decision(mode: PermissionMode, class: &ToolClass) -> Option<Decision> {
    if mode == PermissionMode::Auto {
        return super::auto_scope::decision(class);
    }
    let hit = match class {
        ToolClass::Guarded { hit, .. } => hit,
        ToolClass::AlwaysAsk(what) => {
            return match mode {
                PermissionMode::DontAsk => Some(Decision::Deny { reason: format!("permission denied: DontAsk mode: {what}") }),
                PermissionMode::Auto => None,
                _ => Some(Decision::Prompt { reason: "allow rules cannot approve this".to_string() }),
            }
        }
        _ => return None,
    };
    let reason = match hit {
        Hit::ProtectedWrite(p) => format!("writes to protected path {}; allow rules cannot approve this", p.display()),
        Hit::CriticalRemoval(p) => format!("removes critical path {}; allow rules cannot approve this", p.display()),
        Hit::UnknownRemoval(_) => return None,
    };
    match mode {
        PermissionMode::DontAsk => Some(Decision::Deny { reason: format!("permission denied: DontAsk mode: {reason}") }),
        PermissionMode::Manual | PermissionMode::Accept | PermissionMode::AcceptEdits | PermissionMode::Plan => {
            Some(Decision::Prompt { reason })
        }
        PermissionMode::BypassPermissions => match hit {
            Hit::ProtectedWrite(_) => None,
            Hit::CriticalRemoval(_) => Some(Decision::Prompt { reason }),
            Hit::UnknownRemoval(_) => None,
        },
        PermissionMode::Auto => None,
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(crate) use later::tests::visited;
#[cfg(all(test, unix))]
pub(super) mod tests;
