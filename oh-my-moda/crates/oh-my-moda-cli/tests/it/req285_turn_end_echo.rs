//! REQ-285 AC-285-04／A.6（SA-303 V2）：回合結束後、提示框出現前送出的按鍵不得回顯。
//!
//! 測試：每看到上一回合的完成列（`✻ … · done …`）就立刻送出下一則訊息，連續 20 個回合。
//! 偶數回合送「文字＋Enter」；奇數回合先送文字，等輸入列顯示該文字後再送 Enter。
//! 結果：對話區每則使用者訊息只出現一次、沒有多出的列，stub 收到的最後一則使用者文字與送出的相同。
#![cfg(unix)]

use super::d198_support::{assert_lines, last_user, text, Screen, Stub};

const ROUNDS: usize = 20;

/// 歷史中的完成列數量（`✻ <動詞> for Ns · done <時間>`）。
fn done_rows(screen: &Screen) -> usize {
    screen.history().iter().filter(|l| l.starts_with("✻ ") && l.contains(" · done ")).count()
}

#[test]
fn req285_v2_turn_end_keys_are_not_echoed() {
    let replies: Vec<_> = (0..ROUNDS).map(|i| text(&format!("ANS{i:02}"))).collect();
    let stub = Stub::start(replies);
    let Some(screen) = Screen::start(&stub, (120, 40), "") else { return };
    screen.wait_idle("");

    for i in 0..ROUNDS {
        stub.release(i + 1);
        let token = format!("Q{i:02}X");
        // 第 i 回合的完成列出現（i 為 0 時即為閒置）後，立刻送出。
        screen.wait(&format!("第 {i} 回合完成列"), |_| done_rows(&screen) == i);
        screen.typed(&token);
        if i % 2 == 0 {
            screen.key("Enter");
        } else {
            screen.wait_input(&token);
            screen.key("Enter");
        }
        screen.wait(&format!("第 {i} 回合完成"), |_| done_rows(&screen) == i + 1);
    }
    screen.wait_idle("");

    let history = screen.history();
    assert_eq!(done_rows(&screen), ROUNDS, "完成列應恰為 {ROUNDS} 列：\n{}", history.join("\n"));
    for i in 0..ROUNDS {
        let token = format!("Q{i:02}X");
        let answer = format!("ANS{i:02}");
        assert_lines(&history, &format!("❯ {token}"), 1);
        let shown = history.iter().filter(|l| l.contains(&token)).count();
        assert_eq!(shown, 1, "{token} 應只顯示一次（回顯多出列）：\n{}", history.join("\n"));
        let answers = history.iter().filter(|l| l.contains(&answer)).count();
        assert_eq!(answers, 1, "{answer} 應只顯示一次：\n{}", history.join("\n"));
        let body = stub.request(i + 1, &screen);
        assert!(last_user(&body).concat().contains(&token), "第 {} 則請求應含 {token}：{:?}", i + 1, last_user(&body));
    }
    assert_eq!(stub.count(), ROUNDS, "模型請求數");
}

/// 讀取 pane 的 tty 上 ECHO 旗標的取樣器：連續讀 termios，記錄 ECHO 開啟的次數。
pub(super) struct EchoSampler {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    handle: std::thread::JoinHandle<(usize, usize)>,
}

impl EchoSampler {
    pub(super) fn start(tty: String) -> Self {
        use std::sync::atomic::{AtomicBool, Ordering};
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::spawn(move || {
            let path = std::ffi::CString::new(tty).unwrap();
            // SAFETY: 只讀取 termios，fd 於結束時關閉。
            let fd = unsafe { libc::open(path.as_ptr(), libc::O_RDONLY | libc::O_NOCTTY | libc::O_NONBLOCK) };
            assert!(fd >= 0, "無法開啟 pane tty");
            let (mut samples, mut on) = (0usize, 0usize);
            while !flag.load(Ordering::SeqCst) {
                let mut t: libc::termios = unsafe { std::mem::zeroed() };
                // SAFETY: fd 有效，t 為有效的輸出緩衝區。
                if unsafe { libc::tcgetattr(fd, &mut t) } == 0 {
                    samples += 1;
                    if t.c_lflag & libc::ECHO != 0 {
                        on += 1;
                    }
                }
                std::thread::yield_now();
            }
            // SAFETY: 關閉本函式開啟的 fd。
            unsafe { libc::close(fd) };
            (samples, on)
        });
        Self { stop, handle }
    }

    /// 停止取樣，回傳（樣本數，ECHO 開啟的樣本數）。
    pub(super) fn finish(self) -> (usize, usize) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        self.handle.join().unwrap()
    }
}

/// AC-285-04／A.6：整段多回合工作階段中，pane tty 的 ECHO 不得開啟（底部區閒置、回合前後皆然）。
/// 取樣器在閒置底部區建立後開始，於 `/exit` 之前停止。
#[test]
fn req285_v2_echo_stays_off_across_twenty_turns() {
    let replies: Vec<_> = (0..ROUNDS).map(|i| text(&format!("ANS{i:02}"))).collect();
    let stub = Stub::start(replies);
    let Some(screen) = Screen::start(&stub, (120, 40), "") else { return };
    screen.wait_idle("");
    let tty = screen.tmux(&["display-message", "-p", "#{pane_tty}"]).trim().to_string();
    let sampler = EchoSampler::start(tty);
    for i in 0..ROUNDS {
        stub.release(i + 1);
        let token = format!("Q{i:02}X");
        screen.wait(&format!("第 {i} 回合完成列"), |_| done_rows(&screen) == i);
        screen.typed(&token);
        if i % 2 == 0 {
            screen.key("Enter");
        } else {
            screen.wait_input(&token);
            screen.key("Enter");
        }
        screen.wait(&format!("第 {i} 回合完成"), |_| done_rows(&screen) == i + 1);
    }
    screen.wait_idle("");
    let (samples, on) = sampler.finish();
    assert!(samples > 1000, "取樣數不足：{samples}");
    assert_eq!(on, 0, "{on}/{samples} 次取樣看到 ECHO 開啟（回合前後的回顯窗口）");
}
