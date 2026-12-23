//! D-122：滿 3 回合後（自動 recap 具資格、焦點監看啟動）下一行輸入不得遺失。
//!
//! 焦點監看把讀到的整行存進 `stdin_gate` pending；一般讀行若不先取 pending，
//! 該行就不會送出。以 PTY 驅動真正的 `ommd --interactive`，由本機 stub 記錄
//! 每個使用者回合實際收到的內容。等待條件一律是終端輸出或 stub 收到的請求。
#![cfg(target_os = "linux")]

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// 單一等待條件的上限（到時才算失敗，不是同步用的固定等待）。
const STEP: Duration = Duration::from_secs(15);
/// 焦點監看啟動時送出的 DECSET 1004。
const WATCH_ON: &str = "\x1b[?1004h";
/// `/config` 印出的設定內容（`Settings` 的 Debug 開頭）。
const CONFIG_OUTPUT: &str = "Settings {";
/// 每則測試輸入的標記；不含標記的請求（recap 等）不算使用者回合。
const MARK: &str = "d122-";

/// stub 收到的 POST：使用者回合（新送的內容含標記）與其他請求分開記。
#[derive(Default)]
struct Seen {
    turns: Vec<String>,
    others: Vec<String>,
}

type Shared = Arc<Mutex<Seen>>;

fn start_stub() -> (u16, Shared) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let seen = Shared::default();
    let shared = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let shared = shared.clone();
            std::thread::spawn(move || serve(stream, &shared));
        }
    });
    (port, seen)
}

fn serve(stream: TcpStream, seen: &Shared) {
    let _ = stream.set_read_timeout(Some(STEP));
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let mut len = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).unwrap_or(0) == 0 || header.trim().is_empty() {
            break;
        }
        if let Some(v) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    // GET /v1/models 等非 POST 請求不記錄、不影響回覆內容。
    let (status, reply) = if request_line.starts_with("POST ") {
        ("200 OK", message_reply(&record(&body, seen)))
    } else {
        ("404 Not Found", "{}".to_string())
    };
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

/// 依內容分類請求並決定回覆文字：第 n 個使用者回合回 `REPLY<n>.`。
fn record(body: &[u8], seen: &Shared) -> String {
    let full = last_user_text(body);
    let mut seen = seen.lock().unwrap();
    // ommd 把先前回合併進同一則 user 訊息；上一個回覆之後的才是這次新送的內容。
    let previous = format!("REPLY{}.\n", seen.turns.len());
    let text = full.rsplit_once(&previous).map_or(full.as_str(), |(_, new)| new).to_string();
    if text.contains(MARK) {
        seen.turns.push(text);
        format!("REPLY{}.", seen.turns.len())
    } else {
        seen.others.push(text);
        "OTHER".to_string()
    }
}

fn message_reply(text: &str) -> String {
    serde_json::json!({
        "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

/// 請求中最後一則 user 訊息的文字。
fn last_user_text(body: &[u8]) -> String {
    let json: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
    let Some(messages) = json["messages"].as_array() else { return String::new() };
    let Some(last) = messages.iter().rev().find(|m| m["role"] == "user") else {
        return String::new();
    };
    match &last["content"] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(blocks) => {
            blocks.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("\n")
        }
        _ => String::new(),
    }
}

/// 開一組 PTY，回傳 (master, slave)。從端名稱用可重入的 `ptsname_r`（測試並行）。
fn open_pty() -> (File, File) {
    unsafe {
        let fd = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(fd >= 0, "posix_openpt failed");
        let master = OwnedFd::from_raw_fd(fd);
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0, "ptsname_r failed");
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0, "open pty slave failed");
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        (File::from(master), File::from_raw_fd(slave))
    }
}

struct Session {
    master: File,
    child: Child,
    out: Vec<u8>,
    seen: Shared,
    _root: TempDir,
}

impl Session {
    /// 以隔離的 HOME、會話目錄與工作目錄啟動；`settings` 寫入 `~/.ommd/settings.json`。
    fn start(settings: Option<&str>) -> Self {
        let (port, seen) = start_stub();
        let root = tempfile::Builder::new().prefix("ommd-d122-").tempdir().unwrap();
        let (home, proj) = (root.path().join("home"), root.path().join("proj"));
        std::fs::create_dir_all(home.join(".ommd")).unwrap();
        std::fs::create_dir_all(&proj).unwrap();
        if let Some(json) = settings {
            std::fs::write(home.join(".ommd/settings.json"), json).unwrap();
        }
        let (master, slave) = open_pty();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.arg("--interactive")
            .current_dir(&proj)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &home)
            .env("OMD_SESSIONS_DIR", root.path().join("sessions"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_MODEL", "stub")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("ANTHROPIC_AUTH_TOKEN", "test-fake-token")
            .env("TERM", "xterm-256color")
            .env("NO_COLOR", "1")
            .stdin(Stdio::from(slave.try_clone().unwrap()))
            .stdout(Stdio::from(slave.try_clone().unwrap()))
            .stderr(Stdio::from(slave));
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().expect("spawn ommd");
        let mut s = Session { master, child, out: Vec::new(), seen, _root: root };
        // 提示符：v0.10.0 起為「❯ 」，v0.8.0、v0.9.0 為「> 」。
        let ready = s.wait(|s| ["❯ ", "> "].iter().any(|p| s.text(0).contains(p)));
        assert!(ready, "提示列未出現：{:?}", s.text(0));
        s
    }

    fn drain(&mut self) {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = self.master.read(&mut buf) {
            self.out.extend_from_slice(&buf[..n]);
        }
    }

    fn text(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.out[from..]).replace('\r', "")
    }

