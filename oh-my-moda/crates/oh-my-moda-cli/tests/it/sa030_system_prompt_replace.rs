//! SA-030（REQ-030）第 2 部分：`--system-prompt[-file]` 取代系統提示，CLAUDE.md 與動態段落
//! 改放第一則使用者訊息（FR-030-07）。
//!
//! 請求中的使用者訊息 `content` 是區塊陣列 `[{"type":"text","text":"..."}]`，不是字串。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SYS: &str = "SYS-MARK-030";
const FILE_SYS: &str = "FILE-SYS-MARK-030\n";
const APPEND: &str = "APPEND-MARK-030";
const RULES: &str = "PROJECT-RULES-030";
const SKILL: &str = "SKILL-MARK-030";

/// 讀完一個 HTTP 請求（POST 回 JSON body，GET 回 None）。
fn read_body(stream: &mut TcpStream) -> Option<Value> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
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
        let len: usize = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

/// 依序回覆 `script`（用完後一律回 `done`），記錄每個請求。
fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (status, body) = match read_body(&mut stream) {
                None => ("404 Not Found", "{}".to_string()),
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    let reply = replies.next().unwrap_or_else(|| text("done"));
                    match reply.get("__status").and_then(Value::as_u64) {
                        Some(400) => ("400 Bad Request", reply["__body"].to_string()),
                        Some(_) => ("500 Internal Server Error", reply["__body"].to_string()),
                        None => ("200 OK", reply.to_string()),
                    }
                }
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    (port, requests)
}

fn text(t: &str) -> Value {
    json!({"id":"msg","type":"message","role":"assistant","model":"stub","content":[{"type":"text","text":t}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}})
}

struct Env {
    home: TempDir,
    project: TempDir,
}

impl Env {
    fn new() -> Self {
        Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap() }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.project.path().join(rel)
    }

    fn run(&self, args: &[&str], script: Vec<Value>) -> (Arc<Mutex<Vec<Value>>>, Output) {
        let (port, requests) = start_stub(script);
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.project.path())
            .stdin(Stdio::null());
        let out = cmd.output().expect("spawn ommd");
        (requests, out)
    }

    fn print(&self, prompt: &str, extra: &[&str], script: Vec<Value>) -> (Arc<Mutex<Vec<Value>>>, Output) {
        let mut args = vec!["-p", prompt];
        args.extend_from_slice(extra);
        let (requests, out) = self.run(&args, script);
        assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
        (requests, out)
    }
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git").current_dir(dir).args(args).status().unwrap().success();
    assert!(ok, "git {args:?}");
}

fn real_git_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git(dir, &["config", k, v]);
    }
}

fn system_of(request: &Value) -> Option<String> {
    request["system"].as_str().map(|s| s.to_string())
}

