//! AC-201-04（REQ-201）：刪除佔位符（Ctrl+U、Ctrl+W）時佔位符整段消失，提交內容不含該段。
//!
//! 底部區（tmux）環境。harness 與 `sa210_fixed_bar.rs` 相同（複製，不增加 sa210 的行數）。
//! 沒有 tmux 時印出略過原因。
#![cfg(unix)]
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const MODE_LINE: &str = "  ⏸ manual mode on (shift+tab to cycle)";
const WAIT: Duration = Duration::from_secs(20);

fn tmux_bin() -> Option<PathBuf> {
    let found = std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join("tmux")).find(|p| p.is_file());
    if found.is_none() {
        eprintln!("SKIP sa210_fixed_bar：PATH 內沒有 tmux，無法擷取畫面");
    }
    found
}

/// 模型 stub：依序回覆 `replies`（最後一則重複使用）；`hold` 為真時扣住第 `hold_from` 則起的回覆。
struct Stub {
    port: u16,
    hold: Arc<AtomicBool>,
    bodies: Arc<Mutex<Vec<String>>>,
}

fn text(t: &str) -> serde_json::Value {
    serde_json::json!([{ "type": "text", "text": t }])
}

fn read_request(stream: &mut std::net::TcpStream) -> String {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let s = String::from_utf8_lossy(&buf).into_owned();
        let Some((head, _)) = s.split_once("\r\n\r\n") else { continue };
        let len = head.to_lowercase().lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= head.len() + 4 + len.unwrap_or(0usize) {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn stub(replies: Vec<serde_json::Value>, hold_from: usize) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hold = Arc::new(AtomicBool::new(true));
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let (h, b, count, replies) = (hold.clone(), bodies.clone(), Arc::new(AtomicUsize::new(0)), Arc::new(replies));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (h, b, count, replies) = (h.clone(), b.clone(), count.clone(), replies.clone());
            std::thread::spawn(move || {
                let mut stream = stream;
                let req = read_request(&mut stream);
                let (status, body) = if req.starts_with("POST") {
                    b.lock().unwrap().push(req);
                    let n = count.fetch_add(1, Ordering::SeqCst);
                    let start = Instant::now();
                    while n >= hold_from && h.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(60) {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    let content = replies[n.min(replies.len() - 1)].clone();
                    let tool = content.as_array().unwrap().iter().any(|c| c["type"] == "tool_use");
                    let body = serde_json::json!({
                        "id": "msg", "type": "message", "role": "assistant", "model": "moda", "content": content,
                        "stop_reason": if tool { "tool_use" } else { "end_turn" },
                        "usage": { "input_tokens": 10, "output_tokens": 2100 },
                    });
                    ("200 OK", body.to_string())
                } else {
                    ("404 Not Found", "{}".to_string())
                };
                let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            });
        }
    });
    Stub { port, hold, bodies }
}

/// 一個 tmux 視窗：先開 shell，再於其中執行 ommd（可驗證離開後 shell 正常）。
struct Screen {
    tmux: PathBuf,
    socket: String,
    _home: tempfile::TempDir,
}

impl Screen {
    fn start(tmux: PathBuf, port: u16, settings: serde_json::Value, args: &str) -> Self {
        Self::launch(tmux, port, settings, &format!("{BIN} --interactive {args}"))
    }

