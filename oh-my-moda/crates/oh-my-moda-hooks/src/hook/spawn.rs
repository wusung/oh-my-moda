//! 依 hook 設定建立子程序：沒有 `args` 時交給 shell，有 `args` 時直接執行（D-209；REQ-311 FR-311-08）。
//!
//! 兩種寫法只差在程式與參數，stdin、金鑰移除、程序群組在這裡一次設定；心跳與逾時由呼叫端處理。
use super::{process_tree, PluginHooks};
use oh_my_moda_config::env::subprocess::sensitive_tokio_command;
use oh_my_moda_config::path_rules::Roots;
use oh_my_moda_config::settings::{HookArgs, HookCommand};
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

/// 設定檔 `args` 寫法中會代換的變數；其他 `$名稱` 一律保持原文。
const PROJECT_DIR: &str = "${CLAUDE_PROJECT_DIR}";
const PLUGIN_ROOT: &str = "${CLAUDE_PLUGIN_ROOT}";
const PLUGIN_DATA: &str = "${CLAUDE_PLUGIN_DATA}";

/// 準備好可 spawn 的命令；`Ok(None)` 表示沒有設定命令（略過），`Err` 是 hook 失敗的原因。
/// 錯誤訊息不含 `args` 的內容，可能有金鑰。
/// 外掛 hook（`plugin` 為 `Some`）：三個變數以環境變數提供，`args` 寫法再代換三個變數（FR-311-06）；
/// shell 寫法的路徑不代換進命令字串，避免路徑中的字元被 shell 解讀。
pub(super) fn command(hook: &HookCommand, context: &Value, plugin: Option<&PluginHooks>) -> Result<Option<Command>, String> {
    let shell = hook.command.trim();
    let project = project_dir(context);
    let mut cmd = match &hook.args {
        HookArgs::Invalid(got) => return Err(format!("hook \"args\" must be an array of strings (got {got})")),
        HookArgs::Unset if shell.is_empty() => return Ok(None),
        HookArgs::Unset => {
            let mut cmd = sensitive_tokio_command("sh");
            cmd.arg("-c").arg(shell);
            cmd
        }
        HookArgs::List(_) if shell.is_empty() => return Err("hook has \"args\" but no \"command\"".to_string()),
        HookArgs::List(args) => {
            let vars = substitutions(plugin, &project);
            let mut cmd = sensitive_tokio_command(substitute(&hook.command, &vars));
            cmd.args(args.iter().map(|arg| substitute(arg, &vars)));
            cmd
        }
    };
    if let Some(plugin) = plugin {
        // 在 sensitive_tokio_command 移除金鑰之後設定（FR-311-06 與 FR-311 金鑰規則）。
        cmd.env("CLAUDE_PLUGIN_ROOT", &plugin.root).env("CLAUDE_PROJECT_DIR", &project);
        if let Some(data_dir) = &plugin.data_dir {
            cmd.env("CLAUDE_PLUGIN_DATA", data_dir);
        }
    }
    // 工作目錄跟隨事件的 `cwd`（執行單元目錄，與 stdin 的 cwd 一致）；行程目錄不一定是執行單元目錄。
    if let Some(dir) = context.get("cwd").and_then(Value::as_str).map(Path::new).filter(|d| d.is_dir()) {
        cmd.current_dir(dir);
    }
    // D-188：`Interrupt` hook 在背景執行，期間換會話會改掉這個變數；以中斷當下的值為準。
    if context.get("hook_event_name").and_then(Value::as_str) == Some("Interrupt") {
        match context.get("scratchpad_dir").and_then(Value::as_str) {
            Some(dir) => cmd.env("OMMD_SCRATCHPAD_DIR", dir),
            None => cmd.env_remove("OMMD_SCRATCHPAD_DIR"),
        };
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    process_tree::isolate(&mut cmd);
    Ok(Some(cmd))
}

/// 會話起始目錄（同 Claude Code：執行中切換 worktree 不改變）；未登記時用事件的 `cwd`。
fn project_dir(context: &Value) -> OsString {
    let cwd = context.get("cwd").and_then(Value::as_str).unwrap_or_default();
    Roots::current(Path::new(cwd), None).start.into_os_string()
}

/// 代換表：外掛為三個變數，設定檔只有 `CLAUDE_PROJECT_DIR`。
fn substitutions(plugin: Option<&PluginHooks>, project: &OsStr) -> Vec<(&'static str, OsString)> {
    match plugin {
        Some(p) => vec![
            (PLUGIN_ROOT, p.root.clone().into_os_string()),
            (PLUGIN_DATA, p.data_dir.clone().unwrap_or_default().into_os_string()),
            (PROJECT_DIR, project.to_os_string()),
        ],
        None => vec![(PROJECT_DIR, project.to_os_string())],
    }
}

/// 只掃描原文一次：代換進去的值即使含有變數字樣也不再展開。
fn substitute(text: &str, vars: &[(&'static str, OsString)]) -> OsString {
    let mut out = OsString::new();
    let mut rest = text;
    while let Some(pos) = rest.find("${") {
        out.push(&rest[..pos]);
        let tail = &rest[pos..];
        match vars.iter().find(|(name, _)| tail.starts_with(*name)) {
            Some((name, value)) => {
                out.push(value);
                rest = &tail[name.len()..];
            }
            None => {
                out.push("${");
                rest = &tail[2..];
            }
        }
    }
    out.push(rest);
    out
}

#[cfg(test)]
mod tests;
