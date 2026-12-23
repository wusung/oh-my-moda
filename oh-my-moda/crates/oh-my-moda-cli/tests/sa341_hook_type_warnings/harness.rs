//! SA-341 測試環境：隔離 HOME 與專案、127.0.0.1 模型 stub、假金鑰；可用 `-p` 或 pty 執行。
//!
//! 模型第一次回覆呼叫 Bash 建立標記檔，之後第 n 個請求回覆 `reply-<n>`。

use serde_json::{Value, json};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(20);

pub struct Env {
    root: tempfile::TempDir,
    port: u16,
}

pub struct Run {
    /// Bash 是否執行。
    pub ran: bool,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// stderr 中與 hook 類型有關的警告行。
    pub fn warnings(&self) -> Vec<&str> {
        self.stderr.lines().filter(|l| l.contains("not supported by ommd") || l.contains("Unknown hook type")).collect()
    }
}

impl Env {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["home/.claude", "work/.claude", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let port = serve(root.path().join("marker"));
        Self { root, port }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join(rel)
    }

    /// 寫入設定檔並回傳絕對路徑的字串。
    pub fn put(&self, rel: &str, settings: &Value) -> String {
        let path = self.path(rel);
        std::fs::write(&path, settings.to_string()).unwrap();
        path.to_str().unwrap().to_string()
    }

    pub fn user(&self, settings: &Value) -> String {
        self.put("home/.claude/settings.json", settings)
    }

    pub fn project(&self, settings: &Value) -> String {
        self.put("work/.claude/settings.json", settings)
    }

    pub fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        let home = self.path("home");
        cmd.current_dir(self.path("work"))
            .env("HOME", &home)
            .env("OMMD_SESSIONS_DIR", home.join("sessions"))
            .env("OMMD_MEMORY_DIR", home.join("memory"))
            .env("OMMD_INTERRUPT_DIR", home.join("interrupts"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "mock")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null());
        for name in ["OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMMD_MANAGED_SETTINGS_FILE", "OMMD_SETTING_SOURCES"] {
            cmd.env_remove(name);
        }
        cmd
    }

    /// `ommd -p go <args>`。
    pub fn print(&self, args: &[&str]) -> Run {
        self.print_with(self.command(), args)
    }

    pub fn print_with(&self, mut cmd: Command, args: &[&str]) -> Run {
        let out = cmd.args(["-p", "go"]).args(args).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(out.status.success(), "{stderr}");
        Run { ran: self.path("marker").exists(), stdout: String::from_utf8_lossy(&out.stdout).into_owned(), stderr }
    }

    /// 在 pty 執行互動模式，依序送出訊息並等到對應的字串出現，回傳所有輸出。
    pub fn interactive(&self, args: &[&str], turns: &[(&str, &str)]) -> String {
        self.interactive_with(self.command(), args, turns)
    }

    pub fn interactive_with(&self, mut cmd: Command, args: &[&str], turns: &[(&str, &str)]) -> String {
        let (mut master, slave) = open_pty();
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.args(args).env("OMMD_TRUST_WORKSPACE", "1").stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut child = cmd.spawn().unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let screen = || String::from_utf8_lossy(&out.lock().unwrap()).into_owned();
        let wait = |from: usize, what: &str| {
            let start = Instant::now();
            while !screen().get(from..).is_some_and(|s| s.contains(what)) {
                if start.elapsed() > DEADLINE {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            true
        };
        let mut seen = wait(0, "❯ ");
        for (input, needle) in turns {
            let from = screen().len();
            master.write_all(format!("{input}\n").as_bytes()).unwrap();
            seen &= wait(from, needle);
        }
        let _ = child.kill();
        let _ = child.wait();
        assert!(seen, "等不到預期的畫面：{}", screen());
        screen()
    }
}

fn open_pty() -> (File, File) {
    let (mut master, mut slave) = (0, 0);
    let null = std::ptr::null_mut::<libc::c_void>();
    // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
    unsafe {
        assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
        libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
        (File::from_raw_fd(master), File::from_raw_fd(slave))
    }
}

fn serve(marker: PathBuf) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut count = 0;
        for mut stream in listener.incoming().flatten() {
            if !read_post(&mut stream) {
                let _ = stream.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                continue;
            }
            count += 1;
            let body = reply(count, &marker);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    port
}

fn reply(n: usize, marker: &Path) -> String {
    let (content, stop) = if n == 1 {
        let input = json!({"command": format!("touch {}", marker.display())});
        (json!([{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": input}]), "tool_use")
    } else {
        (json!([{"type": "text", "text": format!("reply-{n}")}]), "end_turn")
    };
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string()
}

/// 讀完一個請求，回傳是否為 POST。
fn read_post(stream: &mut TcpStream) -> bool {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let Some(n) = stream.read(&mut tmp).ok().filter(|&n| n > 0) else { return false };
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post");
        }
    }
}
