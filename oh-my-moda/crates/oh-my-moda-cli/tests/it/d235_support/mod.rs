//! D-235 測試共用：以腳本指定模型依序要求的工具呼叫，執行真正的 `ommd -p`。
//!
//! 每次執行有自己的 127.0.0.1 stub，因此可以同時執行多個會話。HOME 與 git 庫都在暫存目錄。
#![allow(dead_code)]

use crate::d114_support::Sandbox;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(90);
/// 專案內 worktree 的上層目錄。
pub const WT: &str = "proj/.claude/worktrees";
/// D-235 之前的狀態檔位置。
pub const OLD_STATE: &str = "proj/.claude/worktrees/.enter_worktree_state.json";
pub const STATES: &str = "home/.local/state/ommd/worktrees";
pub const DENIED: &str = "worktree isolation blocks access";

pub type Call = (&'static str, Value);

pub fn enter(name: &str) -> Call {
    ("EnterWorktreeTool", json!({"name": name}))
}

pub fn enter_path(path: &str) -> Call {
    ("EnterWorktreeTool", json!({"path": path}))
}

pub fn exit_with(args: Value) -> Call {
    ("ExitWorktreeTool", args)
}

/// 離開並移除（AC-189-18：沒有寫參數的「離開」一律指 `remove`）。
pub fn exit() -> Call {
    exit_with(json!({"action": "remove"}))
}

/// 離開並移除，捨棄變更。
pub fn discard() -> Call {
    exit_with(json!({"action": "remove", "discard_changes": true}))
}

/// 離開並保留。
pub fn keep() -> Call {
    exit_with(json!({"action": "keep"}))
}

pub fn bash(command: &str) -> Call {
    ("bash", json!({"command": command}))
}

pub fn pwd() -> Call {
    bash("pwd")
}

/// 庫 `proj` 有 linked worktree `w1`、`w2`；不相關的庫 `other` 有 `ow`。
pub struct Repos(pub Sandbox);

impl std::ops::Deref for Repos {
    type Target = Sandbox;
    fn deref(&self) -> &Sandbox {
        &self.0
    }
}

impl Repos {
    pub fn new() -> Self {
        let mut sb = Sandbox::new();
        std::fs::create_dir_all(sb.path("tmp")).unwrap();
        let tmp = sb.path("tmp");
        sb.env("OMMD_TMPDIR", tmp.to_str().unwrap());
        sb.env("OMMD_TRUST_WORKSPACE", "1");
        let repos = Self(sb);
        repos.repo("proj");
        repos.repo("other");
        for (repo, name) in [("proj", "w1"), ("proj", "w2"), ("other", "ow")] {
            repos.git(repo, &["worktree", "add", "-q", "-b", name, &format!(".claude/worktrees/{name}")]);
        }
        repos
    }

    pub fn str(&self, rel: &str) -> String {
        self.path(rel).to_str().unwrap().to_string()
    }

    pub fn write_call(&self, rel: &str) -> Call {
        ("write", json!({"path": self.path(rel), "content": "x"}))
    }

    /// 庫 `repo` 登記的 worktree（相對於暫存根目錄；第一筆為主工作樹）。
    pub fn worktrees(&self, repo: &str) -> Vec<String> {
        let out = Command::new("git").current_dir(self.path(repo)).args(["worktree", "list", "--porcelain"]).output().unwrap();
        let root = format!("worktree {}/", self.path("").to_str().unwrap().trim_end_matches('/'));
        String::from_utf8(out.stdout).unwrap().lines().filter_map(|l| l.strip_prefix(&root)).map(Into::into).collect()
    }

    /// 起始的 worktree 都還在，而且沒有多出別的。
    #[track_caller]
    pub fn assert_worktrees_intact(&self, case: &str) {
        assert_eq!(self.worktrees("proj"), ["proj", &format!("{WT}/w1"), &format!("{WT}/w2")], "{case}");
        assert_eq!(self.worktrees("other"), ["other", "other/.claude/worktrees/ow"], "{case}");
        for dir in ["proj/.claude/worktrees/w1", "proj/.claude/worktrees/w2", "other/.claude/worktrees/ow"] {
            assert!(self.path(dir).join("a.txt").exists(), "{case}：{dir}");
        }
    }

    /// 庫 `proj` 有本機分支 `name`。
    pub fn has_branch(&self, name: &str) -> bool {
        let spec = format!("refs/heads/{name}");
        let out = Command::new("git").current_dir(self.path("proj")).args(["rev-parse", "--verify", "-q", &spec]).output();
        out.unwrap().status.success()
    }

    /// 庫 `proj` 的 `rev` 的 commit 標題。
    pub fn subject(&self, rev: &str) -> String {
        let out = Command::new("git").current_dir(self.path("proj")).args(["log", "-1", "--format=%s", rev]).output().unwrap();
        String::from_utf8(out.stdout).unwrap().trim_end().to_string()
    }

    pub fn exists(&self, rel: &str) -> bool {
        self.path(rel).symlink_metadata().is_ok()
    }

    /// 連結 `at` 的內容為 `target`（原樣寫入）。
    pub fn link(&self, target: &str, at: &str) {
        symlink(target, self.path(at)).unwrap();
    }

    pub fn state_file(&self, id: &str) -> PathBuf {
        self.path(STATES).join(format!("{id}.json"))
    }

    pub fn state(&self, id: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.state_file(id)).unwrap()).unwrap()
    }

    /// 所有會話的狀態檔名。
    pub fn state_files(&self) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.path(STATES)) else { return Vec::new() };
        entries.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
    }

    /// 在 `cwd` 執行 `ommd -p`（bypassPermissions），模型依序要求 `calls`。
    #[track_caller]
    pub fn session(&self, cwd: &str, args: &[&str], calls: Vec<Call>) -> Out {
        let expected = calls.len();
        let out = self.try_session(cwd, args, calls);
        assert_eq!((out.code, out.results.len()), (Some(0), expected), "{}\n{:#?}", out.stderr, out.results);
        out
    }

    #[track_caller]
    pub fn try_session(&self, cwd: &str, args: &[&str], calls: Vec<Call>) -> Out {
        self.session_in("bypassPermissions", cwd, args, calls)
    }

    /// 同 [`Self::try_session`]，權限模式為 `mode`。
    #[track_caller]
    pub fn session_in(&self, mode: &str, cwd: &str, args: &[&str], calls: Vec<Call>) -> Out {
        self.session_judged("done", mode, cwd, args, calls)
    }

    /// 同 [`Self::session_in`]，並覆寫 `HOME` 為 `home`（用於測試 `~/` 與 `$HOME` 展開）。
    #[track_caller]
    pub fn session_in_home(&self, mode: &str, cwd: &str, args: &[&str], calls: Vec<Call>, home: &str) -> Out {
        let stub = Stub::start(calls, "done");
        let mut cmd = self.command(&[&["-p", "go", "--permission-mode", mode], args].concat());
        cmd.current_dir(self.path(cwd))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", stub.port))
            .env("HOME", home);
        self.finish(cmd, stub)
    }

    /// 同 [`Self::session_in`]，`auto` 模式的分類器回覆 `verdict`；`done` 無法解析，等同沒有審查結果。
    #[track_caller]
    pub fn session_judged(&self, verdict: &'static str, mode: &str, cwd: &str, args: &[&str], calls: Vec<Call>) -> Out {
        let stub = Stub::start(calls, verdict);
        let mut cmd = self.command(&[&["-p", "go", "--permission-mode", mode], args].concat());
        cmd.current_dir(self.path(cwd)).env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", stub.port));
        self.finish(cmd, stub)
    }

    /// 執行到結束。stdout、stderr 寫入暫存檔，避免管線塞滿。
    #[track_caller]
    fn finish(&self, mut cmd: Command, stub: Stub) -> Out {
        let file = || tempfile::NamedTempFile::new_in(self.path("tmp")).unwrap();
        let (out, log) = (file(), file());
        cmd.stdin(Stdio::null()).stdout(out.reopen().unwrap()).stderr(log.reopen().unwrap());
        let mut child = Guard(cmd.spawn().unwrap());
        let read = |file: &tempfile::NamedTempFile| String::from_utf8_lossy(&std::fs::read(file.path()).unwrap()).into_owned();
        let deadline = Instant::now() + LIMIT;
        let code = loop {
            if let Some(status) = child.0.try_wait().unwrap() {
                break status.code();
            }
            assert!(Instant::now() < deadline, "ommd 沒有結束：{}", read(&log));
            std::thread::sleep(Duration::from_millis(10));
        };
        let results = stub.results.lock().unwrap().clone();
        let offered = stub.offered.lock().unwrap().clone();
        let exchanges = stub.exchanges.lock().unwrap().clone();
        Out { code, results, offered, stderr: read(&log), stdout: read(&out), exchanges }
    }
}

