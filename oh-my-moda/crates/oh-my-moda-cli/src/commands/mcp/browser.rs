//! D-053：`mcp login` 開啟瀏覽器（不加相依）：Linux `xdg-open`、macOS `open`、Windows `rundll32 url.dll,FileProtocolHandler`。
//! 只確認命令能啟動；不等待瀏覽器結束（部分瀏覽器會讓 xdg-open 阻塞到視窗關閉）。

use anyhow::{Context, Result};
use std::process::Stdio;

/// 嘗試以系統預設瀏覽器開啟 `url`；命令無法啟動時回傳 Err，由呼叫端退回印 URL。
pub(crate) fn open(url: &str) -> Result<()> {
    let mut cmd = if cfg!(target_os = "macos") {
        oh_my_moda_config::env::subprocess::sensitive_command("open")
    } else if cfg!(windows) {
        // cmd /C start 會把 URL 中的 & 當命令分隔；rundll32 直接交給預設處理程式。
        let mut c = oh_my_moda_config::env::subprocess::sensitive_command("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        oh_my_moda_config::env::subprocess::sensitive_command("xdg-open")
    };
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("無法啟動瀏覽器開啟命令")?;
    Ok(())
}
