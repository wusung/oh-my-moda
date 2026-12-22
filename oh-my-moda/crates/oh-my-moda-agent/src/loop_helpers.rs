use serde_json::Value;
use std::io::{IsTerminal, Write};

/// 印出詢問；供 `stdin_gate::ask_line` 在移走先前輸入之後呼叫（D-149）。
pub(crate) fn show_question(question: &str) -> std::io::Result<()> {
    let mut out = std::io::stdout();
    write!(out, "{question}")?;
    out.flush()
}

/// True when stdin is a TTY whose ECHO flag is currently cleared. The
/// interactive session keeps ECHO enabled (D-018), so this normally returns
/// false and the kernel echoes the y/n answer line naturally.
pub(crate) fn stdin_echo_suspended() -> bool {
    // SA-210：固定底部區在提示期間開啟 ECHO，答案已由終端回顯。
    if !std::io::stdin().is_terminal() || oh_my_moda_ui::stdin_gate::prompt_hook_installed() {
        return false;
    }
    #[cfg(unix)]
    {
        let mut t: libc::termios = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut t) };
        rc == 0 && (t.c_lflag & libc::ECHO) == 0
    }
    // No termios on non-unix: assume echo is on (the interactive default, D-018).
    #[cfg(not(unix))]
    {
        false
    }
}

/// Main argument of a tool used for deny-rule pattern matching
/// (Bash→command, Write/Edit/Read→path). Other tools have no main argument.
pub(crate) fn main_tool_arg(tool_name: &str, args: &Value) -> Option<String> {
    let key = match tool_name {
        "bash" => "command",
        "write" | "edit" | "read" => "path",
        _ => return None,
    };
    args.get(key).and_then(Value::as_str).map(str::to_string)
}
