//! D-218：回合中的詢問要能收到單獨的 Esc。
//!
//! 終端在整行模式下，按下 Esc 不會立即交出資料。詢問期間把 `VEOL`（額外的行結束字元）設為 ESC，
//! 核心就會在收到 ESC 時交出目前這一行；回顯、退格與 Enter 仍由核心處理。

use super::ESC;
use std::sync::atomic::{AtomicBool, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);

/// 存在期間 `VEOL` 為 ESC。只還原這一個欄位：期間底部區會改 ECHO。
pub(super) struct EscKey {
    original: libc::cc_t,
}

impl EscKey {
    /// stdin 不是終端時為 `None`。呼叫端須持有 stdin 鎖。
    pub(super) fn listen() -> Option<Self> {
        let original = swap_veol(ESC)?;
        ACTIVE.store(true, Ordering::SeqCst);
        Some(Self { original })
    }
}

impl Drop for EscKey {
    fn drop(&mut self) {
        swap_veol(self.original);
        ACTIVE.store(false, Ordering::SeqCst);
    }
}

/// 有詢問改了終端設定、還沒還原。
pub(super) fn active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

/// stdin 目前的終端設定。
pub(super) fn termios() -> Option<libc::termios> {
    // SAFETY: termios 為純資料結構，tcgetattr 只寫入該結構。
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    (unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut t) } == 0).then_some(t)
}

/// 換掉 `VEOL`，回傳原值。
fn swap_veol(value: libc::cc_t) -> Option<libc::cc_t> {
    let mut t = termios()?;
    let original = std::mem::replace(&mut t.c_cc[libc::VEOL], value);
    super::prompt::set_termios(&t).ok()?;
    Some(original)
}

/// 擦掉終端回顯的 `^[`，並換到下一行，讓後續訊息從行首開始。
pub(super) fn erase_echo() {
    use std::io::Write;
    let echoed = termios().is_some_and(|t| t.c_lflag & libc::ECHO != 0 && t.c_lflag & libc::ECHOCTL != 0);
    let mut out = std::io::stdout();
    let _ = out.write_all(if echoed { b"\x08 \x08\x08 \x08\r\n" } else { b"\r\n" });
    let _ = out.flush();
}
