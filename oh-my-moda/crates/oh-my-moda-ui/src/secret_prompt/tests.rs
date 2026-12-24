//! 以行程內 PTY 驗證；一般的詢問流程由 `/login`、`auth login` 的測試涵蓋。

use super::*;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::sync::{Mutex, MutexGuard, PoisonError};

const LONG: Duration = Duration::from_secs(30);

/// 訊號處置與旗標為整個行程共用，測試須逐一執行。
fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn open_pty() -> (File, File) {
    let (mut master, mut slave) = (-1, -1);
    // SAFETY: openpty 成功後兩個 fd 立即交由 File 擁有。
    unsafe {
        let null = std::ptr::null_mut();
        assert_eq!(libc::openpty(&mut master, &mut slave, null, std::ptr::null_mut(), std::ptr::null_mut()), 0);
        (File::from_raw_fd(master), File::from_raw_fd(slave))
    }
}

fn flags(fd: RawFd) -> libc::tcflag_t {
    // SAFETY: termios 以零初始化後由 tcgetattr 填入。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(fd, &mut t), 0);
        t.c_lflag & (libc::ECHO | libc::ICANON | libc::ISIG)
    }
}

fn readable(fd: RawFd) -> bool {
    let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
    // SAFETY: pfd 在呼叫期間有效，數量為 1。
    unsafe { libc::poll(&mut pfd, 1, 0) > 0 }
}

fn ask(prompt: &mut SecretPrompt) -> Answer {
    prompt.ask(&mut io::sink(), "")
}

fn line(text: &str) -> Answer {
    Answer::Line(text.to_string())
}

/// `tcsetattr` 失敗，或回報成功但回顯仍開啟，都拿不到 `SecretPrompt`；輸入原封不動。
#[test]
fn open_fails_unless_echo_is_really_off() {
    let _serial = serial();
    let (mut master, mut slave) = open_pty();
    let fd = slave.as_raw_fd();
    let before = flags(fd);
    master.write_all(b"typed\n").unwrap();
    let cases: [imp::Apply; 2] = [|_, _| Err(io::Error::other("injected")), |_, _| Ok(())];
    for apply in cases {
        assert!(SecretPrompt::start(fd, LONG, apply).is_err());
        assert_eq!(flags(fd), before);
    }
    let mut buf = [0u8; 16];
    let n = slave.read(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"typed\n");
}

#[test]
fn open_fails_when_not_a_terminal() {
    let _serial = serial();
    let file = File::open("/dev/null").unwrap();
    assert!(SecretPrompt::open_on(file.as_raw_fd(), LONG).is_err());
}

/// 開啟前到達的輸入照樣採用；同一次讀到的多行依序回答各個詢問；接受後的內容留給後續讀取者。
#[test]
fn early_input_answers_in_order_and_the_rest_is_kept() {
    let _serial = serial();
    let (mut master, mut slave) = open_pty();
    let fd = slave.as_raw_fd();
    let before = flags(fd);
    master.write_all(b"1\nkey\nnext\n").unwrap();
    let mut prompt = SecretPrompt::open_on(fd, LONG).unwrap();
    assert_eq!(ask(&mut prompt), line("1"));
    assert_eq!(ask(&mut prompt), line("key"));
    prompt.accept();
    drop(prompt);
    assert_eq!(flags(fd), before);
    let mut buf = [0u8; 16];
    let n = slave.read(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"next\n");
}

/// 沒有接受就結束：連還沒按 Enter 的內容也丟棄。
#[test]
fn dropping_discards_everything_unread() {
    let _serial = serial();
    let (mut master, slave) = open_pty();
    let fd = slave.as_raw_fd();
    let before = flags(fd);
    let mut prompt = SecretPrompt::open_on(fd, LONG).unwrap();
    master.write_all(b"9\nkey\npart").unwrap();
    assert_eq!(ask(&mut prompt), line("9"));
    drop(prompt);
    assert_eq!(flags(fd), before);
    master.write_all(b"\n").unwrap();
    let mut buf = [0u8; 16];
    let n = (&slave).read(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"\n", "只應剩下結束之後才送出的內容");
}

/// 貼上的標記不屬於內容；接受時連同金鑰之後才到的結尾標記一起移除。
#[test]
fn paste_marks_are_removed() {
    let _serial = serial();
    for (input, rest) in [("\x1b[200~key\x1b[201~\n", false), ("\x1b[200~key\n\x1b[201~", false), ("key\nnext\n", true)] {
        let (mut master, slave) = open_pty();
        let fd = slave.as_raw_fd();
        let mut prompt = SecretPrompt::open_on(fd, LONG).unwrap();
        master.write_all(input.as_bytes()).unwrap();
        assert_eq!(ask(&mut prompt), line("key"), "{input:?}");
        prompt.accept();
        master.write_all(if rest { b"" } else { b"\n" }).unwrap();
        let mut buf = [0u8; 16];
        let n = (&slave).read(&mut buf).unwrap();
        assert_eq!(&buf[..n], if rest { &b"next\n"[..] } else { b"\n" }, "{input:?}");
    }
}

#[test]
fn unreadable_and_closed_input_are_not_lines() {
    let _serial = serial();
    let (mut master, slave) = open_pty();
    let mut prompt = SecretPrompt::open_on(slave.as_raw_fd(), LONG).unwrap();
    master.write_all(b"\xff\xfe\n\x04").unwrap();
    assert_eq!(ask(&mut prompt), Answer::Unreadable);
    assert_eq!(ask(&mut prompt), Answer::Closed);
}
