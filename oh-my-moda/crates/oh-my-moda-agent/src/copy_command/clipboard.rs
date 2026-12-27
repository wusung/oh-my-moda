//! `/copy` 的系統剪貼簿寫入（REQ-095 FR-095-04）。
//!
//! 依序嘗試 pbcopy（macOS）、wl-copy（Wayland）、xclip／xsel（X11）、clip.exe／clip（Windows、WSL）；
//! 全部失敗即回報原因，由呼叫端降級為 `w` 寫檔提示，不得假裝成功。

use std::io::{self, Write};
use std::process::Stdio;

/// 剪貼簿工具候選（指令, 參數），依優先順序。
pub(super) const CLIPBOARD_COMMANDS: &[(&str, &[&str])] = &[
    ("pbcopy", &[]),
    ("wl-copy", &[]),
    ("xclip", &["-selection", "clipboard"]),
    ("xsel", &["--clipboard", "--input"]),
    ("clip.exe", &[]),
    ("clip", &[]),
];

/// 剪貼簿不可用時的說明（含 SSH 提示）。
fn unavailable_reason() -> String {
    let ssh = std::env::var_os("SSH_CONNECTION").is_some() || std::env::var_os("SSH_TTY").is_some();
    let env = if ssh { "SSH 連線" } else { "無圖形環境（headless）" };
    format!("未偵測到可用的剪貼簿工具（pbcopy/wl-copy/xclip/xsel/clip），或寫入失敗；目前可能為{env}")
}

/// 將文字寫入系統剪貼簿；成功回傳所用工具名稱，失敗回傳原因說明。
pub(super) fn write_to_clipboard(text: &str) -> Result<String, String> {
    for (cmd, args) in CLIPBOARD_COMMANDS {
        if run_clipboard(cmd, args, text).is_ok() {
            return Ok((*cmd).to_string());
        }
    }
    Err(unavailable_reason())
}

/// 單一剪貼簿工具的寫入：將文字餵入 stdin，結束代碼為 0 才算成功。
pub(super) fn run_clipboard(cmd: &str, args: &[&str], text: &str) -> io::Result<()> {
    let mut child = oh_my_moda_config::env::subprocess::sensitive_command(cmd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // 寫入失敗（例如工具提早結束）仍要 wait，避免殭屍行程。
        let written = stdin.write_all(text.as_bytes());
        drop(stdin);
        let status = child.wait()?;
        written?;
        if status.success() {
            return Ok(());
        }
        return Err(io::Error::new(io::ErrorKind::Other, format!("{cmd} 結束代碼非零：{status}")));
    }
    let _ = child.wait();
    Err(io::Error::new(io::ErrorKind::Other, "剪貼簿工具未開啟 stdin"))
}
