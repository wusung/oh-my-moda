//! D-198 測試共用：可逐則放行的模型 stub，與獨立 tmux 視窗（以畫面內容判定）。
#![allow(dead_code)]

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
pub const WAIT: Duration = Duration::from_secs(30);
pub const HINT: &str = "Press up to edit queued messages";
pub const QUEUED: &str = "  ⎿  Queued";
const MODE_MARK: &str = " on (shift+tab to cycle)";
const EVALUATOR_MARK: &str = "Goal 完成條件評估器";

#[derive(Default)]
struct State {
    released: usize,
    bodies: Vec<Value>,
    evaluations: usize,
}

/// 主對話回覆要等 [`Stub::release`] 放行；goal 評估立即依序回覆 `verdicts`（用完後為 Met）。
pub struct Stub {
    pub port: u16,
    replies: Vec<Value>,
    verdicts: Vec<&'static str>,
    state: Mutex<State>,
    changed: Condvar,
}

pub fn text(t: &str) -> Value {
    json!({ "type": "text", "text": t })
}

pub fn bash(id: &str, command: &str) -> Value {
    json!({ "type": "tool_use", "id": id, "name": "bash", "input": { "command": command } })
}

impl Stub {
    /// 依序回覆 `replies`，用完後回文字 `END-<n>`（n 由 0 起算）。
    pub fn start(replies: Vec<Value>) -> Arc<Self> {
        Self::with_verdicts(replies, vec![])
    }

    pub fn with_verdicts(replies: Vec<Value>, verdicts: Vec<&'static str>) -> Arc<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Self { port, replies, verdicts, state: Mutex::default(), changed: Condvar::new() });
        let shared = stub.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = shared.clone();
                std::thread::spawn(move || shared.serve(stream));
            }
        });
        stub
    }

    fn serve(&self, mut stream: TcpStream) {
        let Some((head, body)) = read_request(&mut stream) else { return };
        if !head.starts_with("POST ") {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
            return;
        }
        let mut state = self.state.lock().unwrap();
        let content = if body.contains(EVALUATOR_MARK) {
            state.evaluations += 1;
            text(self.verdicts.get(state.evaluations - 1).copied().unwrap_or("Met：完成"))
        } else {
            let n = state.bodies.len();
            state.bodies.push(serde_json::from_str(&body).unwrap());
            self.changed.notify_all();
            state = self.changed.wait_timeout_while(state, WAIT * 2, |s| s.released <= n).unwrap().0;
            self.replies.get(n).cloned().unwrap_or_else(|| text(&format!("END-{n}")))
        };
        drop(state);
        let stop = if content["type"] == "tool_use" { "tool_use" } else { "end_turn" };
        let reply = json!({ "id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": [content],
                            "stop_reason": stop, "usage": { "input_tokens": 1, "output_tokens": 9 } })
        .to_string();
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
            reply.len()
        );
    }

    /// 放行前 `n` 則主對話回覆。
    pub fn release(&self, n: usize) {
        self.state.lock().unwrap().released = n;
        self.changed.notify_all();
    }

    pub fn count(&self) -> usize {
        self.state.lock().unwrap().bodies.len()
    }

    /// 已收到的第 `n` 個主對話請求（由 1 起算）。
    pub fn body(&self, n: usize) -> Option<Value> {
        self.state.lock().unwrap().bodies.get(n - 1).cloned()
    }

    pub fn evaluations(&self) -> usize {
        self.state.lock().unwrap().evaluations
    }

    /// 等到收到第 `n` 個主對話請求（由 1 起算），回傳其 JSON。
    pub fn request(&self, n: usize, screen: &Screen) -> Value {
        let state = self.state.lock().unwrap();
        let (state, wait) = self.changed.wait_timeout_while(state, WAIT, |s| s.bodies.len() < n).unwrap();
        let body = state.bodies.get(n - 1).cloned();
        drop(state);
        assert!(!wait.timed_out(), "等不到第 {n} 個請求；畫面：\n{}", screen.rows().join("\n"));
        body.unwrap()
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(WAIT)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, String::from_utf8_lossy(&buf[pos + 4..]).into_owned()));
        }
    }
}

fn blocks(message: &Value) -> Vec<String> {
    match message["content"].as_array() {
        Some(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).map(str::to_string).collect(),
        None => vec![message["content"].as_str().unwrap_or_default().to_string()],
    }
}

/// 最後一則 user 訊息的文字區塊。
pub fn last_user(body: &Value) -> Vec<String> {
    blocks(body["messages"].as_array().unwrap().iter().rfind(|m| m["role"] == "user").unwrap())
}

/// 整段對話中所有 user 文字區塊，依序。
pub fn all_user(body: &Value) -> Vec<String> {
    body["messages"].as_array().unwrap().iter().filter(|m| m["role"] == "user").flat_map(blocks).collect()
}

/// 獨立 tmux server 內的互動 ommd；HOME、工作目錄、sessions 都在暫存目錄。
pub struct Screen {
    tmux: PathBuf,
    socket: String,
    pub home: Arc<tempfile::TempDir>,
}

