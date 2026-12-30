//! SA-347（REQ-310 批次 5a）：壓縮後附回檔案、技能、待辦、計畫、背景工作、子代理。
//! 假端點與沙盒用 d217_support；窗口與用量的寫法參照 sa347_autocompact.rs。
//! 每個測試第一行 `crate::isolated::isolated!();`。
#![cfg(target_os = "linux")]

use crate::d217_support::{Sandbox, Tui, STEP};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const SIZE: (u16, u16) = (120, 40);
const SESSION: &str = "5a347c34-7c34-4c34-8c34-000000000349";
const DEADLINE: Duration = Duration::from_secs(60);

/// 互動用 stub：依序回覆 `replies`；每個 reply 的 content blocks 若含 tool_use 則 stop_reason 為 tool_use。
#[derive(Default)]
struct Stub {
    requests: Mutex<Vec<Value>>,
    replies: Mutex<Vec<Reply>>,
}

#[derive(Clone)]
struct Reply {
    blocks: Vec<Value>,
}

impl Stub {
    fn start(replies: Vec<Reply>) -> (Arc<Self>, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Self { requests: Mutex::new(Vec::new()), replies: Mutex::new(replies) });
        let shared = stub.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = shared.clone();
                std::thread::spawn(move || shared.serve(stream));
            }
        });
        (stub, port)
    }

    fn serve(&self, mut stream: TcpStream) {
        let (status, body) = match read_body(&mut stream) {
            Some(request) => {
                self.requests.lock().unwrap().push(request);
                let blocks = self.replies.lock().unwrap().remove(0).clone().blocks;
                let stop = if blocks.iter().any(|b| b["type"] == "tool_use") {
                    "tool_use"
                } else {
                    "end_turn"
                };
                let message = json!({"id":"msg","type":"message","role":"assistant","model":"stub",
                    "content":blocks,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}});
                ("200 OK", message.to_string())
            }
            None => ("404 Not Found", "{}".to_string()),
        };
        let len = body.len();
        let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}");
    }

    fn nth(&self, n: usize) -> String {
        self.requests.lock().unwrap()[n - 1].to_string()
    }

    fn len(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    fn wait_len(&self, n: usize) {
        let start = Instant::now();
        while self.len() < n {
            assert!(start.elapsed() < DEADLINE, "等不到第 {n} 個請求");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn read_body(stream: &mut TcpStream) -> Option<Value> {
    let (mut buf, mut chunk) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut chunk).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&chunk[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if !buf.starts_with(b"POST ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok())?;
        if buf.len() >= end + 4 + len {
            return serde_json::from_slice(&buf[end + 4..end + 4 + len]).ok();
        }
    }
}

fn tool_use(id: &str, name: &str, input: Value) -> Value {
    json!({"type":"tool_use","id":id,"name":name,"input":input})
}

fn text(t: &str) -> Value {
    json!({"type":"text","text":t})
}

/// 等到畫面出現 `needle`。
fn wait_shown(term: &Tui, needle: &str) {
    let want: String = needle.split_whitespace().collect();
    term.wait(needle, || {
        term.screen().split_whitespace().collect::<String>().contains(&want)
    });
}

/// 等 ommd 處理完剛剛送的輸入，輸入列回到提示符 `❯ `。
fn wait_round(term: &Tui) {
    let before = term.count("❯ ");
    term.wait(&format!("輸入列再次出現（第 {} 次 ❯）", before + 1), move || {
        term.count("❯ ") > before
    });
}

/// -p 路徑的環境（參照 sa347_autocompact.rs）：自建 stub，隔離 HOME 與 project。
struct PEnv {
    home: TempDir,
    project: TempDir,
}

struct PRun {
    out: std::process::Output,
    requests: Vec<Value>,
}

impl PEnv {
    fn new() -> Self {
        let home = TempDir::new().unwrap();
        let project = TempDir::new().unwrap();
        std::fs::write(project.path().join("AGENTS.md"), "AGENTS-MARK\n").unwrap();
        Self { home, project }
    }

    fn run(&self, args: &[&str], extra_env: &[(&str, &str)], script: Vec<Value>) -> PRun {
        let (port, requests) = start_stub(script);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.project.path())
            .stdin(Stdio::null());
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let out = cmd.output().expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        PRun { out, requests }
    }

    /// `ommd -p <prompt> --session-id SESSION`，要求 exit 0。
    fn print(&self, prompt: &str, extra: &[&str], extra_env: &[(&str, &str)], script: Vec<Value>) -> PRun {
        let mut args = vec!["-p", prompt, "--session-id", SESSION];
        args.extend_from_slice(extra);
        self.run(&args, extra_env, script)
    }

    fn session_text(&self) -> String {
        messages_file(self.home.path()).map(|p| std::fs::read_to_string(&p).unwrap()).unwrap_or_default()
    }
}

/// 找唯一一個 session messages 檔（遞迴搜尋 home）。
fn messages_file(root: &Path) -> Option<PathBuf> {
    let want = format!("{SESSION}.messages.jsonl");
    for entry in std::fs::read_dir(root).ok()? {
        let path = entry.ok()?.path();
        if path.is_dir() {
            if let Some(found) = messages_file(&path) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|n| n == want.as_str()) {
            return Some(path);
        }
    }
    None
}

/// -p stub：`-p` 路徑的腳本式 stub（參照 sa347_autocompact.rs 的 Stub/start_stub）。
fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let mut replies = script.into_iter();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (status, body) = match read_request(&mut stream) {
                None => ("200 OK", json!({"data":[{"id":"moda","context_window":200_000}]}).to_string()),
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    let reply = replies.next().unwrap_or_else(|| text("done"));
                    match reply.get("__status").and_then(Value::as_u64) {
                        Some(code) => (if code == 400 { "400 Bad Request" } else { "500 Internal Server Error" }, reply["__body"].to_string()),
                        None => ("200 OK", reply.to_string()),
                    }
                }
            };
            let _ = stream.write_all(
                format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes(),
            );
        }
    });
    (port, requests)
}

