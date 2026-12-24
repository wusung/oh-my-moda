//! 在 PTY 上執行 `ommd`，並由測試端檢查終端設定、送出輸入、暫停輸出。

use crate::pty::{self, PtyChild};
use crate::support::{Sandbox, Stub};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use std::time::{Duration, Instant};

pub const KEY: &str = "FAKE-D258-KEY-0123456789";
pub const LIST: &str = "選擇提供者 [1]: ";
pub const KEY_PROMPT: &str = "Enter 送出";
/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const LIMIT: Duration = Duration::from_secs(30);

pub struct Term {
    pub child: PtyChild,
    master: File,
    /// 父行程保留從端，子行程結束後仍可檢查設定與剩下的輸入。
    slave: File,
    original: libc::termios,
    out: Vec<u8>,
    pub sandbox: Sandbox,
}

impl Term {
    pub fn start(args: &[&str], size: Option<(u16, u16)>) -> Self {
        Self::launch(args, size, false)
    }

    /// 啟動前就暫停終端輸出（同 Ctrl+S）：行程停在第一次寫入，不會往下執行。
    pub fn start_with_output_stopped(args: &[&str]) -> Self {
        Self::launch(args, None, true)
    }

    fn launch(args: &[&str], size: Option<(u16, u16)>, stopped: bool) -> Self {
        let sandbox = Sandbox::ommd_endpoint();
        let mut cmd: Command = sandbox.command(args);
        cmd.env("TERM", "xterm-256color").env("NO_COLOR", "1");
        let (master, slave) = pty::open(size);
        pty::set_nonblocking(&master);
        let original = termios(&slave);
        if stopped {
            flow(&slave, libc::TCOOFF);
        }
        let child = pty::spawn(cmd, &slave);
        Self { child, master, slave, original, out: Vec::new(), sandbox }
    }

    pub fn resume_output(&self) {
        flow(&self.slave, libc::TCOON);
    }

    pub fn send(&mut self, text: &str) {
        self.master.write_all(text.as_bytes()).unwrap();
    }

    pub fn text(&mut self) -> String {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = self.master.read(&mut buf) {
            self.out.extend_from_slice(&buf[..n]);
        }
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    #[track_caller]
    pub fn until(&mut self, what: &str, mut done: impl FnMut(&mut Self) -> bool) {
        let deadline = Instant::now() + LIMIT;
        while !done(self) {
            let ok = Instant::now() < deadline;
            assert!(ok, "等不到 {what}（echo={}）；畫面：\n{}", self.echo(), masked(&self.text()));
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// 等 `needle` 出現在 `from` 之後的輸出（D-234：不比對先前殘留的文字）。
    #[track_caller]
    pub fn wait_after(&mut self, from: usize, needle: &str) {
        self.until(needle, |t| t.text().get(from..).is_some_and(|new| new.contains(needle)));
    }

    /// 送出內容後等 `needle` 在新輸出出現，回傳新輸出。
    #[track_caller]
    pub fn send_and_wait(&mut self, text: &str, needle: &str) -> String {
        let from = self.text().len();
        self.send(text);
        self.wait_after(from, needle);
        self.text()[from..].to_string()
    }

    pub fn echo(&self) -> bool {
        termios(&self.slave).c_lflag & libc::ECHO != 0
    }

    #[track_caller]
    pub fn assert_restored(&self) {
        let now = termios(&self.slave);
        let flags = libc::ECHO | libc::ICANON | libc::ISIG;
        assert_eq!(now.c_lflag & flags, self.original.c_lflag & flags, "終端設定未還原");
    }

    /// 等行程結束：正常結束為結束碼，被訊號終止為 128＋訊號（同 shell）。
    #[track_caller]
    pub fn exit(&mut self) -> i32 {
        let mut status = None;
        self.until("行程結束", |t| {
            t.text();
            status = t.child.try_wait().unwrap();
            status.is_some()
        });
        let status = status.unwrap();
        status.code().unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
    }

    /// 終端裡還沒被讀走的輸入（含沒有 Enter 的部分），即 shell 接著會讀到的內容。
    pub fn left_for_shell(&self) -> String {
        let mut raw = termios(&self.slave);
        raw.c_lflag &= !libc::ICANON;
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 2;
        // SAFETY: 從端在 self 存活期間有效，raw 由 tcgetattr 填入後修改。
        assert_eq!(unsafe { libc::tcsetattr(self.slave.as_raw_fd(), libc::TCSANOW, &raw) }, 0);
        let mut left = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = (&self.slave).read(&mut buf) {
            left.extend_from_slice(&buf[..n]);
        }
        String::from_utf8_lossy(&left).into_owned()
    }

    pub fn saved(&self, file: &str) -> Option<serde_json::Value> {
        let text = std::fs::read_to_string(self.sandbox.path("home/.ommd").join(file)).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// `auth login`、`/login` 儲存的金鑰。
    pub fn saved_key(&self) -> Option<String> {
        self.saved(".credentials.json")?["credentials"][0]["value"].as_str().map(str::to_string)
    }

    pub fn stub(&self) -> &Stub {
        &self.sandbox.stub
    }

    #[track_caller]
    pub fn assert_key_not_shown(&mut self) {
        let text = self.text();
        assert!(!text.contains(KEY), "金鑰出現在畫面：\n{}", masked(&text));
    }

    #[track_caller]
    pub fn assert_key_not_sent(&self) {
        assert!(self.stub().requests().iter().all(|r| !r.contains(KEY)), "金鑰送往模型端點");
    }
}

fn masked(text: &str) -> String {
    text.replace(KEY, "<KEY>")
}

fn termios(file: &File) -> libc::termios {
    // SAFETY: termios 以零初始化後由 tcgetattr 填入。
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(file.as_raw_fd(), &mut t), 0, "tcgetattr failed");
        t
    }
}

fn flow(file: &File, action: libc::c_int) {
    // SAFETY: fd 在 `file` 存活期間有效。
    assert_eq!(unsafe { libc::tcflow(file.as_raw_fd(), action) }, 0, "tcflow failed");
}
