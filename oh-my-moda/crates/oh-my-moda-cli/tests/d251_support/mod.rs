//! D-251、D-249 測試共用：在 PTY 執行互動模式的 `ommd`，每個回合以腳本指定模型要求的工具呼叫。

#![allow(dead_code)]

#[path = "../common/pty.rs"]
mod pty;

use crate::d235_support::{read_request, response, tool_results, Call, Out, Repos};
use std::fs::File;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);
const PROMPT: &str = "❯ ";
/// 核准畫面的問題行。
pub const QUESTION: &str = "Allow this action? [y/n]: ";
/// 清除畫面的控制碼。
pub const CLEAR: &str = "\x1b[2J";

/// 目前回合：工具呼叫的識別碼前綴、尚未送出的呼叫、已收到的結果。
#[derive(Default)]
struct Turn {
    prefix: String,
    end: String,
    calls: std::iter::Enumerate<std::vec::IntoIter<Call>>,
    results: Vec<(bool, String)>,
    /// 不帶工具的請求（分類器）次數。
    judged: usize,
}

/// 互動模式的 `ommd`；丟棄時終止並回收。
pub struct Chat {
    child: pty::PtyChild,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
    turn: Arc<Mutex<Turn>>,
    port: u16,
    turns: usize,
}

impl Chat {
    /// 在 `cwd` 啟動（bypassPermissions），等到可以輸入。
    #[track_caller]
    pub fn start(repos: &Repos, cwd: &str, args: &[&str]) -> Self {
        Self::start_in("bypassPermissions", repos, cwd, args)
    }

    /// 同 [`Self::start`]，權限模式為 `mode`。
    #[track_caller]
    pub fn start_in(mode: &str, repos: &Repos, cwd: &str, args: &[&str]) -> Self {
        let turn = Arc::new(Mutex::new(Turn::default()));
        let port = serve(Arc::clone(&turn));
        let mut cmd = repos.command(&[&["--permission-mode", mode], args].concat());
        cmd.current_dir(repos.path(cwd))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_SESSIONS_DIR", repos.path("sessions"))
            .env("NO_COLOR", "1")
            .env("TERM", "xterm-256color");
        let (master, slave) = pty::open(Some((0, 0))); // 大小未知：逐行輸出
        let child = pty::spawn(cmd, &slave);
        drop(slave);
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let chat = Self { child, master, out, turn, port, turns: 0 };
        chat.wait(0, PROMPT, |new| new.contains(PROMPT));
        chat
    }

    /// 完成一個回合：模型依序要求 `calls`，回傳各次結果。
    #[track_caller]
    pub fn turn(&mut self, calls: Vec<Call>) -> Out {
        self.run_turn(calls, |chat, line, end| chat.command(line, end)).0
    }

    /// 同 [`Self::turn`]，但其中一次呼叫會詢問：`answer` 收到目前的畫面，回傳要輸入的回答。
    /// 另回傳這個回合的全部輸出。
    #[track_caller]
    pub fn turn_asked(&mut self, calls: Vec<Call>, answer: impl FnOnce(&str) -> &'static str) -> (Out, String) {
        self.turn_asked_with(QUESTION, calls, answer)
    }

    /// 同 [`Self::turn_asked`]，等到畫面出現 `question` 才回答。
    #[track_caller]
    pub fn turn_asked_with(&mut self, question: &str, calls: Vec<Call>, answer: impl FnOnce(&str) -> &'static str) -> (Out, String) {
        self.run_turn(calls, |chat, line, end| {
            let from = chat.out.lock().unwrap().len();
            chat.master.write_all(format!("{line}\n").as_bytes()).unwrap();
            let asked = chat.wait(from, "核准畫面", |new| new.contains(question));
            let reply = answer(&asked);
            // `n` 會中斷回合（FR-316-23）；這裡只要拒絕這一次，用 Ctrl+D。
            let keys = if reply == "n" { "\x04".to_string() } else { format!("{reply}\n") };
            chat.master.write_all(keys.as_bytes()).unwrap();
            chat.wait(from, end, |new| new.split_once(end).is_some_and(|(_, rest)| rest.contains(PROMPT)))
        })
    }

