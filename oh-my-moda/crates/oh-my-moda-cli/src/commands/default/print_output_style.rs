//! REQ-075 FR-075-07：`--print` 路徑在送模型前本地處理 `/output-style`（對標 Claude Code）。
//! 解析與寫檔重用 `oh_my_moda_agent::slash_commands::output_style`，與互動路徑同一套規則。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::output_style;
use oh_my_moda_config::output_style::DEFAULT_STYLE;

/// prompt 去頭尾空白後為 `/output-style` 或 `/output-style <風格>` 時回傳參數（無參數為 `Some(None)`）。
fn parse(prompt: &str) -> Option<Option<&str>> {
    let rest = prompt.trim().strip_prefix("/output-style")?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(rest.split_whitespace().next())
}

/// 若 prompt 為 `/output-style` 指令則本地處理後結束行程（不送模型）；否則直接返回。
/// 無參數：列出風格，exit 0。已知風格：寫入 `.claude/settings.local.json`、stdout 確認，exit 0。
/// 未知風格或寫檔失敗：stderr 報錯，exit 1。
pub(super) fn handle(prompt: &str, agent: &Agent) {
    let Some(arg) = parse(prompt) else { return };
    let Some(requested) = arg else {
        let current = agent.settings.output_style.as_deref().unwrap_or(DEFAULT_STYLE);
        print!("{}", output_style::list_output_styles(&agent.output_styles, current));
        exit(0);
    };
    let name = match output_style::resolve_output_style(&agent.output_styles, requested) {
        Ok(name) => name,
        Err(msg) => {
            eprintln!("ommd: {msg}");
            exit(1);
        }
    };
    if let Err(e) = output_style::write_output_style_local_settings(&name) {
        eprintln!("ommd: failed to persist output style to .claude/settings.local.json: {e}");
        exit(1);
    }
    println!("Output style set to {name}. Saved to .claude/settings.local.json.");
    exit(0);
}

fn exit(code: i32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    std::process::exit(code);
}