    /// 等到 `done` 成立；逾時回傳 false。期間持續讀走終端輸出。
    fn wait(&mut self, mut done: impl FnMut(&Self) -> bool) -> bool {
        let start = Instant::now();
        loop {
            self.drain();
            if done(self) {
                return true;
            }
            if start.elapsed() > STEP {
                return false;
            }
            let mut pfd =
                libc::pollfd { fd: self.master.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            unsafe { libc::poll(&mut pfd, 1, 20) };
        }
    }

    fn wait_output(&mut self, from: usize, needle: &str) -> bool {
        self.wait(|s| s.text(from).contains(needle))
    }

    /// 送出按鍵，回傳送出前的輸出位置。
    fn send(&mut self, keys: &str) -> usize {
        self.drain();
        let mark = self.out.len();
        self.master.write_all(keys.as_bytes()).expect("write pty");
        mark
    }

    fn turns(&self) -> Vec<String> {
        self.seen.lock().unwrap().turns.iter().map(|t| t.trim().to_string()).collect()
    }

    /// 送一行並等這個回合的回覆印出；沒等到回傳 false（由呼叫方最後一起判定）。
    fn turn(&mut self, line: &str) -> bool {
        let reply = format!("REPLY{}.", self.turns().len() + 1);
        let mark = self.send(&format!("{line}\r"));
        self.wait_output(mark, &reply)
    }

    /// 前 3 回合；`watch` 為真時再等焦點監看啟動（缺陷的觸發條件）。
    fn first_three(&mut self, watch: bool) {
        let mark = self.out.len();
        for i in 1..=3 {
            assert!(self.turn(&line(i)), "第 {i} 行沒有回覆：{:?}", self.text(0));
        }
        if watch {
            assert!(self.wait_output(mark, WATCH_ON), "焦點監看未啟動：{:?}", self.text(mark));
        }
    }

    /// 送 `/exit` 並確認正常結束；可抓到仍卡在 pending 的殘留輸入。
    fn exit(&mut self) {
        self.send("/exit\r");
        let start = Instant::now();
        while start.elapsed() < STEP {
            self.drain();
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success(), "結束碼 {status}：{:?}", self.text(0));
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("/exit 沒有結束程序：{:?}", self.text(0));
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn line(i: usize) -> String {
    format!("{MARK}line{i}")
}

/// 逐行送 6 行：stub 依序收到全部 6 行，各一次。
fn six_lines_arrive(settings: Option<&str>, watch: bool) {
    let mut s = Session::start(settings);
    s.first_three(watch);
    let replied: Vec<bool> = (4..=6).map(|i| s.turn(&line(i))).collect();
    let want: Vec<String> = (1..=6).map(line).collect();
    assert_eq!(s.turns(), want, "第 4～6 行是否有回覆：{replied:?}");
    assert_eq!(s.text(0).contains(WATCH_ON), watch, "焦點監看狀態不符：{:?}", s.text(0));
    s.exit();
    assert_eq!(s.turns(), want, "結束前又多送了輸入");
}

/// (a) 預設設定。
#[test]
fn d122_default_settings_six_lines_arrive_once_in_order() {
    six_lines_arrive(None, true);
}

/// (b) 第 4 行 `/config` 會執行，之後的輸入照常送出。
#[test]
fn d122_slash_config_on_fourth_line_runs() {
    let mut s = Session::start(None);
    s.first_three(true);
    let mark = s.send("/config\r");
    assert!(s.wait_output(mark, CONFIG_OUTPUT), "/config 沒有執行：{:?}", s.text(mark));
    assert!(s.turn(&line(5)), "/config 之後的輸入沒有回覆：{:?}", s.text(mark));
    assert_eq!(s.turns(), [line(1), line(2), line(3), line(5)]);
    s.exit();
}

/// (c) `sessionRecap` 為 false：不監看焦點，6 行同樣全部送達。
#[test]
fn d122_session_recap_off_six_lines_arrive_once_in_order() {
    six_lines_arrive(Some(r#"{"sessionRecap":false}"#), false);
}

/// 第 3 回合後一次貼上 `paste`，再送一行：所有行依序各出現一次。
/// 貼上可能合併成一個回合或逐行送出，兩者都接受，只核對內容。
fn paste_arrives(paste: &str, want_paste: &[String]) {
    let mut s = Session::start(None);
    s.first_three(true);
    let last = want_paste.last().unwrap().clone();
    let mark = s.send(paste);
    s.wait(|s| s.turns().iter().any(|t| t.contains(&last)));
    let reply = format!("REPLY{}.", s.turns().len());
    s.wait_output(mark, &reply);
    s.turn(&line(9));
    let got: Vec<String> =
        s.turns().iter().flat_map(|t| t.lines().map(str::to_string).collect::<Vec<_>>()).collect();
    let mut want: Vec<String> = (1..=3).map(line).collect();
    want.extend_from_slice(want_paste);
    want.push(line(9));
    assert_eq!(got, want, "回合：{:?}\n輸出：{:?}", s.turns(), s.text(mark));
    s.exit();
}

fn pasted_lines() -> Vec<String> {
    (1..=5).map(|i| format!("{MARK}paste{i}")).collect()
}

/// (d) 貼上多行，終端沒有 bracketed paste。
#[test]
fn d122_plain_multiline_paste_keeps_every_line() {
    let lines = pasted_lines();
    paste_arrives(&format!("{}\r", lines.join("\r")), &lines);
}

/// (d) 貼上多行，終端以 bracketed paste 包裝，再按 Enter。
#[test]
fn d122_bracketed_multiline_paste_keeps_every_line() {
    let lines = pasted_lines();
    paste_arrives(&format!("\x1b[200~{}\x1b[201~\r", lines.join("\r")), &lines);
}