fn read_request(stream: &mut TcpStream) -> Option<Value> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

/// 文字回覆（指定輸入／輸出用量）。
fn text_usage(t: &str, input: u64, output: u64) -> Value {
    json!({"id":"msg","type":"message","role":"assistant","model":"stub","content":[{"type":"text","text":t}],"stop_reason":"end_turn","usage":{"input_tokens":input,"output_tokens":output}})
}

/// `read` 工具回覆（指定輸入用量）。
fn read_call(path: &str, input: u64) -> Value {
    json!({"id":"msg","type":"message","role":"assistant","model":"stub","content":[{"type":"tool_use","id":"toolu_r","name":"read","input":{"path":path}}],"stop_reason":"tool_use","usage":{"input_tokens":input,"output_tokens":1}})
}

/// 摘要請求判定。
fn is_summary(req: &Value) -> bool {
    req.to_string().contains("CRITICAL: Respond with TEXT ONLY")
}

// ========================================================================
// 情境 1：手動 /compact（互動）— 附回檔案、技能、待辦、背景命令，不含檔案內容
// ========================================================================

/// 建立使用者技能 `sk`（寫法同 sa331_skill_shell.rs）。
fn write_skill(sb: &Sandbox, body: &str) {
    let path = sb.path("home/.claude/skills/sk/SKILL.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, &format!("---\ndescription: d\n---\n{body}")).unwrap();
}

#[test]
fn manual_compact_carries_files_skills_todos_command_but_not_contents() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/a.txt"), "AAAA-contents-of-a\n").unwrap();
    std::fs::write(sb.path("proj/b.txt"), "BBBB-contents-of-b\n").unwrap();
    write_skill(&sb, "SKILL-BODY-347 這是技能內文");
    let (stub, port) = Stub::start(vec![
        // 第 1 個請求：讀兩檔
        Reply { blocks: vec![tool_use("t1","read",json!({"path":"a.txt"})), tool_use("t2","read",json!({"path":"b.txt"}))] },
        // 第 2 個請求：建待辦 fix the bug、啟動背景 sleep 300（run_in_background）
        Reply { blocks: vec![tool_use("t3","todowrite",json!({"operation":"create","content":"fix the bug"})), tool_use("t4","bash",json!({"command":"echo $$ > pid; exec sleep 300","run_in_background":true}))] },
        // 第 3 個請求：模型呼叫 Skill 工具載入技能 sk
        Reply { blocks: vec![tool_use("t5","Skill",json!({"skill":"sk"}))] },
        // 第 4 個請求：結束第一回合
        Reply { blocks: vec![text("done")] },
        // 第 5 個請求：/compact → 摘要請求
        Reply { blocks: vec![text("<summary>SUMMARY-1</summary>")] },
        // 第 6 個請求：next-question → 壓縮後的主請求（含搭附內容）
        Reply { blocks: vec![text("A2")] },
    ]);
    let mut term = Tui::start(&sb, port, Some(SIZE), &["--session-id", SESSION, "--permission-mode", "bypassPermissions"]);

    term.send("請讀 a.txt 與 b.txt，建立待辦 fix the bug，並啟動背景命令 sleep 300\r");
    stub.wait_len(3);
    wait_round(&term);

    term.send("/compact\r");
    stub.wait_len(5);
    wait_shown(&term, "Compacted");

    // 背景命令仍在執行（壓縮未將其停止）。
    let pid = std::fs::read_to_string(sb.path("proj/pid")).unwrap();
    let stat = format!("/proc/{}/stat", pid.trim());
    assert!(std::fs::read_to_string(&stat).is_ok(), "背景命令應仍在執行：{pid}");
    let _ = std::process::Command::new("kill").arg(pid.trim()).status();

    term.send("next-question\r");
    stub.wait_len(6);
    wait_round(&term);

    let last = stub.nth(6);
    // 壓縮後的請求含搭附標題、摘要、兩檔案路徑、技能內文、待辦、背景命令
    assert!(last.contains("The conversation above was summarized"), "應有搭附標題：\n{last}");
    let state = last.split("The conversation above was summarized").nth(1).unwrap_or(&last);
    assert!(state.contains("a.txt") && state.contains("b.txt"), "state 應含兩檔案路徑：\n{state}");
    assert!(state.contains("SKILL-BODY-347"), "state 應含技能內文：\n{state}");
    assert!(state.contains("fix the bug"), "state 應含待辦內容：\n{state}");
    assert!(state.contains("Background commands still running"), "state 應含背景命令段落：\n{state}");
    assert!(state.contains("exec sleep 300"), "state 應含背景命令：\n{state}");
    assert!(last.contains("SUMMARY-1"), "應含摘要：\n{last}");
    // 不含檔案內容
    assert!(!last.contains("AAAA-contents-of-a"), "不應含 a.txt 內容：\n{last}");
    assert!(!last.contains("BBBB-contents-of-b"), "不應含 b.txt 內容：\n{last}");
    // 壓縮前的請求含檔案內容（對照）。
    let earlier = stub.nth(1).to_string();
    assert!(earlier.contains("AAAA-contents-of-a"), "壓縮前的請求應含檔案內容：\n{earlier}");
}