impl Screen {
    /// 沒有 tmux 時印出原因並回傳 `None`。
    pub fn start(stub: &Stub, (cols, rows): (u16, u16), args: &str) -> Option<Self> {
        Self::start_in(Arc::new(tempfile::tempdir().unwrap()), stub, (cols, rows), args)
    }

    pub fn start_in(home: Arc<tempfile::TempDir>, stub: &Stub, size: (u16, u16), args: &str) -> Option<Self> {
        Self::start_in_with_env(home, stub, size, args, "", "")
    }

    /// 同 [`Screen::start`]，另加環境變數（`env` 為 `KEY=VALUE` 以空白分隔的字串，例如 `OMMD_TEST_PANIC=1`）。
    pub fn start_with_env(stub: &Stub, size: (u16, u16), args: &str, env: &str) -> Option<Self> {
        Self::start_in_with_env(Arc::new(tempfile::tempdir().unwrap()), stub, size, args, env, "")
    }

    /// 同時指定環境變數與 ommd 之前的 shell 指令（`pre` 須以 `; ` 結尾）。
    pub fn start_full(stub: &Stub, size: (u16, u16), args: &str, env: &str, pre: &str) -> Option<Self> {
        Self::start_in_with_env(Arc::new(tempfile::tempdir().unwrap()), stub, size, args, env, pre)
    }

    /// 同 [`Screen::start_with_env`]，另在 ommd 之前於 shell 執行 `pre`（例如 `stty iutf8; `）。
    pub fn start_with_pre(stub: &Stub, size: (u16, u16), args: &str, pre: &str) -> Option<Self> {
        Self::start_in_with_env(Arc::new(tempfile::tempdir().unwrap()), stub, size, args, "", pre)
    }

    fn start_in_with_env(home: Arc<tempfile::TempDir>, stub: &Stub, (cols, rows): (u16, u16), args: &str, env: &str, pre: &str) -> Option<Self> {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let found = std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join("tmux")).find(|p| p.is_file());
        let Some(tmux) = found else {
            eprintln!("SKIP d198：PATH 內沒有 tmux，無法擷取畫面");
            return None;
        };
        let h = home.path().display().to_string();
        std::fs::create_dir_all(home.path().join("work")).unwrap();
        let conf = home.path().join("tmux.conf");
        std::fs::write(&conf, "set -g status off\nset -g escape-time 0\n").unwrap();
        let command = format!(
            "timeout --foreground 170 env -i PATH=\"$PATH\" HOME='{h}' TERM=screen LC_ALL=C.UTF-8 PS1='SH> ' \
             OMMD_SESSIONS_DIR='{h}/sessions' OMMD_MEMORY_DIR='{h}/memory' OMMD_BASE_URL=http://127.0.0.1:{} \
             OMMD_AUTH_TOKEN=test-fake-token OMMD_MODEL=stub OMMD_TRUST_WORKSPACE=1 {env} \
             sh -c '{pre}{} --interactive {args}; echo EXITED; exec sleep 100'",
            stub.port,
            env!("CARGO_BIN_EXE_ommd"),
            env = env,
            pre = pre,
        );
        let socket = format!("d198-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst));
        let screen = Self { tmux, socket, home };
        let (conf, work) = (conf.display().to_string(), screen.home.path().join("work").display().to_string());
        let (cols, rows) = (cols.to_string(), rows.to_string());
        screen.tmux(&["-u", "-f", &conf, "new-session", "-d", "-x", &cols, "-y", &rows, "-c", &work, &command]);
        screen.wait("提示框", |r| r.iter().any(|l| l.starts_with('❯')));
        Some(screen)
    }

