//! D-214 測試用：在 PTY 上執行真正的 ommd，以模擬終端判定畫面與捲動紀錄。不依賴 tmux。
#![allow(dead_code)]

pub mod screen;
pub mod stub;

use crate::d217_support::{Sandbox, STEP};
use screen::Screen;
use std::ffi::CStr;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// 在 PTY 上執行的 ommd。Drop 時終止並回收。
pub struct Term {
    child: Child,
    master: File,
    screen: Arc<Mutex<Screen>>,
    raw: Arc<Mutex<Vec<u8>>>,
}

fn winsize((cols, rows): (u16, u16)) -> libc::winsize {
    libc::winsize { ws_row: rows, ws_col: cols, ws_xpixel: 0, ws_ypixel: 0 }
}

/// 開啟時就設 CLOEXEC：同時啟動的其他測試不會繼承，行程結束後讀取端才收得到 EIO（D-233）。
fn open_pty(size: (u16, u16)) -> (File, File) {
    // SAFETY: 各呼叫只作用於剛開啟的 fd，之後由 File 擁有。
    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(master >= 0 && libc::grantpt(master) == 0 && libc::unlockpt(master) == 0);
        let mut name = [0 as libc::c_char; 64];
        assert_eq!(libc::ptsname_r(master, name.as_mut_ptr(), name.len()), 0);
        let slave = libc::open(CStr::from_ptr(name.as_ptr()).as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0);
        assert_eq!(libc::ioctl(slave, libc::TIOCSWINSZ, &winsize(size)), 0);
        (File::from_raw_fd(master), File::from_raw_fd(slave))
    }
}

impl Term {
    /// 啟動互動模式並等到輸入列出現。
    pub fn start(sb: &Sandbox, port: u16, size: (u16, u16), args: &[&str]) -> Self {
        Self::spawn(sb.command(port, &[&["--interactive"], args].concat()), size)
    }

    pub fn spawn(mut cmd: Command, size: (u16, u16)) -> Self {
        let (master, slave) = open_pty(size);
        let screen = Arc::new(Mutex::new(Screen::new(size.0, size.1)));
        let raw = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, feed, sink) = (master.try_clone().unwrap(), screen.clone(), raw.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 65536];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
                feed.lock().unwrap().feed(&buf[..n]);
            }
        });
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let term = Self { child: cmd.spawn().unwrap(), master, screen, raw };
        term.wait("輸入列", |s| s.lines().iter().any(|l| l.starts_with('❯')));
        term
    }

    pub fn screen(&self) -> MutexGuard<'_, Screen> {
        self.screen.lock().unwrap()
    }

    pub fn raw(&self) -> Vec<u8> {
        self.raw.lock().unwrap().clone()
    }

    pub fn wait(&self, what: &str, ok: impl Fn(&Screen) -> bool) {
        let start = Instant::now();
        while !ok(&self.screen()) {
            assert!(start.elapsed() < STEP, "等不到{what}；畫面：\n{}", self.screen().lines().join("\n"));
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// 等第 `n` 個回合正常完成，且底部區回到閒置。
    pub fn wait_done(&self, n: usize) {
        self.wait(&format!("第 {n} 個回合完成"), |s| {
            s.all().iter().filter(|l| l.contains(" · done ")).count() >= n && idle(s)
        });
    }

    pub fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 改變終端大小；模擬的終端同時重新折行。
    pub fn resize(&mut self, size: (u16, u16)) {
        let mut screen = self.screen.lock().unwrap();
        // SAFETY: ioctl 只讀取 winsize。
        assert_eq!(unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ, &winsize(size)) }, 0);
        screen.resize(size.0, size.1);
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// 行程累計的 CPU 時間。
    pub fn cpu(&self) -> Duration {
        let stat = std::fs::read_to_string(format!("/proc/{}/stat", self.child.id())).unwrap();
        let fields: Vec<&str> = stat[stat.rfind(')').unwrap() + 2..].split(' ').collect();
        let ticks: u64 = fields[11].parse::<u64>().unwrap() + fields[12].parse::<u64>().unwrap();
        // SAFETY: 只讀取系統設定。
        Duration::from_millis(ticks * 1000 / unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as u64)
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 進度列是空的：上分隔線的上一列沒有字。
pub fn idle(screen: &Screen) -> bool {
    let lines = screen.lines();
    lines.iter().position(|l| is_divider(l)).is_some_and(|i| i > 0 && lines[i - 1].is_empty())
}

pub fn is_divider(line: &str) -> bool {
    line.chars().count() >= 10 && line.chars().all(|c| c == '─')
}

pub fn is_mode_row(line: &str) -> bool {
    line.contains("(shift+tab")
}

/// 去掉所有空白，折行位置不影響比對。
pub fn flat(lines: &[String]) -> String {
    lines.concat().split_whitespace().collect()
}

/// 第 `n` 個回合（1 起算）從使用者訊息之後到完成列之前的各列，含樣式。
pub fn reply_rows(screen: &Screen, n: usize) -> Vec<String> {
    let (plain, styled) = (screen.all(), screen.styled());
    let done: Vec<usize> = (0..plain.len()).filter(|i| plain[*i].contains(" · done ")).collect();
    let end = done[n - 1];
    let start = (0..end).rev().find(|i| plain[*i].starts_with("❯ ")).expect("使用者訊息");
    styled[start + 1..end].to_vec()
}