// ========================================================================
// 情境 2：自動（回合中途，-p）— 壓縮後同一回合的下一個請求含檔案路徑
// ========================================================================

#[test]
fn auto_compact_mid_turn_request_contains_file_path() {
    crate::isolated::isolated!();
    let env = PEnv::new();
    let path = env.project.path().join("notes.txt").to_string_lossy().into_owned();
    std::fs::write(env.project.path().join("notes.txt"), "note-contents\n").unwrap();
    let run = env.print(
        "first-turn-question",
        &[],
        &[],
        vec![
            read_call(&path, 168_000),
            text_usage("<summary>SUMMARY-A</summary>", 500, 3),
            text_usage("A1", 7, 1),
        ],
    );
    assert!(run.out.status.success(), "stderr: {}", String::from_utf8_lossy(&run.out.stderr));
    assert_eq!(run.requests.len(), 3, "main, summary, main：{:?}", run.requests.len());
    assert!(is_summary(&run.requests[1]), "第二個請求應為摘要：{}", run.requests[1]);
    let main_after = run.requests[2].to_string();
    assert!(main_after.contains("notes.txt"), "壓縮後請求應含檔案路徑：{main_after}");
    assert!(!main_after.contains("note-contents"), "不應含檔案內容：{main_after}");
    assert!(main_after.contains("SUMMARY-A"), "應含摘要：{main_after}");
    // 附回的狀態是最後一則使用者訊息。
    let messages = run.requests[2]["messages"].as_array().unwrap();
    let last_user = messages.iter().rev().find(|m| m["role"] == "user").unwrap();
    assert_eq!(last_user["role"], "user");
    let user_text = match &last_user["content"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join(""),
        _ => String::new(),
    };
    assert!(user_text.contains("The conversation above was summarized"), "使用者訊息應含搭附標題：{user_text}");
    assert!(user_text.contains("notes.txt"), "使用者訊息應含檔案路徑：{user_text}");
}