    pub fn tmux(&self, args: &[&str]) -> String {
        let out = Command::new(&self.tmux).args(["-L", &self.socket]).args(args).env_remove("TMUX").output().unwrap();
        assert!(out.status.success(), "tmux {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    pub fn key(&self, key: &str) {
        self.tmux(&["send-keys", key]);
    }

    pub fn typed(&self, text: &str) {
        self.tmux(&["send-keys", "-l", text]);
    }

    /// 以 bracketed paste 貼上。
    pub fn paste(&self, text: &str) {
        let file = self.home.path().join("paste.txt");
        std::fs::write(&file, text).unwrap();
        self.tmux(&["load-buffer", file.to_str().unwrap()]);
        self.tmux(&["paste-buffer", "-p"]);
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        self.tmux(&["resize-window", "-x", &cols.to_string(), "-y", &rows.to_string()]);
    }

    /// 目前畫面，每列一個元素（含空白列）。
    pub fn rows(&self) -> Vec<String> {
        self.tmux(&["capture-pane", "-p"]).lines().map(|l| l.trim_end().to_string()).collect()
    }

    /// 含捲動歷史的全部內容。
    pub fn history(&self) -> Vec<String> {
        self.tmux(&["capture-pane", "-p", "-S", "-"]).lines().map(|l| l.trim_end().to_string()).collect()
    }

    pub fn wait(&self, what: &str, ok: impl Fn(&[String]) -> bool) -> Vec<String> {
        let start = Instant::now();
        loop {
            let rows = self.rows();
            if ok(&rows) {
                return rows;
            }
            assert!(start.elapsed() < WAIT, "等不到「{what}」，畫面：\n{}", rows.join("\n"));
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// 等到輸入列恰為 `input`（單列）。
    pub fn wait_input(&self, input: &str) -> Vec<String> {
        self.wait(&format!("輸入列 {input:?}"), |r| Bar::parse(r).is_some_and(|b| b.input == [input]))
    }

    /// 等到排隊區恰為 `items`（不含 `Queued` 列）。
    pub fn wait_queue(&self, items: &[&str]) -> Vec<String> {
        self.wait(&format!("排隊區 {items:?}"), |r| Bar::parse(r).is_some_and(|b| b.queue == items))
    }

    /// 打一則訊息並按 Enter 排入；等排隊區出現 `shown`。
    pub fn enqueue(&self, message: &str, shown: &[&str]) {
        self.typed(message);
        self.wait(&format!("輸入 {message:?}"), |r| Bar::parse(r).is_some_and(|b| b.input.concat().ends_with(message)));
        self.key("Enter");
        self.wait_queue(shown);
    }

    /// 送出第一則訊息並等模型請求到達。
    pub fn go(&self, stub: &Stub) {
        self.typed("go");
        self.wait("輸入 go", |r| r.iter().any(|l| l == "❯ go"));
        self.key("Enter");
        stub.request(1, self);
        self.wait("進度列", |r| Bar::parse(r).is_some_and(|b| b.busy()) || r.len() < 10);
    }

    /// 等到閒置（進度列空白、輸入列為 `input`）。
    pub fn wait_idle(&self, input: &str) -> Vec<String> {
        self.wait("閒置", |r| Bar::parse(r).is_some_and(|b| !b.busy() && b.queue.is_empty() && b.input == [input]))
    }

    /// 同 [`Screen::wait_idle`]，但上方可留有逐行模式的舊提示框（只看最後一個底部區）。
    pub fn wait_idle_after_fallback(&self, input: &str) -> Vec<String> {
        self.wait("放大後閒置", |r| Bar::parse_last(r).is_some_and(|b| !b.busy() && b.queue.is_empty() && b.input == [input]))
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = Command::new(&self.tmux).args(["-L", &self.socket, "kill-server"]).output();
    }
}

/// 由畫面最下方往上解析的底部區。
#[derive(Debug)]
pub struct Bar {
    /// 排隊區各列（不含 `Queued`）；沒有 `Queued` 列時為空。
    pub queue: Vec<String>,
    pub progress: String,
    /// 輸入列，已去掉 `❯ ` 或縮排。
    pub input: Vec<String>,
    /// 底部區（含排隊區）以上的列。
    pub above: Vec<String>,
}

impl Bar {
    pub fn busy(&self) -> bool {
        !self.progress.is_empty()
    }

    /// 只解析最後一個底部區的進度列以下，不檢查上方有沒有其他分隔線。
    pub fn parse_last(rows: &[String]) -> Option<Self> {
        let lower = rows.iter().rposition(is_divider)?;
        let upper = rows[..lower].iter().rposition(is_divider)?;
        Self::parse(&rows[upper.checked_sub(1)?..])
    }

    /// 六列結構不符，或畫面上還有別的分隔線（殘影）時為 `None`。
    pub fn parse(rows: &[String]) -> Option<Self> {
        let divider = is_divider;
        if !rows.last()?.contains(MODE_MARK) {
            return None;
        }
        let lower = rows.iter().rposition(divider)?;
        let upper = rows[..lower].iter().rposition(divider)?;
        if !rows.get(upper + 1)?.starts_with('❯') || upper == 0 || rows.iter().filter(|l| divider(l)).count() != 2 {
            return None;
        }
        let strip = |l: &String| l.strip_prefix("❯ ").or(l.strip_prefix("  ")).unwrap_or(l.trim_start_matches('❯')).to_string();
        let input = rows[upper + 1..lower].iter().map(strip).collect();
        let progress = rows[upper - 1].clone();
        let mut above = rows[..upper - 1].to_vec();
        let mut queue = Vec::new();
        if above.last().is_some_and(|l| l == QUEUED) {
            above.pop();
            while above.last().is_some_and(|l| l.starts_with("❯ ") || l.starts_with("  ")) {
                queue.insert(0, above.pop().unwrap());
                if is_omission(&queue[0]) {
                    break;
                }
            }
        }
        Some(Self { queue, progress, input, above })
    }
}

fn is_divider(row: &String) -> bool {
    row.chars().count() >= 20 && row.chars().all(|c| c == '─')
}

/// 省略說明列：`  … +N more queued`。
pub fn is_omission(row: &str) -> bool {
    row.starts_with("  … +") && row.ends_with(" more queued")
}

/// 畫面或歷史中恰好出現 `n` 列等於 `line`。
pub fn assert_lines(rows: &[String], line: &str, n: usize) {
    let got = rows.iter().filter(|l| *l == line).count();
    assert_eq!(got, n, "{line:?} 應出現 {n} 列：\n{}", rows.join("\n"));
}
