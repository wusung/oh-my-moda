//! turn 期間在 TTY 上監看 Esc（SA-118／REQ-109 AC-109-01）。
//!
//! 背景執行緒每個週期：更新固定底部區（SA-210）→ 取得 stdin 鎖 → 暫時關閉 ICANON
//! （保留 ISIG；使用底部區時 ECHO 已關閉，由它畫出已鍵入的文字）→
//! poll 100ms → 讀取可讀位元組 → 還原 termios → 釋放鎖。
//! - 單獨的 ESC（其後無位元組，或緊接另一個 ESC）視為按下 Esc；
//!   方向鍵等 `ESC [ …` 序列不算。
//! - 其餘位元組存入 `stdin_gate` pending，下一次讀行時取用（預先輸入不遺失）。
//! - turn 內的 y/n 提示宣告等待時（`stdin_gate::prompt_waiting`）不讀 stdin。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

const ESC: u8 = 0x1b;

pub(crate) struct EscWatch {
    stop: Arc<AtomicBool>,
    pressed: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl EscWatch {
    /// stdin 與 stdout 皆為 TTY 時啟動；否則回傳 None。
    pub(crate) fn start() -> Option<Self> {
        use std::io::IsTerminal;
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            return None;
        }
        Self::spawn()
    }

    /// 啟動監看執行緒（不檢查 TTY）。
    pub(super) fn spawn() -> Option<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let pressed = Arc::new(AtomicBool::new(false));
        let (s, p) = (stop.clone(), pressed.clone());
        let handle = std::thread::Builder::new()
            .name("ommd-esc-watch".to_string())
            .spawn(move || imp::watch_loop(&s, &p))
            .ok()?;
        Some(Self { stop, pressed, handle: Some(handle) })
    }

    pub(crate) fn pressed(&self) -> bool {
        self.pressed.load(Ordering::SeqCst)
    }

    /// turn 被中斷後停止監看。監看執行緒可能正卡在 y/n 提示持有的 stdin 鎖，
    /// 因此等它結束期間持續通知提示放棄讀取（含中斷後才開始讀的提示）。
    pub(crate) fn stop_interrupted(self) {
        self.stop.store(true, Ordering::SeqCst);
        while self.handle.as_ref().is_some_and(|h| !h.is_finished()) {
            oh_my_moda_ui::stdin_gate::request_cancel();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

impl Drop for EscWatch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// 拆出 Esc 按鍵：回傳 `(是否按下 Esc, 其餘位元組)`。
/// 單獨的 ESC（位於結尾或緊接另一個 ESC）＝按鍵；`ESC [ A` 等序列原樣保留。
pub(crate) fn split_esc(bytes: &[u8]) -> (bool, Vec<u8>) {
    let mut rest = Vec::with_capacity(bytes.len());
    let mut pressed = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let next = bytes.get(i + 1);
        if !pressed && b == ESC && (next.is_none() || next == Some(&ESC)) {
            pressed = true;
        } else {
            rest.push(b);
        }
        i += 1;
    }
    (pressed, rest)
}

/// 測試同步點：固定「檢查過 `prompt_waiting`、尚未取得 stdin 鎖」的時序。
#[cfg(test)]
pub(super) mod test_sync {
    pub(crate) static BEFORE_LOCK: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

    pub(super) fn before_lock() {
        if let Some(hook) = BEFORE_LOCK.get() {
            hook();
        }
    }
}

#[cfg(unix)]
mod imp {
    use super::{ESC, split_esc};
    use crate::bottom_bar;
    use oh_my_moda_ui::stdin_gate;
    use std::io::BufRead;
    use std::os::fd::AsRawFd;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    const IDLE: Duration = Duration::from_millis(50);

    pub(super) fn watch_loop(stop: &AtomicBool, pressed: &AtomicBool) {
        while !stop.load(Ordering::SeqCst) {
            if stdin_gate::prompt_waiting() {
                std::thread::sleep(IDLE);
                continue;
            }
            #[cfg(test)]
            super::test_sync::before_lock();
            bottom_bar::tick();
            let Some(esc) = read_cycle() else {
                std::thread::sleep(IDLE);
                continue;
            };
            if esc {
                bottom_bar::tick();
                pressed.store(true, Ordering::SeqCst);
                return;
            }
        }
    }

    /// 一個監看週期：讀到的位元組在放開 stdin 鎖之前存入 pending，回傳是否按下 Esc。
    /// `None`＝stdin 已關閉或讀取失敗，或提示已開始等待（呼叫方稍候再試）。
    fn read_cycle() -> Option<bool> {
        let stdin = std::io::stdin();
        let mut locked = stdin.lock();
        // 取得鎖之前提示可能已開始並改好 termios：不可再動。
        if stdin_gate::prompt_waiting() {
            return None;
        }
        bottom_bar::sync_echo();
        let fd = stdin.as_raw_fd();
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut orig) } != 0 {
            return None;
        }
        let mut raw = orig;
        raw.c_lflag &= !libc::ICANON;
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) };
        let mut out = Vec::new();
        let mut ok = true;
        // 分段等待：提示開始後盡快讓出 stdin，提示才來得及開啟 ECHO（SA-210）。
        let readable = (0..5).any(|_| stdin_gate::prompt_waiting() || poll_readable(fd, 20));
        if readable && !stdin_gate::prompt_waiting() {
            ok = read_available(&mut locked, &mut out);
            // 結尾的 ESC 可能是序列開頭：短暫等待後續位元組再判定。
            if ok && out.last() == Some(&ESC) && poll_readable(fd, 30) {
                ok = read_available(&mut locked, &mut out);
            }
        }
        unsafe { libc::tcsetattr(fd, libc::TCSANOW, &orig) };
        if !ok {
            return None;
        }
        let (esc, rest) = split_esc(&out);
        stdin_gate::push_pending(&rest);
        Some(esc)
    }

    fn poll_readable(fd: i32, timeout_ms: i32) -> bool {
        let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, timeout_ms) > 0 && pfd.revents & libc::POLLIN != 0 }
    }

    /// 讀取一次（含 std 內部緩衝）；EOF 或錯誤回傳 false。
    fn read_available(locked: &mut std::io::StdinLock<'_>, out: &mut Vec<u8>) -> bool {
        match locked.fill_buf() {
            Ok(buf) if !buf.is_empty() => {
                out.extend_from_slice(buf);
                let n = buf.len();
                locked.consume(n);
                true
            }
            _ => false,
        }
    }
}

#[cfg(not(unix))]
mod imp {
    use std::sync::atomic::AtomicBool;
    pub(super) fn watch_loop(_stop: &AtomicBool, _pressed: &AtomicBool) {}
}
