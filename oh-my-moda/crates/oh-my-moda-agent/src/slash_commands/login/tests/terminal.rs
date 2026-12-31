//! D-258：終端機上的 `/login`。在寫出提示的當下檢查回顯，不靠時間差。

use super::*;
use std::fs::File;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

const KEY: &str = "FAKE-D258-KEY";

/// 訊號處置為整個行程共用，測試須逐一執行。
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

fn echo_on(fd: RawFd) -> bool {
    // SAFETY: termios 以零初始化後由 tcgetattr 填入。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(fd, &mut t), 0);
        t.c_lflag & libc::ECHO != 0
    }
}

/// 每次寫出文字時檢查回顯。
struct Screen {
    fd: RawFd,
    text: Vec<u8>,
}

impl Write for Screen {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        assert!(!echo_on(self.fd), "回顯仍開啟時印出：{}", String::from_utf8_lossy(buf));
        self.text.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// 以 `input` 執行 `/login`；回傳 (結果, 儲存的金鑰, 畫面)。返回後回顯須已還原。
fn login(arg: Option<&str>, input: &str) -> (Outcome, Option<String>, String) {
    let _serial = serial();
    let (mut master, slave) = open_pty();
    let fd = slave.as_raw_fd();
    let mut out = Screen { fd, text: Vec::new() };
    let mut saved = None;
    // 回顯關閉之後才送出，與使用者看到提示後貼上相同。
    let open = || {
        let prompt = SecretPrompt::open_on(fd, Duration::from_secs(30))?;
        master.write_all(input.as_bytes())?;
        Ok(prompt)
    };
    let msg = run_hidden(arg, open, &mut out, |c| {
        saved = Some(c.value);
        Ok(())
    });
    assert!(echo_on(fd), "結束後回顯未還原");
    (msg, saved, String::from_utf8(out.text).unwrap())
}

fn done(msg: Outcome) -> String {
    match msg {
        Outcome::Done(text) => text,
        Outcome::ChatGpt => panic!("期待 Done，得 ChatGpt"),
    }
}

#[test]
fn echo_is_off_when_each_prompt_is_written() {
    for (arg, input) in [(Some("moda"), format!("{KEY}\n")), (None, format!("1\n{KEY}\n"))] {
        let (msg, saved, out) = login(arg, &input);
        assert_eq!(saved.as_deref(), Some(KEY), "{msg:?}");
        assert!(out.contains("貼上 moda 的 API 金鑰") && !out.contains(KEY), "{out}");
        assert_eq!(out.contains("選擇提供者 [1]: moda\n"), arg.is_none(), "{out}");
        assert!(!matches!(msg, Outcome::ChatGpt), "{msg:?}");
    }
}

/// 無效的選擇可能就是金鑰，不得出現在畫面或訊息。
#[test]
fn an_invalid_choice_is_not_shown() {
    let (msg, saved, out) = login(None, &format!("{KEY}\n"));
    assert!(saved.is_none());
    let text = done(msg);
    assert!(text.starts_with("登入取消：無效的提供者選擇"), "{text}");
    assert!(!text.contains(KEY) && !out.contains(KEY), "{out}{text}");
}

/// 無法關閉回顯：不印提示、不讀取、不儲存，並說明替代做法。
#[test]
fn nothing_is_read_when_echo_cannot_be_turned_off() {
    for arg in [Some("moda"), None] {
        let mut out = Vec::new();
        let msg = run_hidden(arg, || Err(io::Error::other("injected")), &mut out, |_| panic!("不得儲存"));
        assert!(out.is_empty());
        let text = done(msg);
        assert!(text.contains("無法關閉終端回顯") && text.contains("ommd auth login"), "{text}");
    }
}

/// 儲存失敗也算沒有成功：剩下的輸入要丟棄。
#[test]
fn a_failed_save_discards_the_rest() {
    let _serial = serial();
    let (mut master, slave) = open_pty();
    let fd = slave.as_raw_fd();
    let open = || {
        let prompt = SecretPrompt::open_on(fd, Duration::from_secs(30))?;
        master.write_all(format!("{KEY}\n{KEY}\n").as_bytes())?;
        Ok(prompt)
    };
    let msg = run_hidden(Some("moda"), open, &mut io::sink(), |_| anyhow::bail!("disk full"));
    let text = done(msg);
    assert!(text.contains("登入失敗"), "{text}");
    let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
    // SAFETY: pfd 在呼叫期間有效，數量為 1。
    assert_eq!(unsafe { libc::poll(&mut pfd, 1, 0) }, 0, "剩下的輸入應已丟棄");
}