/// 離開作用域時結束並回收子行程。
struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[derive(Debug, Default)]
pub struct Out {
    pub code: Option<i32>,
    /// 各次工具呼叫的（是否為錯誤, 內容）。
    pub results: Vec<(bool, String)>,
    /// 提供給模型的工具名稱（只有 `-p` 會記錄）。
    pub offered: Vec<String>,
    pub stderr: String,
    pub stdout: String,
    /// stub 處理每個請求的紀錄（D-095 診斷）。
    pub exchanges: Vec<String>,
}

impl Out {
    /// 失敗訊息用：結束碼、stderr、stdout 尾端 2000 字元、stub 紀錄。
    pub fn diagnosis(&self) -> String {
        let skip = self.stdout.chars().count().saturating_sub(2000);
        let tail: String = self.stdout.chars().skip(skip).collect();
        format!("結束碼 {:?}\nstderr：{}\nstdout 尾端：{tail}\nstub：{:#?}", self.code, self.stderr, self.exchanges)
    }

    /// 第 `i` 次呼叫成功；回傳內容。
    #[track_caller]
    pub fn ok(&self, i: usize) -> &str {
        let (error, text) = &self.results[i];
        assert!(!error, "第 {i} 次呼叫應成功：{text}\n{:#?}", self.results);
        text
    }

