//! 依 hook 設定建立子程序：沒有 `args` 時交給 shell，有 `args` 時直接執行（D-209；REQ-311 FR-311-08）。
//!
//! 兩種寫法只差在程式與參數，stdin、金鑰移除、程序群組在這裡一次設定；心跳與逾時由呼叫端處理。
use super::process_tree;
use oh_my_moda_config::env::subprocess::remove_inherited_credentials;
use oh_my_moda_config::path_rules::Roots;
use oh_my_moda_config::settings::{HookArgs, HookCommand};
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

/// `args` 寫法中會代換的變數；其他 `$名稱` 一律保持原文。
const PROJECT_DIR: &str = "${CLAUDE_PROJECT_DIR}";

/// 準備好可 spawn 的命令；`Ok(None)` 表示沒有設定命令（略過），`Err` 是 hook 失敗的原因。
/// 錯誤訊息不含 `args` 的內容，可能有金鑰。
pub(super) fn command(hook: &HookCommand, context: &Value) -> Result<Option<Command>, String> {
    let shell = hook.command.trim();
    let mut cmd = match &hook.args {
        HookArgs::Invalid(got) => return Err(format!("hook \"args\" must be an array of strings (got {got})")),
        HookArgs::Unset if shell.is_empty() => return Ok(None),
        HookArgs::Unset => {
            let mut cmd = Command::new("sh");
            cmd.arg("-c").arg(shell);
            cmd
        }
        HookArgs::List(_) if shell.is_empty() => return Err("hook has \"args\" but no \"command\"".to_string()),
        HookArgs::List(args) => {
            let dir = project_dir(context);
            let mut cmd = Command::new(substitute(&hook.command, &dir));
            cmd.args(args.iter().map(|arg| substitute(arg, &dir)));
            cmd
        }
    };
    // 工作目錄跟隨事件的 `cwd`（執行單元目錄，與 stdin 的 cwd 一致）；行程目錄不一定是執行單元目錄。
    if let Some(dir) = context.get("cwd").and_then(Value::as_str).map(Path::new).filter(|d| d.is_dir()) {
        cmd.current_dir(dir);
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    process_tree::isolate(&mut cmd);
    // 移除敏感憑證變數，避免 hook 子行程繼承完整環境並將
    // API 金鑰外洩給模型或任務程式碼。
    remove_inherited_credentials(cmd.as_std_mut());
    Ok(Some(cmd))
}

/// 會話起始目錄（同 Claude Code：執行中切換 worktree 不改變）；未登記時用事件的 `cwd`。
fn project_dir(context: &Value) -> OsString {
    let cwd = context.get("cwd").and_then(Value::as_str).unwrap_or_default();
    Roots::current(Path::new(cwd), None).start.into_os_string()
}

/// 只掃描原文一次：代換進去的路徑即使含有變數字樣也不再展開。
fn substitute(text: &str, project_dir: &OsStr) -> OsString {
    let mut out = OsString::new();
    for (i, part) in text.split(PROJECT_DIR).enumerate() {
        if i > 0 {
            out.push(project_dir);
        }
        out.push(part);
    }
    out
}

#[cfg(test)]
mod tests;