// ========================================================================
// 情境 3：恢復（-c）— 檔案路徑那則文字恰好一次，沒有新的摘要請求
// ========================================================================

#[test]
fn resume_after_compaction_carries_path_once_no_new_summary() {
    crate::isolated::isolated!();
    let env = PEnv::new();
    let path = env.project.path().join("notes.txt").to_string_lossy().into_owned();
    std::fs::write(env.project.path().join("notes.txt"), "note-contents\n").unwrap();
    // 先壓縮（與情境 2 相同）
    let run1 = env.print(
        "first-turn-question",
        &[],
        &[],
        vec![
            read_call(&path, 168_000),
            text_usage("<summary>SUMMARY-A</summary>", 500, 3),
            text_usage("A1", 7, 1),
        ],
    );
    assert!(run1.out.status.success());
    assert_eq!(run1.requests.len(), 3);
    // 再以 -c 恢復並送新訊息
    let run2 = env.run(
        &["-c", SESSION, "-p", "new-question", "--session-id", SESSION],
        &[],
        vec![text_usage("A2", 7, 1)],
    );
    assert!(run2.out.status.success(), "stderr: {}", String::from_utf8_lossy(&run2.out.stderr));
    assert_eq!(run2.requests.len(), 1, "恢復後不應有新的摘要請求：{:?}", run2.requests.len());
    let sole = run2.requests[0].to_string();
    assert!(sole.contains("SUMMARY-A"), "恢復同一個會話應保留之前的摘要：{sole}");
    // 檔案路徑那則文字（搭附區塊）恰好一次
    let n = sole.matches("The conversation above was summarized").count();
    assert_eq!(n, 1, "搭附內容應恰好一次：{sole}");
    assert!(sole.contains("notes.txt"), "應含檔案路徑：{sole}");
    assert!(!sole.contains("note-contents"), "不應含檔案內容：{sole}");
}

// ========================================================================
// 情境 4：沒有工具呼叫的對話壓縮 → 無搭附標題（以情境 2 為對照）
// ========================================================================