    /// 第 `i` 次呼叫失敗；回傳內容。
    #[track_caller]
    pub fn err(&self, i: usize) -> &str {
        let (error, text) = &self.results[i];
        assert!(error, "第 {i} 次呼叫應失敗：{text}\n{:#?}", self.results);
        text
    }

    /// 第 `i` 次呼叫因寫入隔離被拒絕。
    #[track_caller]
    pub fn denied(&self, i: usize) {
        let text = self.err(i);
        assert!(text.contains(DENIED), "第 {i} 次呼叫：{text}");
    }

    /// 第 `i` 次呼叫（`pwd`）印出 `rel`。
    #[track_caller]
    pub fn at(&self, i: usize, repos: &Repos, rel: &str) {
        let result: Value = serde_json::from_str(self.ok(i)).unwrap();
        assert_eq!(result["stdout"].as_str().unwrap().trim_end(), repos.str(rel), "第 {i} 次呼叫\n{:#?}", self.results);
    }
}

struct Stub {
    port: u16,
    results: Arc<Mutex<Vec<(bool, String)>>>,
    offered: Arc<Mutex<Vec<String>>>,
    exchanges: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    /// 不帶工具的請求（分類器）與最後的回答都是 `end`。
    fn start(calls: Vec<Call>, end: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let results = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&results);
        let offered = Arc::new(Mutex::new(Vec::new()));
        let names = Arc::clone(&offered);
        let exchanges = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&exchanges);
        std::thread::spawn(move || {
            let mut calls = calls.into_iter().enumerate();
            for mut stream in listener.incoming().flatten() {
                let note = |line: String| record.lock().unwrap().push(line);
                let request = match try_read_request(&mut stream) {
                    Ok(request) => request,
                    Err(why) => {
                        let sent = stream.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                        note(format!("404（{why}）；寫入 {sent:?}"));
                        continue;
                    }
                };
                // 識別碼含 port：恢復的對話中有先前執行的工具結果，不計入。
                let prefix = format!("toolu_{port}_");
                let with_tools = request["tools"].as_array().is_some_and(|t| !t.is_empty());
                if with_tools {
                    *seen.lock().unwrap() = tool_results(&request, &prefix);
                    let tools = request["tools"].as_array().into_iter().flatten();
                    *names.lock().unwrap() = tools.map(|t| t["name"].as_str().unwrap().to_string()).collect();
                }
                let call = if with_tools { calls.next() } else { None };
                let count = tool_results(&request, &prefix).len();
                let reply = call.as_ref().map_or_else(|| format!("文字 {end}"), |(i, (name, _))| format!("第 {i} 個呼叫 {name}"));
                let sent = stream.write_all(&response(call, &prefix, end));
                note(format!("tools={with_tools} 結果數={count} 回覆 {reply}；寫入 {sent:?}"));
            }
        });
        Self { port, results, offered, exchanges }
    }
}

pub fn tool_results(request: &Value, prefix: &str) -> Vec<(bool, String)> {
    let messages = request["messages"].as_array().into_iter().flatten();
    let blocks = messages.flat_map(|m| m["content"].as_array().into_iter().flatten());
    blocks
        .filter(|b| b["tool_use_id"].as_str().is_some_and(|id| id.starts_with(prefix)))
        .map(|b| {
            let text = b["content"].as_str().map_or_else(|| b["content"][0]["text"].as_str().unwrap().into(), String::from);
            (b["is_error"] == true, text)
        })
        .collect()
}

pub fn response(call: Option<(usize, Call)>, prefix: &str, end: &str) -> Vec<u8> {
    let (block, stop) = match call {
        Some((i, (name, input))) => {
            (json!({"type": "tool_use", "id": format!("{prefix}{i}"), "name": name, "input": input}), "tool_use")
        }
        None => (json!({"type": "text", "text": end}), "end_turn"),
    };
    let body = json!({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [block],
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string();
    let head = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close\r\n";
    format!("{head}content-length: {}\r\n\r\n{body}", body.len()).into_bytes()
}

/// 讀完一個 POST 請求的 JSON；其他請求回傳 `None`。
pub fn read_request(stream: &mut TcpStream) -> Option<Value> {
    try_read_request(stream).ok()
}

/// 同 [`read_request`]，失敗時回傳原因。
fn try_read_request(stream: &mut TcpStream) -> Result<Value, String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 65536]);
    loop {
        let n = stream.read(&mut tmp).map_err(|e| format!("讀取失敗（已讀 {} bytes）：{e}", buf.len()))?;
        if n == 0 {
            return Err(format!("對方關閉（已讀 {} bytes）", buf.len()));
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            if !head.starts_with("post") {
                return Err(format!("不是 POST：{}", head.lines().next().unwrap_or_default()));
            }
            return serde_json::from_slice(&buf[end + 4..]).map_err(|e| format!("JSON 無法解析：{e}"));
        }
    }
}
