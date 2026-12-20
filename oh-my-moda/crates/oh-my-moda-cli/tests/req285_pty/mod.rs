//! REQ-285 PTY 測試共用：pty 會話、127.0.0.1 假 Messages 端點、簡易終端畫面重建。
//! 由各 `req285_*.rs` 以 `mod req285_pty;` 引用。HOME／sessions 用暫存目錄，金鑰隨機。
#![allow(dead_code)]

use std::ffi::CString;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tempfile::TempDir;

pub const BIN: &str = env!("CARGO_BIN_EXE_ommd");
pub const DEADLINE: Duration = Duration::from_secs(30);
pub const ANSWER: &str = "MOCK_ANSWER_285";
pub const WAIT: Duration = Duration::from_secs(15);

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// 假 Anthropic Messages 端點：每次 POST 記下 body（字串），`delay` 後回 `ANSWER`。
pub fn start_mock(delay: Duration) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let shared = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let bodies = shared.clone();
            std::thread::spawn(move || serve(&mut stream, &bodies, delay));
        }
    });
    (format!("http://127.0.0.1:{port}"), bodies)
}

fn serve(stream: &mut std::net::TcpStream, bodies: &Mutex<Vec<String>>, delay: Duration) {
    use std::io::{Read, Write};
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => return,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        let Some(pos) = find_subslice(&buf, b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
        let len: usize = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            break pos;
        }
    };
    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let is_messages = head.starts_with("POST") && head.lines().next().unwrap_or("").contains("/v1/messages");
    let (status, body) = if is_messages {
        bodies.lock().unwrap().push(String::from_utf8_lossy(&buf[header_end + 4..]).into_owned());
        std::thread::sleep(delay);
        (
            "200 OK",
            format!(
                r#"{{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{{"type":"text","text":"{ANSWER}"}}],"stop_reason":"end_turn","usage":{{"input_tokens":1,"output_tokens":1}}}}"#
            ),
        )
    } else {
        ("404 Not Found", r#"{"error":"not found"}"#.to_string())
    };
    let resp = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

/// 隨機測試金鑰（每次不同，不含真實憑證）。
pub fn random_key() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("test-key-{}-{nanos:x}", std::process::id())
}

/// 子程序結束方式。
#[derive(Debug, PartialEq, Eq)]
pub enum Exit {
    Code(i32),
    Signal(i32),
}

/// 跑 `ommd <args>` 的 pty 會話；父程序保留 slave fd 以便結束後檢查 termios。
pub struct PtySession {
    pub master: i32,
    pub slave: i32,
    pub pid: libc::pid_t,
    pub out: Vec<u8>,
    _home: TempDir,
    _sessions: TempDir,
}