    #[track_caller]
    fn run_turn(&mut self, calls: Vec<Call>, send: impl FnOnce(&mut Self, &str, &str) -> String) -> (Out, String) {
        self.turns += 1;
        let (expected, end) = (calls.len(), format!("END-{}-{}.", self.port, self.turns));
        *self.turn.lock().unwrap() = Turn {
            prefix: format!("toolu_{}_{}_", self.port, self.turns),
            end: end.clone(),
            calls: calls.into_iter().enumerate(),
            results: Vec::new(),
            judged: 0,
        };
        let line = format!("go-{}", self.turns);
        let screen = send(self, &line, &end);
        let results = self.turn.lock().unwrap().results.clone();
        assert_eq!(results.len(), expected, "{results:#?}\n{screen}");
        (Out { code: None, results, offered: Vec::new(), stderr: String::new() }, screen)
    }

    /// 目前回合送給分類器的請求次數。
    pub fn judged(&self) -> usize {
        self.turn.lock().unwrap().judged
    }

    /// 送出一行，等 `needle` 與其後的提示列；只看送出之後的輸出，並回傳這段輸出。
    #[track_caller]
    pub fn command(&mut self, line: &str, needle: &str) -> String {
        let from = self.out.lock().unwrap().len();
        self.master.write_all(format!("{line}\n").as_bytes()).unwrap();
        self.wait(from, needle, |new| new.split_once(needle).is_some_and(|(_, rest)| rest.contains(PROMPT)))
    }

    /// `/clear` 或其別名。
    #[track_caller]
    pub fn clear(&mut self, command: &str) -> String {
        self.command(command, CLEAR)
    }

    /// `/resume` 選單中選取會話 `id`。
    #[track_caller]
    pub fn resume(&mut self, id: &str) {
        let from = self.out.lock().unwrap().len();
        self.master.write_all(b"/resume\n").unwrap();
        let menu = self.wait(from, "會話選單", |new| new.contains("Enter number"));
        // 選單只顯示 id 的前 8 個字元。
        let row = menu.lines().find(|l| l.trim_start().starts_with('[') && l.contains(&id[..8]));
        let row = row.unwrap_or_else(|| panic!("選單沒有 {id}：{menu}"));
        let number = row.trim_start()[1..].split(']').next().unwrap().to_string();
        self.command(&number, &format!("Session: {id} (loaded)"));
    }

    /// 正常結束並回收行程。
    #[track_caller]
    pub fn exit(mut self) {
        self.master.write_all(b"/exit\n").unwrap();
        let deadline = Instant::now() + LIMIT;
        while self.child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "ommd 沒有結束：{}", self.screen(0));
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn screen(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()[from..]).replace('\r', "")
    }

    #[track_caller]
    fn wait(&self, from: usize, what: &str, done: impl Fn(&str) -> bool) -> String {
        let deadline = Instant::now() + LIMIT;
        loop {
            let new = self.screen(from);
            if done(&new) {
                return new;
            }
            assert!(Instant::now() < deadline, "等不到 {what}：{}", self.screen(0));
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// 啟動 127.0.0.1 的 stub，回傳 port。
fn serve(turn: Arc<Mutex<Turn>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let Some(request) = read_request(&mut stream) else {
                let _ = stream.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                continue;
            };
            let mut turn = turn.lock().unwrap();
            let with_tools = request["tools"].as_array().is_some_and(|t| !t.is_empty());
            let call = if with_tools {
                turn.results = tool_results(&request, &turn.prefix);
                turn.calls.next()
            } else {
                turn.judged += 1;
                None
            };
            let _ = stream.write_all(&response(call, &turn.prefix, &turn.end));
        }
    });
    port
}

/// 會話目錄內的全部會話 id。
pub fn session_ids(repos: &Repos) -> Vec<String> {
    let entries = std::fs::read_dir(repos.path("sessions")).unwrap();
    let names = entries.map(|e| e.unwrap().file_name().into_string().unwrap());
    names.filter_map(|n| n.strip_suffix(".json").filter(|id| id.len() == 36).map(String::from)).collect()
}

/// 除 `known` 之外唯一的會話 id。
#[track_caller]
pub fn new_session(repos: &Repos, known: &[&str]) -> String {
    let mut ids = session_ids(repos);
    ids.retain(|id| !known.contains(&id.as_str()));
    assert_eq!(ids.len(), 1, "應該剛好多一個會話：{ids:?}");
    ids.remove(0)
}