#[test]
fn compaction_without_file_tools_has_no_carried_state() {
    crate::isolated::isolated!();
    // 兩回合、無工具呼叫：第一回合回覆用量已達門檻，第二回合送新訊息前壓縮。
    let env = PEnv::new();
    let run1 = env.print(
        "first-turn-question",
        &[],
        &[],
        vec![text_usage("A1", 168_000, 1)],
    );
    assert!(run1.out.status.success());
    let run2 = env.print(
        "second-turn-question",
        &[],
        &[],
        vec![
            text_usage("<summary>SUMMARY-B</summary>", 500, 3),
            text_usage("A2", 7, 1),
        ],
    );
    assert!(run2.out.status.success());
    assert_eq!(run2.requests.len(), 2, "摘要後主請求：{:?}", run2.requests.len());
    let main_after = run2.requests[1].to_string();
    assert!(main_after.contains("SUMMARY-B"), "應含摘要：{main_after}");
    assert!(!main_after.contains("The conversation above was summarized"), "無工具呼叫時不應附回狀態：{main_after}");

    // 對照：有 read 工具呼叫時應附回狀態
    let env2 = PEnv::new();
    let path = env2.project.path().join("notes.txt").to_string_lossy().into_owned();
    std::fs::write(env2.project.path().join("notes.txt"), "note-contents\n").unwrap();
    let run3 = env2.print(
        "first-turn-question",
        &[],
        &[],
        vec![
            read_call(&path, 168_000),
            text_usage("<summary>SUMMARY-A</summary>", 500, 3),
            text_usage("A1", 7, 1),
        ],
    );
    assert!(run3.out.status.success());
    assert!(run3.requests[2].to_string().contains("The conversation above was summarized"), "有工具呼叫時應附回狀態");
}

// ========================================================================
// 情境 5：技能含內嵌命令，載入一次、壓縮後不重新執行（檔案仍只有一行）
// ========================================================================

#[test]
fn skill_with_embedded_command_is_not_re_executed_after_compaction() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    // 不要預先建立 marker.txt；技能內文含內嵌命令，由 Skill 工具載入時執行一次。
    write_skill(&sb, "SKILL-BODY-5 !`echo x >> marker.txt`");
    let marker = sb.path("proj/marker.txt");
    let (stub, port) = Stub::start(vec![
        // 第 1 個請求：模型呼叫 Skill 工具載入技能 sk（會執行內嵌命令 echo x >> marker.txt）
        Reply { blocks: vec![tool_use("t1","Skill",json!({"skill":"sk"}))] },
        // 第 2 個請求：技能內文送出後結束回合
        Reply { blocks: vec![text("done")] },
        // 第 3 個請求：/compact → 摘要
        Reply { blocks: vec![text("<summary>SUMMARY-5</summary>")] },
        // 第 4 個請求：next-question → 壓縮後的主請求
        Reply { blocks: vec![text("A2")] },
    ]);
    let mut term = Tui::start(&sb, port, Some(SIZE), &["--session-id", SESSION, "--permission-mode", "bypassPermissions"]);

    term.send("go\r");
    stub.wait_len(1);
    wait_round(&term);

    // 壓縮前：內嵌命令已執行，marker.txt 內容為 "x\n"。
    let before = std::fs::read_to_string(&marker).unwrap();
    assert_eq!(before, "x\n", "內嵌命令應在載入時執行一次：{before:?}");

    term.send("/compact\r");
    stub.wait_len(3);
    wait_shown(&term, "Compacted");

    // 壓縮後仍是 "x\n"：內嵌命令不得重新執行。
    let after = std::fs::read_to_string(&marker).unwrap();
    assert_eq!(after, "x\n", "壓縮後不得重新執行內嵌命令：{after:?}");

    term.send("next-question\r");
    stub.wait_len(4);
    wait_round(&term);

    let last = stub.nth(4);
    assert!(last.contains("SUMMARY-5"), "壓縮後請求應含摘要：{last}");
    let state = last.split("The conversation above was summarized").nth(1).unwrap_or(&last);
    assert!(state.contains("SKILL-BODY-5"), "state 應附回技能：\n{state}");
}