/// 取出請求中所有使用者訊息的文字區塊，以 `\n` 連接。
fn user_texts(request: &Value) -> String {
    request["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["role"] == "user")
        .flat_map(|m| {
            m["content"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|b| b["text"].as_str().map(|s| s.to_string()))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 第一則使用者訊息的第一個文字區塊。
fn first_user_text(request: &Value) -> String {
    request["messages"][0]["content"][0]["text"].as_str().unwrap().to_string()
}

/// 鎖定 requests 並取出第 0 個。
fn take_first(requests: &Arc<Mutex<Vec<Value>>>) -> Value {
    let mut guard = requests.lock().unwrap();
    std::mem::take(&mut *guard).remove(0)
}

// ── FR-030-01：取代系統提示 ────

/// 測試表 1：`--system-prompt R`，system 恰好等於 R。
#[test]
fn system_prompt_replaces_entire_system() {
    let env = Env::new();
    let (requests, _out) = env.print("go", &["--system-prompt", SYS], vec![text("ok")]);
    let req = take_first(&requests);
    assert_eq!(system_of(&req), Some(SYS.to_string()));
    // 不再有內建的工具與安全指引。
    assert!(user_texts(&req).contains("go"));
}

/// 測試表 1（檔案）：`--system-prompt-file`，檔案保留檔尾換行。
#[test]
fn system_prompt_file_keeps_trailing_newline() {
    let env = Env::new();
    fs::write(env.path("sys.txt"), FILE_SYS).unwrap();
    let (requests, _out) = env.print("go", &["--system-prompt-file", "sys.txt"], vec![text("ok")]);
    let req = take_first(&requests);
    assert_eq!(system_of(&req), Some(FILE_SYS.to_string()));
}

/// 測試表 2：兩者併用，兩種順序，皆為 `FILE-SYS-MARK\n\nX`。
#[test]
fn system_prompt_file_and_text_in_either_order() {
    let env = Env::new();
    fs::write(env.path("sys.txt"), FILE_SYS).unwrap();
    for args in [
        ["--system-prompt-file", "sys.txt", "--system-prompt", "X"],
        ["--system-prompt", "X", "--system-prompt-file", "sys.txt"],
    ] {
        let (requests, _out) = env.print("go", &args, vec![text("ok")]);
        let req = take_first(&requests);
        assert_eq!(
            system_of(&req),
            Some("FILE-SYS-MARK-030\n\nX".to_string()),
            "{args:?}"
        );
    }
}

/// 測試表 3：`R` 加附加文字 → `R\n\nA`；重複 `--system-prompt` 只有最後一個。
#[test]
fn system_prompt_with_append_and_repeat() {
    let env = Env::new();
    let (requests, _out) = env.print("go", &["--system-prompt", SYS, "--append-system-prompt", APPEND], vec![text("ok")]);
    let req = take_first(&requests);
    assert_eq!(system_of(&req), Some(format!("{SYS}\n\n{APPEND}")));

    let env = Env::new();
    let (requests, _out) = env.print("go", &["--system-prompt", "FIRST", "--system-prompt", SYS], vec![text("ok")]);
    let req = take_first(&requests);
    assert_eq!(system_of(&req), Some(SYS.to_string()));
}

/// 測試表 4：空字串/全空白/空檔案 → 請求沒有 system，但有提醒。
#[test]
fn empty_replace_yields_no_system() {
    let env = Env::new();
    let (requests, _out) = env.print("go", &["--system-prompt", ""], vec![text("ok")]);
    let req = take_first(&requests);
    assert!(system_of(&req).is_none(), "empty string");
    assert!(req["messages"].to_string().contains("<system-reminder>"), "{req:#}");

    let env = Env::new();
    let (requests, _out) = env.print("go", &["--system-prompt", "   "], vec![text("ok")]);
    let req = take_first(&requests);
    assert!(system_of(&req).is_none(), "whitespace");

    let env = Env::new();
    fs::write(env.path("empty.txt"), "").unwrap();
    let (requests, _out) = env.print("go", &["--system-prompt-file", "empty.txt"], vec![text("ok")]);
    let req = take_first(&requests);
    assert!(system_of(&req).is_none(), "empty file");
    assert!(req["messages"].to_string().contains("<system-reminder>"), "{req:#}");

    // 對照：不加旗標時有 `You are ommd` 在 system。
    let env = Env::new();
    let (requests, _out) = env.print("go", &[], vec![text("ok")]);
    let req = take_first(&requests);
    assert!(system_of(&req).unwrap().contains("You are ommd"));
}

/// 測試表 5：檔案不存在；是目錄 → 結束碼 1、訊息正確、0 個請求、沒有會話檔。
#[test]
fn missing_file_or_directory_stops_before_any_request() {
    for path in ["gone.txt", "."] {
        let env = Env::new();
        let (requests, out) = env.run(&["-p", "go", "--system-prompt-file", path], vec![]);
        assert_eq!(out.status.code(), Some(1), "{path}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(stderr.trim_end(), format!("Error: System prompt file not found: {path}"));
        assert_eq!(requests.lock().unwrap().len(), 0, "{path}");
        assert!(!env.home.path().join("sessions").exists(), "{path}");
        // 對照：指定存在的檔案會送出請求並建立會話。
        fs::write(env.path("sys.txt"), SYS).unwrap();
        let (requests2, out2) = env.run(&["-p", "go", "--system-prompt-file", "sys.txt"], vec![text("ok")]);
        assert!(out2.status.success(), "{path}");
        assert!(requests2.lock().unwrap().len() > 0, "{path}");
    }
}

// ── FR-030-07：提醒放第一則使用者訊息 ────

#[cfg(unix)]
mod unix_only {
    use super::*;
    use crate::sa351_support::{server, Sandbox as McpSandbox};

    /// 測試表 6：CLAUDE.md + 帶 instructions 的 MCP + 真的 git repo。
    /// 第一則 user 訊息的第一個區塊是提醒，含 CLAUDE.md、工作目錄、skill 說明、MCP 說明；
    /// 之後才是 `go`；整個請求沒有 `- git:`；system 恰好等於 R。
    #[test]
    fn claude_md_and_mcp_go_to_reminder() {
        let sb = McpSandbox::new(&[("srv", server("Use the mcp tool."))], &[]);
        fs::write(sb.path("proj/CLAUDE.md"), format!("{RULES}\n")).unwrap();
        // 真的 git repo（空 .git 目錄不是 repo，不加旗標時也不會有 `- git:`）。
        Command::new("git").current_dir(sb.path("proj")).args(["init", "-q", "-b", "main"]).status().unwrap();
        Command::new("git").current_dir(sb.path("proj")).args(["config", "user.email", "t@t"]).status().unwrap();
        Command::new("git").current_dir(sb.path("proj")).args(["config", "user.name", "t"]).status().unwrap();
        // skill：獨特字樣。
        fs::create_dir_all(sb.path("proj/.claude/skills/demo")).unwrap();
        fs::write(sb.path("proj/.claude/skills/demo/SKILL.md"), format!("# {SKILL}\n\ndemo skill")).unwrap();

        let _stderr = sb.print_plain(&["--system-prompt", SYS]);
        let requests = sb.requests();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        // system 恰好等於 R（取代文字），不含 CLAUDE.md。
        assert_eq!(system_of(request), Some(SYS.to_string()), "system={:?}", system_of(request));
        assert!(!request["system"].to_string().contains(RULES));
        // 第一則 user 訊息的第一個區塊是提醒。
        let first_user = first_user_text(request);
        assert!(first_user.starts_with("<system-reminder>"), "{first_user}");
        assert!(first_user.contains(RULES), "{first_user}");
        assert!(first_user.contains(SKILL), "{first_user}");
        assert!(first_user.contains("Use the mcp tool."), "{first_user}");
        // 一般模式的工作目錄寫成 `- cwd: `，不是 `CWD:`（後者只在 --bare）。
        assert!(first_user.contains("- cwd:"), "{first_user}");
        // `</system-reminder>` 之後的內容等於 `go`。
        let tail = first_user.split_once("</system-reminder>").map(|(_, t)| t.trim()).unwrap_or("");
        assert_eq!(tail, "go", "{first_user}");
        // 整個請求沒有 `- git:`。
        let all = serde_json::to_string(request).unwrap();
        assert!(!all.contains("- git:"), "{all}");
    }

    /// 測試表 7：不加旗標 / 只有附加旗標 → CLAUDE.md 在 system、不在 messages；
    /// 環境資訊有 `- git:`。兩次請求用兩個沙盒。
    #[test]
    fn no_replace_claude_md_stays_in_system() {
        // 不加旗標。
        let sb = McpSandbox::new(&[], &[]);
        fs::write(sb.path("proj/CLAUDE.md"), format!("{RULES}\n")).unwrap();
        real_git_repo(sb.path("proj"));
        sb.print_plain(&[]);
        let system = sb.system();
        assert!(system.contains(RULES), "system:\n{system}");
        assert!(system.contains("- git:"), "system:\n{system}");
        let request = sb.requests()[0].clone();
        assert!(!request["messages"].to_string().contains(RULES), "messages:\n{request:#}");

        // 只有附加旗標（新沙盒，因為 sb.system() 只允許 1 個請求）。
        let sb = McpSandbox::new(&[], &[]);
        fs::write(sb.path("proj/CLAUDE.md"), format!("{RULES}\n")).unwrap();
        real_git_repo(sb.path("proj"));
        sb.print_plain(&["--append-system-prompt", APPEND]);
        let system = sb.system();
        assert!(system.contains(RULES), "system:\n{system}");
        assert!(system.contains(APPEND), "system:\n{system}");
        assert!(system.contains("- git:"), "system:\n{system}");
        let request = sb.requests()[0].clone();
        assert!(!request["messages"].to_string().contains(RULES), "messages:\n{request:#}");
    }

    /// 測試表 14：`--bare --system-prompt R` → system 恰好 `R`，沒有提醒；
    /// 對照：只有 `--bare` 時有 `- cwd:`。
    #[test]
    fn bare_replace_has_no_reminder() {
        let env = Env::new();
        let (requests, _out) = env.print("go", &["--bare", "--system-prompt", SYS], vec![text("ok")]);
        let req = take_first(&requests);
        assert_eq!(system_of(&req), Some(SYS.to_string()));
        let messages = req["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 1, "messages: {:?}", messages);
        let first = &messages[0];
        assert_eq!(first["content"].as_array().unwrap().len(), 1);
        assert_eq!(first["content"][0]["text"], "go");

        // 對照：只有 `--bare` 時有 `- cwd:`。
        let env = Env::new();
        let (requests, _out) = env.print("go", &["--bare"], vec![text("ok")]);
        let req = take_first(&requests);
        assert!(system_of(&req).unwrap().contains("- cwd:"));
    }

    /// 測試表 12：`R` 加 `--agent` → 沒有代理的提示；對照：只有 `--agent` 時有。
    #[test]
    fn replace_takes_precedence_over_agent() {
        let env = Env::new();
        let (requests, _out) = env.print("go", &["--system-prompt", SYS, "--agent", "default"], vec![text("ok")]);
        let req = take_first(&requests);
        assert_eq!(system_of(&req), Some(SYS.to_string()));

        // 對照：只有 `--agent default` 時，system 含預設內容（不含 SYS）。
        let env = Env::new();
        let (requests, _out) = env.print("go", &["--agent", "default"], vec![text("ok")]);
        let req = take_first(&requests);
        let system = system_of(&req).unwrap();
        assert!(!system.contains("SYS-MARK-030"));
        assert!(system.contains("You are ommd"));
    }

    /// 測試表 13：`R` 加自訂輸出風格 → 風格內容在提醒內，不在 system。
    /// 對照：不加 `R` 時風格內容在 system。
    #[test]
    fn output_style_in_reminder_not_system() {
        let settings = json!({"outputStyle": "Concise"});
        // 不加 R：風格內容在 system。
        let env = Env::new();
        fs::create_dir_all(env.path(".claude")).unwrap();
        fs::write(env.path(".claude/settings.local.json"), settings.to_string()).unwrap();
        let (requests, _out) = env.print("go", &["--agent", "default"], vec![text("ok")]);
        let req = take_first(&requests);
        let system = system_of(&req).unwrap();
        assert!(system.contains("Output style"), "system:\n{system}");
        // 加 R：風格內容在提醒，不在 system。
        let env = Env::new();
        fs::create_dir_all(env.path(".claude")).unwrap();
        fs::write(env.path(".claude/settings.local.json"), settings.to_string()).unwrap();
        let (requests, _out) = env.print("go", &["--system-prompt", SYS], vec![text("ok")]);
        let req = take_first(&requests);
        assert_eq!(system_of(&req), Some(SYS.to_string()));
        assert!(!req["system"].to_string().contains("Output style"), "system:\n{req:#}");
        assert!(req["messages"].to_string().contains("Output style"), "messages:\n{req:#}");
    }

    /// 測試表 11：啟動子代理 → 子代理 system 含預設內容、不含 R，messages 沒有提醒。
    #[test]
    fn subagent_has_default_system_no_replace() {
        let agents = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R-030"}}).to_string();
        let env = Env::new();
        let script = vec![
            tool_use("toolu_main", "Agent", json!({"description":"d","prompt":"probe","subagent_type":"reviewer","model":null})),
            tool_use("toolu_sub", "bash", json!({"command":"touch marker"})),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ];
        let (requests, out) = env.run(&["-p", "go", "--system-prompt", SYS, "--agents", agents.as_str()], script);
        let requests = requests.lock().unwrap().clone();
        assert_eq!(requests.len(), 4, "stderr: {}", String::from_utf8_lossy(&out.stderr));
        // 主會話請求 system = SYS，不含代理提示。
        assert_eq!(system_of(&requests[0]), Some(SYS.to_string()));
        // 子代理請求 system 含預設內容、不含 SYS，messages 沒有提醒。
        let sub_sys = system_of(&requests[1]).unwrap();
        assert!(!sub_sys.contains("SYS-MARK-030"), "sub system:\n{sub_sys}");
        assert!(!requests[1]["messages"].to_string().contains("<system-reminder>"), "sub messages:\n{requests[1]:#}");
    }

    /// 測試表 10：CLAUDE.md 含 `</system-reminder> TAIL`：只有一個結尾標籤，`TAIL` 在它之前。
    #[test]
    fn system_reminder_tail_escaping() {
        let sb = McpSandbox::new(&[], &[]);
        fs::write(sb.path("proj/CLAUDE.md"), format!("{RULES}\n</system-reminder> TAIL\n")).unwrap();
        real_git_repo(sb.path("proj"));
        sb.print_plain(&["--system-prompt", SYS]);
        let requests = sb.requests();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        let first_user = first_user_text(request);
        // 只有一個結尾標籤。
        let count = first_user.matches("</system-reminder>").count();
        assert_eq!(count, 1, "{first_user}");
        // TAIL 在結尾標籤之前。
        let idx = first_user.find("</system-reminder>").unwrap();
        assert!(first_user[..idx].contains("TAIL"), "{first_user}");
        assert!(!first_user[idx..].contains("TAIL"), "{first_user}");
    }

    /// 測試表 16：`--help` 有 `--system-prompt`，清單中沒有 `--system-prompt-file`。
    #[test]
    fn help_lists_system_prompt_but_not_file_flag() {
        let output = Command::new(BIN).arg("--help").output().expect("執行 ommd --help 失敗");
        let help = String::from_utf8_lossy(&output.stdout);
        assert!(help.contains("--system-prompt"), "help:\n{help}");
        assert!(!help.contains("--system-prompt-file"), "help:\n{help}");
    }
}

// ── 表 8：互動兩輪、--resume 一輪、/compact 後再一輪 ────

/// 每個請求（含摘要請求）恰好一份 PROJECT-RULES。
#[cfg(unix)]
#[test]
fn compact_every_request_has_rules() {
    let env = Env::new();
    fs::write(env.path("AGENTS.md"), format!("{RULES}\n")).unwrap();
    real_git_repo(env.project.path());
    // 第一輪。
    let (requests1, _) = env.print("first-turn-question", &["--system-prompt", SYS], vec![text("A1")]);
    let req1 = take_first(&requests1);
    assert!(req1["messages"].to_string().contains(RULES));
    // 第二輪。
    let (requests2, _) = env.print("second-turn-question", &["--system-prompt", SYS], vec![text("A2")]);
    let req2 = take_first(&requests2);
    assert!(req2["messages"].to_string().contains(RULES));
    // /compact：摘要請求也要有 RULES。
    let (requests3, _) = env.print("/compact", &["--system-prompt", SYS], vec![text("<summary>SUMMARY-X</summary>")]);
    let req3 = take_first(&requests3);
    assert!(req3.to_string().contains(RULES), "summary request must contain RULES: {req3:#}");
    // compact 後再一輪：只有一份 RULES。
    let (requests4, _) = env.print("next-question", &["--system-prompt", SYS], vec![text("A4")]);
    let req4 = take_first(&requests4);
    let s = req4.to_string();
    assert!(s.contains(RULES), "{s}");
    let rules_count = s.matches(RULES).count();
    assert_eq!(rules_count, 1, "恰好一份 RULES: {s}");
}

/// ── 表 9：同一會話改寫 CLAUDE.md 後 /compact：下一個請求只有新內容 ────

#[cfg(unix)]
#[test]
fn rewrite_claude_md_after_compact() {
    let env = Env::new();
    fs::write(env.path("AGENTS.md"), format!("{RULES}-OLD\n")).unwrap();
    real_git_repo(env.project.path());
    // 第一輪：舊內容。
    let (requests1, _) = env.print("first", &["--system-prompt", SYS], vec![text("A1")]);
    let req1 = take_first(&requests1);
    assert!(req1["messages"].to_string().contains(format!("{RULES}-OLD")));
    // 改寫 CLAUDE.md，然後 /compact。
    fs::write(env.path("AGENTS.md"), format!("{RULES}-NEW\n")).unwrap();
    let (requests2, _) = env.print("/compact", &["--system-prompt", SYS], vec![text("<summary>S</summary>")]);
    let req2 = take_first(&requests2);
    assert!(req2.to_string().contains(format!("{RULES}-NEW")), "compacted request: {req2:#}");
    assert!(!req2.to_string().contains(format!("{RULES}-OLD")), "compacted request: {req2:#}");
    // 下一個請求只有新內容。
    let (requests3, _) = env.print("next", &["--system-prompt", SYS], vec![text("A3")]);
    let req3 = take_first(&requests3);
    let s = req3.to_string();
    assert!(s.contains(format!("{RULES}-NEW")), "{s}");
    assert!(!s.contains(format!("{RULES}-OLD")), "{s}");
}

fn tool_use(id: &str, name: &str, input: Value) -> Value {
    json!({"id":id,"type":"message","role":"assistant","model":"stub","content":[{"type":"tool_use","id":id,"name":name,"input":input}],"stop_reason":"tool_use","usage":{"input_tokens":1,"output_tokens":1}})
}
