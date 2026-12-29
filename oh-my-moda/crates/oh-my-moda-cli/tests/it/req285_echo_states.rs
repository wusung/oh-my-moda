//! REQ-285 A.6 必要測試（SA-303 續做）：結束後的終端設定、選單輸入、縮到極小時的輸入。
#![cfg(unix)]

use super::d198_support::{last_user, text, Screen, Stub};
use super::req285_turn_end_echo::EchoSampler;

const PICKER: &str = "Enter number (empty to cancel):";

/// pane 的 tty 目前的 termios。
fn termios(screen: &Screen) -> libc::termios {
    let tty = screen.tmux(&["display-message", "-p", "#{pane_tty}"]).trim().to_string();
    let path = std::ffi::CString::new(tty).unwrap();
    // SAFETY: 只讀取 termios，fd 於回傳前關閉。
    unsafe {
        let fd = libc::open(path.as_ptr(), libc::O_RDONLY | libc::O_NOCTTY | libc::O_NONBLOCK);
        assert!(fd >= 0, "無法開啟 pane tty");
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(fd, &mut t), 0);
        libc::close(fd);
        t
    }
}

fn pane_tty(screen: &Screen) -> String {
    screen.tmux(&["display-message", "-p", "#{pane_tty}"]).trim().to_string()
}

/// 跑過一個回合後離開（`/exit` 或兩次 Ctrl+D）：pty 的 ECHO、ICANON、ISIG、ICRNL 與啟動時相同（皆開啟）。
fn exit_restores_terminal(leave: &[&str]) {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, (100, 30), "") else { return };
    screen.go(&stub);
    stub.release(1);
    screen.wait_idle("");
    for key in leave {
        screen.key(key);
    }
    screen.wait("回到 shell", |r| r.iter().any(|l| l == "EXITED"));
    let t = termios(&screen);
    let (l, i) = (t.c_lflag, t.c_iflag);
    assert!(l & libc::ECHO != 0, "離開後 ECHO 應開啟（{leave:?}）");
    assert!(l & libc::ICANON != 0, "離開後 ICANON 應開啟（{leave:?}）");
    assert!(l & libc::ISIG != 0, "離開後 ISIG 應開啟（{leave:?}）");
    assert!(i & libc::ICRNL != 0, "離開後 ICRNL 應開啟（{leave:?}）");
}

#[test]
fn req285_exit_command_restores_terminal() {
    exit_restores_terminal(&["/exit", "Enter"]);
}

#[test]
fn req285_ctrl_d_restores_terminal() {
    exit_restores_terminal(&["C-d", "C-d"]);
}

/// `/resume` 選單：輸入看得到、Backspace 有效、空白送出即取消；取樣器須量到 ECHO 開啟（對照組）。
fn picker_input_is_visible(queued: bool) {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, (100, 30), "") else { return };
    screen.go(&stub); // 建立一個已存的會話
    let sampler = EchoSampler::start(pane_tty(&screen));
    if queued {
        screen.enqueue("/resume", &["❯ /resume"]);
        stub.release(1);
    } else {
        stub.release(1);
        screen.wait_idle("");
        screen.typed("/resume");
        screen.key("Enter");
    }
    screen.wait("選單提示", |r| r.iter().any(|l| l.contains(PICKER)));
    screen.typed("9");
    screen.wait("輸入可見", |r| r.iter().any(|l| l.ends_with(&format!("{PICKER} 9"))));
    screen.key("BSpace");
    screen.wait("Backspace 生效", |r| r.iter().any(|l| l.ends_with(PICKER)) && !r.iter().any(|l| l.contains(": 9")));
    screen.key("Enter");
    screen.wait_idle("");
    let (samples, on) = sampler.finish();
    assert!(on > 0, "選單期間取樣器應量到 ECHO 開啟（{samples} 次取樣）");
}

#[test]
fn req285_picker_idle_command_input_visible() {
    picker_input_is_visible(false);
}

#[test]
fn req285_picker_queued_command_input_visible() {
    picker_input_is_visible(true);
}

/// 閒置時縮到 80x9（逐行輸入）：輸入看得到，送出的內容正確。
#[test]
fn req285_small_terminal_idle_input_visible_and_sent() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, (100, 30), "") else { return };
    screen.wait_idle("");
    screen.resize(80, 9);
    screen.wait("逐行輸入", |r| r.len() == 9 && !r.iter().any(|l| l.contains("shift+tab")));
    screen.typed("abc");
    screen.wait("輸入可見", |r| r.iter().any(|l| l.ends_with("abc")));
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["abc"]);
}