impl PtySession {
    pub fn spawn(tag: &str, args: &[&str], base_url: Option<&str>, extra_env: &[(&str, &str)]) -> Self {
        let home = tempfile::Builder::new().prefix(&format!("ommd-req285-{tag}-home-")).tempdir().unwrap();
        let sessions = tempfile::Builder::new().prefix(&format!("ommd-req285-{tag}-sess-")).tempdir().unwrap();
        let mut envs: Vec<(String, String)> = vec![
            ("HOME".into(), home.path().to_string_lossy().into_owned()),
            ("OMMD_SESSIONS_DIR".into(), sessions.path().to_string_lossy().into_owned()),
            ("OMD_SESSIONS_DIR".into(), sessions.path().to_string_lossy().into_owned()),
            ("OMMD_AUTH_TOKEN".into(), random_key()),
            // D-064：不再有隱含預設模型，測試明確指定。
            ("OMMD_MODEL".into(), "moda".into()),
            ("NO_COLOR".into(), "1".into()),
            ("LC_ALL".into(), "C.UTF-8".into()),
        ];
        if let Some(url) = base_url {
            envs.push(("OMMD_BASE_URL".into(), url.to_string()));
        }
        if let Ok(path) = std::env::var("PATH") {
            envs.push(("PATH".into(), path));
        }
        for (k, v) in extra_env {
            envs.push(((*k).to_string(), (*v).to_string()));
        }
        // SAFETY: 標準 posix_openpt／fork／execve 流程；子程序只呼叫 async-signal-safe 函式後 exec。
        unsafe {
            // O_CLOEXEC：並行測試 fork 的子程序不繼承別的測試的 pty（dup2 到 0/1/2 會清掉旗標）。
            let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
            assert!(master >= 0, "posix_openpt failed");
            assert_eq!(libc::grantpt(master), 0);
            assert_eq!(libc::unlockpt(master), 0);
            // ptsname_r：ptsname 回傳共用靜態緩衝區，並行測試會讀到別的測試的 slave 名稱，
            // 子程序因此接到別人的 pty（本測試無輸出、對方多一個 ommd）。
            let mut name = [0 as libc::c_char; 128];
            assert_eq!(libc::ptsname_r(master, name.as_mut_ptr(), name.len()), 0, "ptsname_r failed");
            let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
            assert!(slave >= 0, "open pty slave failed");
            let cbin = CString::new(BIN).unwrap();
            let argv: Vec<CString> = std::iter::once(cbin.clone()).chain(args.iter().map(|a| CString::new(*a).unwrap())).collect();
            let mut argv_ptrs: Vec<*const libc::c_char> = argv.iter().map(|c| c.as_ptr()).collect();
            argv_ptrs.push(std::ptr::null());
            let env_c: Vec<CString> = envs.iter().map(|(k, v)| CString::new(format!("{k}={v}")).unwrap()).collect();
            let mut env_ptrs: Vec<*const libc::c_char> = env_c.iter().map(|c| c.as_ptr()).collect();
            env_ptrs.push(std::ptr::null());
            let pid = libc::fork();
            assert!(pid >= 0, "fork failed");
            if pid == 0 {
                libc::setsid();
                libc::dup2(slave, 0);
                libc::dup2(slave, 1);
                libc::dup2(slave, 2);
                libc::ioctl(0, libc::TIOCSCTTY, 0);
                libc::close(slave);
                libc::close(master);
                libc::execve(argv_ptrs[0], argv_ptrs.as_ptr(), env_ptrs.as_ptr());
                libc::_exit(127);
            }
            let flags = libc::fcntl(master, libc::F_GETFL);
            libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
            PtySession { master, slave, pid, out: Vec::new(), _home: home, _sessions: sessions }
        }
    }

    pub fn drain(&mut self) {
        if self.master < 0 {
            return;
        }
        let mut buf = [0u8; 4096];
        loop {
            // SAFETY: 非阻塞讀 master。
            let n = unsafe { libc::read(self.master, buf.as_mut_ptr() as *mut _, buf.len()) };
            if n <= 0 {
                break;
            }
            self.out.extend_from_slice(&buf[..n as usize]);
        }
    }

