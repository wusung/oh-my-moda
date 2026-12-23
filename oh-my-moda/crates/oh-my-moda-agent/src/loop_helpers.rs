use std::io::{IsTerminal, Write};

/// 印出詢問；供 `stdin_gate::ask_line` 在移走先前輸入之後呼叫（D-149）。
pub(crate) fn show_question(question: &str) -> std::io::Result<()> {
    let mut out = std::io::stdout();
    write!(out, "{question}")?;
    out.flush()
}

/// 詢問被 Esc 結束後，等回合被中斷才放行（D-218）。中斷監看每 50 ms 才檢查一次；先回報「拒絕」
/// 會跳出下一個詢問或送出下一個請求。回合被中斷時，這個 future 連同回合一起丟棄；
/// 不屬於該回合的背景工作則在監看結束後繼續，視為拒絕。
pub(crate) async fn wait_if_escaped() {
    while oh_my_moda_ui::stdin_gate::esc_seen() {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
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