    fn launch(tmux: PathBuf, port: u16, settings: serde_json::Value, command: &str) -> Self {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
        std::fs::create_dir_all(home.path().join("work")).unwrap();
        std::fs::write(home.path().join(".ommd/settings.json"), settings.to_string()).unwrap();
        let conf = home.path().join("tmux.conf");
        std::fs::write(&conf, "set -g status off\nset -g escape-time 0\n").unwrap();
        let socket = format!("sa210-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst));
        let shell = format!(
            "timeout --foreground 120 env -i PATH=\"$PATH\" HOME='{h}' TERM=screen LC_ALL=C.UTF-8 PS1='SH> ' OMMD_SESSIONS_DIR='{h}/sessions' \
             OMMD_BASE_URL=http://127.0.0.1:{port} OMMD_AUTH_TOKEN=test-fake-token OMMD_MODEL=moda OMMD_TRUST_WORKSPACE=1 sh",
            h = home.path().display()
        );
        let screen = Screen { tmux, socket, _home: home };
        let (conf, work) = (conf.to_string_lossy().into_owned(), screen._home.path().join("work"));
        screen.tmux(&["-u", "-f", &conf, "new-session", "-d", "-x", "120", "-y", "40", "-c", work.to_str().unwrap(), &shell]);
        screen.wait("shell", |s| s.iter().any(|l| l.starts_with("SH>")));
        screen.keys(&[command, "Enter"]);
        screen
    }

    fn tmux(&self, args: &[&str]) -> String {
        let out = Command::new(&self.tmux).args(["-L", &self.socket]).args(args).env_remove("TMUX").output().unwrap();
        assert!(out.status.success(), "tmux {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn keys(&self, keys: &[&str]) {
        self.tmux(&[&["send-keys"], keys].concat());
    }

    /// 一次寫入多行，不帶 bracketed paste 標記（`-r`：保留 LF）。
    fn burst(&self, text: &str) {
        self.tmux(&["set-buffer", text]);
        self.tmux(&["paste-buffer", "-r"]);
    }

    /// 目前畫面，每列一個元素（含空白列）。
    fn rows(&self) -> Vec<String> {
        self.tmux(&["capture-pane", "-p"]).lines().map(|l| l.trim_end().to_string()).collect()
    }

    fn wait(&self, what: &str, ok: impl Fn(&[String]) -> bool) -> Vec<String> {
        let start = Instant::now();
        loop {
            let rows = self.rows();
            if ok(&rows) {
                return rows;
            }
            assert!(start.elapsed() < WAIT, "等不到「{what}」，畫面：\n{}", rows.join("\n"));
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn wait_bar(&self, what: &str, cols: usize, input: &str) -> Vec<String> {
        self.wait(what, |rows| bar_error(rows, cols, input).is_none())
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = Command::new(&self.tmux).args(["-L", &self.socket, "kill-server"]).output();
    }
}

/// 最後 6 列必須是：進度列、分隔線、輸入列、分隔線、狀態列、模式列；其上不得有模式列。
/// 模式列只在工作中（進度列有字）帶 `esc to interrupt`（FR-315-10）。
fn bar_error(rows: &[String], cols: usize, input: &str) -> Option<String> {
    let Some(at) = rows.len().checked_sub(6) else { return Some("畫面不足 6 列".into()) };
    let (above, bar) = rows.split_at(at);
    let divider = "─".repeat(cols);
    if bar[1] != divider || bar[3] != divider {
        return Some("分隔線不符".into());
    }
    if bar[2] != format!("❯ {input}").trim_end() {
        return Some(format!("輸入列不符：{:?}", bar[2]));
    }
    let hint = if bar[0].is_empty() { "" } else { " · esc to interrupt" };
    if bar[4].is_empty() || bar[5] != format!("{MODE_LINE}{hint}") {
        return Some("狀態列或模式列不符".into());
    }
    above.iter().any(|l| l.contains(MODE_LINE) || l.contains(&divider)).then(|| "底部區殘留在對話區".into())
}

/// 只看最後 6 列（逐行輸出留在對話區的舊分隔線不算殘留）。
fn last_bar_ok(rows: &[String], input: &str) -> bool {
    rows.len() > 6 && bar_error(&rows[rows.len() - 6..], 120, input).is_none()
}

fn assert_bar(rows: &[String], cols: usize, input: &str) {
    if let Some(e) = bar_error(rows, cols, input) {
        panic!("{e}；畫面：\n{}", rows.join("\n"));
    }
}

/// 進度列（FR-207-05），尚未收到模型回應：`<符號> <動詞>…`。
fn is_waiting(row: &str) -> bool {
    regex::Regex::new(r"^[·✢*✶✻✽] \S+…$").unwrap().is_match(row)
}

/// 進度列，已收到回應：`<符號> <動詞>… (12s · ↓ 2.1k tokens)`（stub 每則回應都是 2100 tokens）。
fn is_receiving(row: &str) -> bool {
    regex::Regex::new(r"^[·✢*✶✻✽] \S+… \((\d+m )?\d+s · ↓ 2\.1k tokens\)$").unwrap().is_match(row)
}

fn last6(tag: &str, rows: &[String]) {
    println!("--- {tag} 最後 6 列 ---\n{}", rows[rows.len() - 6..].join("\n"));
}


/// 每次模型請求中最後一則使用者訊息的文字。
fn prompts(s: &Stub) -> Vec<String> {
    let last_user = |req: &String| {
        let body: serde_json::Value = serde_json::from_str(req.split_once("\r\n\r\n").unwrap().1).unwrap();
        let content = &body["messages"].as_array().unwrap().iter().rfind(|m| m["role"] == "user").unwrap()["content"];
        match content.as_array() {
            Some(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("|"),
            None => content.as_str().unwrap().to_string(),
        }
    };
    s.bodies.lock().unwrap().iter().map(last_user).collect()
}

/// AC-201-04：Ctrl+U 清空時佔位符整段消失；之後輸入的文字送出，不含貼上內容。
#[test]
fn ctrl_u_removes_whole_placeholder() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("DELETE_ANSWER")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.tmux(&["set-buffer", "p1\np2\np3\np4\np5"]);
    screen.keys(&["-l", "see "]);
    screen.tmux(&["paste-buffer", "-p"]);
    screen.wait_bar("折疊貼上", 120, "see [Pasted text #1 +5 lines]");
    screen.keys(&["C-u"]);
    screen.wait_bar("Ctrl+U 後", 120, "");
    screen.keys(&["-l", "ok"]);
    screen.keys(&["Enter"]);
    screen.wait("回答", |r| r.iter().any(|l| l.contains("DELETE_ANSWER")));
    assert_eq!(prompts(&s), ["ok"], "佔位符與其餘文字都應清除，提交只含輸入的 ok");
}

/// AC-201-04：Ctrl+W 刪除佔位符（整段）；前面的文字保留，提交不含貼上內容。
#[test]
fn ctrl_w_removes_whole_placeholder() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("DELETE_ANSWER")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.tmux(&["set-buffer", "p1\np2\np3\np4\np5"]);
    screen.keys(&["-l", "see "]);
    screen.tmux(&["paste-buffer", "-p"]);
    screen.wait_bar("折疊貼上", 120, "see [Pasted text #1 +5 lines]");
    screen.keys(&["C-w"]);
    screen.wait_bar("Ctrl+W 後", 120, "see ");
    screen.keys(&["-l", "ok"]);
    screen.keys(&["Enter"]);
    screen.wait("回答", |r| r.iter().any(|l| l.contains("DELETE_ANSWER")));
    assert_eq!(prompts(&s), ["see ok"], "佔位符整段刪除，提交不含 p1..p5");
}