    /// 輸出文字（去掉 `\r`）。
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    /// 輸出中 `needle` 出現至少 `count` 次，或逾時回 false。
    pub fn wait_count(&mut self, needle: &str, count: usize, timeout: Duration) -> bool {
        let start = Instant::now();
        loop {
            self.drain();
            if self.text().matches(needle).count() >= count {
                return true;
            }
            if start.elapsed() > timeout {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn wait_for(&mut self, needle: &str, timeout: Duration) -> bool {
        self.wait_count(needle, 1, timeout)
    }

    /// 等第一個輸入提示（行編輯器在第一次讀取時開 bracketed paste）。
    pub fn wait_prompt(&mut self) {
        assert!(self.wait_for("\x1b[?2004h", WAIT), "prompt never appeared; output: {:?}", self.text());
    }

    pub fn write_all(&mut self, bytes: &[u8]) {
        let mut written = 0usize;
        while written < bytes.len() {
            // SAFETY: 寫入 master。
            let n = unsafe { libc::write(self.master, bytes[written..].as_ptr() as *const _, bytes.len() - written) };
            if n > 0 {
                written += n as usize;
            } else {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    pub fn alive(&self) -> bool {
        let mut status = 0;
        // SAFETY: WNOHANG 查詢自己的子程序。
        unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) == 0 }
    }

    /// 讀到子程序結束；回傳結束方式與全部輸出（原始位元組）。
    pub fn finish(&mut self) -> (Exit, Vec<u8>) {
        let start = Instant::now();
        loop {
            self.drain();
            let mut status: libc::c_int = 0;
            // SAFETY: WNOHANG 查詢自己的子程序。
            let w = unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) };
            if w == self.pid {
                self.drain();
                let exit = if libc::WIFEXITED(status) {
                    Exit::Code(libc::WEXITSTATUS(status))
                } else {
                    Exit::Signal(libc::WTERMSIG(status))
                };
                return (exit, self.out.clone());
            }
            if start.elapsed() > DEADLINE {
                // SAFETY: 逾時強制結束子程序。
                unsafe {
                    libc::kill(self.pid, libc::SIGKILL);
                    libc::waitpid(self.pid, &mut status, 0);
                }
                panic!("ommd did not exit within {DEADLINE:?}; output: {:?}", self.text());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// slave 目前的 (ICANON, ECHO)；tcgetattr 失敗回 None。
    pub fn slave_flags(&self) -> Option<(bool, bool)> {
        let mut t: libc::termios = unsafe { std::mem::zeroed() };
        // SAFETY: 查詢父程序持有的 slave fd。
        if unsafe { libc::tcgetattr(self.slave, &mut t) } != 0 {
            return None;
        }
        Some((t.c_lflag & libc::ICANON != 0, t.c_lflag & libc::ECHO != 0))
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        // SAFETY: 收尾：子程序若還在就結束它，關閉 fd。
        unsafe {
            if self.alive() {
                libc::kill(self.pid, libc::SIGKILL);
                let mut status = 0;
                libc::waitpid(self.pid, &mut status, 0);
            }
            if self.master >= 0 {
                libc::close(self.master);
            }
            libc::close(self.slave);
        }
    }
}

/// 等 `bodies` 至少有 `n` 筆，或逾時回 false。
pub fn wait_bodies(bodies: &Mutex<Vec<String>>, n: usize, timeout: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() <= timeout {
        if bodies.lock().unwrap().len() >= n {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn wide(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x115f | 0x2e80..=0x303e | 0x3041..=0x33ff | 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xac00..=0xd7a3 | 0xf900..=0xfaff | 0xff00..=0xff60)
}

/// 以極簡終端模型重建最終畫面（無換行寬度限制）：處理可列印字元（CJK 佔 2 欄）、
/// `\r`、`\n`、`\x08`、`ESC[K`、`ESC 7`／`ESC 8`；其餘控制序列略過。回傳每列（去尾空白）。
pub fn screen(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut rows: Vec<Vec<char>> = vec![Vec::new()];
    let (mut r, mut c) = (0usize, 0usize);
    let mut saved = (0usize, 0usize);
    let mut it = text.chars().peekable();
    while let Some(ch) = it.next() {
        match ch {
            '\r' => c = 0,
            '\n' => {
                r += 1;
                if rows.len() <= r {
                    rows.push(Vec::new());
                }
            }
            '\x08' => c = c.saturating_sub(1),
            '\x1b' => match it.next() {
                Some('7') => saved = (r, c),
                Some('8') => (r, c) = saved,
                Some('[') => {
                    let mut fin = ' ';
                    for x in it.by_ref() {
                        if ('\x40'..='\x7e').contains(&x) {
                            fin = x;
                            break;
                        }
                    }
                    if fin == 'K' {
                        rows[r].truncate(c);
                    }
                }
                _ => {}
            },
            ch if (ch as u32) < 0x20 => {}
            ch => {
                let w = if wide(ch) { 2 } else { 1 };
                let row = &mut rows[r];
                while row.len() < c + w {
                    row.push(' ');
                }
                row[c] = ch;
                if w == 2 {
                    row[c + 1] = '\0';
                }
                c += w;
            }
        }
    }
    rows.iter().map(|row| row.iter().filter(|&&x| x != '\0').collect::<String>().trim_end().to_string()).collect()
}
