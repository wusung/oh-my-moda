//! `--disable-slash-commands`（REQ-027 FR-027-05）：互動模式不執行任何 `/` 命令與技能，也不送給模型。

use oh_my_moda_agent::terminal_text::for_stdout;

/// 旗標存在而且輸入是 `/<名稱> [參數]` 時印出說明，回傳 `true`。
/// 第一個詞另含 `/` 的是路徑，照一般訊息送出。
pub(super) fn report(disabled: bool, input: &str) -> bool {
    let Some(message) = message(input).filter(|_| disabled) else { return false };
    println!("{}", for_stdout(&message));
    true
}

fn message(input: &str) -> Option<String> {
    // MCP prompt commands are never disabled by --disable-slash-commands
    // (REQ-314 FR-314-14): they run like any other MCP prompt.
    if input.starts_with("/mcp__") {
        return None;
    }
    let rest = input.strip_prefix('/')?;
    let (name, args) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    if name.contains('/') {
        return None;
    }
    let args = args.trim();
    let detail = if args.is_empty() { String::new() } else { format!("\nArgs from unknown skill: {args}") };
    Some(format!("Unknown command: /{name}{detail}"))
}
