//! SA-030（REQ-030）第 2 部分：`--system-prompt[-file]` 取代系統提示；指示檔與動態段落改放
//! 第一則使用者訊息的提醒（FR-030-01、FR-030-07）。以送給模型的請求判斷。
#![cfg(target_os = "linux")]

use crate::d214_support::{flat, idle, Term};
use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::Sandbox;
use crate::sa351_support::{server, Sandbox as McpSandbox};
use serde_json::{json, Value};
use std::path::Path;
use std::process::{Command, Output, Stdio};

const SYS: &str = "SYS-MARK-030";
const FILE_SYS: &str = "FILE-SYS-MARK-030\n";
const APPEND: &str = "APPEND-MARK-030";
const RULES: &str = "PROJECT-RULES-030";
const SKILL: &str = "SKILL-MARK-030";
const MCP: &str = "MCP-MARK-030";
const AGENT: &str = "AGENT-MARK-030";
const STYLE: &str = "STYLE-MARK-030";
const DEFAULT: &str = "You are ommd";
const OPEN: &str = "<system-reminder>";
const CLOSE: &str = "</system-reminder>";
const SIZE: (u16, u16) = (120, 40);

fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    write(&sb.path("proj/AGENTS.md"), RULES);
    write(&sb.path("proj/sys.txt"), FILE_SYS);
    write(&sb.path("proj/empty.txt"), "");
    sb
}

fn write(path: &Path, content: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

/// 有一個 commit 的 repo；沒有 commit 時取不到分支，環境資訊不會有 `- git:`。
fn git_init(dir: &Path) {
    let commit = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "--allow-empty", "-m", "init"];
    for args in [&["init", "-q"][..], &commit] {
        let status = Command::new("git").args(args).current_dir(dir).env("GIT_CONFIG_GLOBAL", "/dev/null").status();
        assert!(status.unwrap().success(), "git {args:?}");
    }
}

fn run(sb: &Sandbox, port: u16, args: &[&str]) -> Output {
    sb.command(port, &[&["-p", "go"], args].concat()).stdin(Stdio::null()).output().unwrap()
}

/// 在 `sb` 以 `-p go` 執行一次，回傳唯一的請求。
#[track_caller]
fn sent_from(sb: &Sandbox, args: &[&str]) -> Value {
    let (stub, port) = Stub::start(vec![]);
    let out = run(sb, port, args);
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(stub.received(), 1, "{args:?}");
    stub.request(1)
}

#[track_caller]
fn sent(args: &[&str]) -> Value {
    sent_from(&sandbox(), args)
}

/// 請求的 `system`；沒有這個欄位時為 `None`。
fn system(request: &Value) -> Option<String> {
    request.get("system").map(|s| s.as_str().unwrap_or_else(|| panic!("system 不是字串：{s}")).to_string())
}

/// 使用者訊息的文字區塊，依序。
fn user_blocks(request: &Value) -> Vec<String> {
    let messages = request["messages"].as_array().unwrap().iter().filter(|m| m["role"] == "user");
    messages.flat_map(|m| m["content"].as_array().unwrap()).filter_map(|b| b["text"].as_str().map(String::from)).collect()
}

/// 請求恰好是「提醒、`go`」；回傳提醒。
#[track_caller]
fn reminder(request: &Value) -> String {
    let blocks = user_blocks(request);
    assert_eq!(blocks.len(), 2, "{blocks:?}");
    assert!(blocks[0].starts_with(OPEN) && blocks[0].ends_with(CLOSE), "{}", blocks[0]);
    assert_eq!(blocks[1], "go");
    blocks[0].clone()
}

fn count(request: &Value, needle: &str) -> usize {
    request.to_string().matches(needle).count()
}

#[test]
fn the_text_or_file_is_the_whole_system_prompt() {
    let request = sent(&["--system-prompt", SYS]);
    assert_eq!(system(&request).as_deref(), Some(SYS));
    assert!(reminder(&request).contains(RULES));
    // 檔案原樣使用，保留檔尾換行。
    assert_eq!(system(&sent(&["--system-prompt-file", "sys.txt"])).as_deref(), Some(FILE_SYS));
}

#[test]
fn file_comes_before_text_in_either_order() {
    let (file, text) = (["--system-prompt-file", "sys.txt"], ["--system-prompt", SYS]);
    for args in [[file, text].concat(), [text, file].concat()] {
        assert_eq!(system(&sent(&args)), Some(format!("FILE-SYS-MARK-030\n\n{SYS}")), "{args:?}");
    }
}

#[test]
fn appended_text_follows_and_the_last_repeated_flag_wins() {
    let request = sent(&["--system-prompt", SYS, "--append-system-prompt", APPEND]);
    assert_eq!(system(&request), Some(format!("{SYS}\n\n{APPEND}")));
    let request = sent(&["--system-prompt", "FIRST-MARK", "--system-prompt", SYS]);
    assert_eq!(system(&request).as_deref(), Some(SYS));
}

#[test]
fn a_blank_replacement_sends_no_system_prompt() {
    for args in [["--system-prompt", ""], ["--system-prompt", " \n "], ["--system-prompt-file", "empty.txt"]] {
        let request = sent(&args);
        assert_eq!(system(&request), None, "{args:?}");
        assert!(reminder(&request).contains(RULES), "{args:?}");
    }
    assert!(system(&sent(&[])).unwrap().contains(DEFAULT));
}

/// 檔案不存在或讀不到：不送請求，也不建立會話。
#[test]
fn a_missing_file_stops_before_any_request() {
    for path in ["gone.txt", "."] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, &["--system-prompt-file", path]);
        assert_eq!(out.status.code(), Some(1), "{path}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(stderr.trim_end(), format!("Error: System prompt file not found: {path}"));
        assert_eq!(stub.received(), 0, "{path}");
        assert!(!sb.path("sessions").exists(), "{path}");
        // 對照：指定存在的檔案時會送出請求並建立會話。
        assert!(run(&sb, port, &["--system-prompt-file", "sys.txt"]).status.success(), "{path}");
        assert!(stub.received() > 0 && sb.path("sessions").exists(), "{path}");
    }
}

fn mcp_sandbox() -> McpSandbox {
    let sb = McpSandbox::new(&[("srv", server(MCP))], &[]);
    write(&sb.path("proj/AGENTS.md"), RULES);
    write(&sb.path("proj/.claude/skills/demo/SKILL.md"), &format!("---\nname: demo\ndescription: {SKILL}\n---\nbody\n"));
    git_init(&sb.path("proj"));
    sb
}

#[test]
fn context_moves_to_the_reminder_without_git_status() {
    let sb = mcp_sandbox();
    sb.print(&["--system-prompt", SYS]);
    let request = sb.requests().remove(0);
    assert_eq!(system(&request).as_deref(), Some(SYS));
    let reminder = reminder(&request);
    for part in [RULES, SKILL, MCP, "- cwd: "] {
        assert!(reminder.contains(part), "沒有 {part}：{reminder}");
    }
    assert_eq!(count(&request, "- git:"), 0, "{reminder}");
}

/// 沒有取代時維持原狀：全部在 system，不在訊息中。
#[test]
fn context_stays_in_the_system_prompt_without_a_replacement() {
    for args in [&[][..], &["--append-system-prompt", APPEND]] {
        let sb = mcp_sandbox();
        sb.print(args);
        let request = sb.requests().remove(0);
        let system = system(&request).unwrap();
        for part in [DEFAULT, RULES, SKILL, MCP, "- cwd: ", "- git:"] {
            assert!(system.contains(part), "{args:?} 沒有 {part}：{system}");
        }
        assert_eq!(system.contains(APPEND), !args.is_empty(), "{args:?}");
        assert_eq!(user_blocks(&request), ["go"], "{args:?}");
    }
}

#[test]
fn a_closing_tag_in_the_project_file_stays_inside_the_reminder() {
    let sb = sandbox();
    write(&sb.path("proj/AGENTS.md"), &format!("{RULES}\n{CLOSE} TAIL-MARK-030\n"));
    let reminder = reminder(&sent_from(&sb, &["--system-prompt", SYS]));
    assert_eq!(reminder.matches(CLOSE).count(), 1, "{reminder}");
    assert!(reminder.contains("TAIL-MARK-030"), "{reminder}");
}

#[test]
fn a_subagent_keeps_its_own_system_prompt() {
    let input = json!({"description": "d", "prompt": "probe", "subagent_type": "default"});
    let call = json!({"type": "tool_use", "id": "toolu_1", "name": "Agent", "input": input});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    let sb = sandbox();
    let out = run(&sb, port, &["--system-prompt", SYS]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(stub.received(), 3, "主會話、子代理、主會話");
    assert!(reminder(&stub.request(1)).contains(RULES));
    let child = stub.request(2);
    assert!(user_blocks(&child).iter().any(|b| b.contains("probe")), "{child:#}");
    let system = system(&child).unwrap();
    assert!(system.contains(RULES) && !system.contains(SYS), "{system}");
    assert_eq!(count(&child, OPEN), 0, "{child:#}");
}

#[test]
fn the_replacement_wins_over_the_agent_prompt() {
    let agents = json!({"reviewer": {"description": "d", "prompt": AGENT}}).to_string();
    let agent = ["--agents", agents.as_str(), "--agent", "reviewer"];
    assert!(system(&sent(&agent)).unwrap().contains(AGENT));
    let request = sent(&[&agent[..], &["--system-prompt", SYS]].concat());
    assert_eq!(system(&request).as_deref(), Some(SYS));
    assert_eq!(count(&request, AGENT), 0, "{request:#}");
}

#[test]
fn the_output_style_moves_to_the_reminder() {
    let sb = sandbox();
    write(&sb.path("home/.claude/output-styles/marked.md"), &format!("---\nname: Marked\ndescription: d\n---\n{STYLE}\n"));
    sb.settings(json!({"outputStyle": "Marked"}));
    let request = sent_from(&sb, &[]);
    assert!(system(&request).unwrap().contains(STYLE));
    assert_eq!(user_blocks(&request), ["go"]);
    let request = sent_from(&sb, &["--system-prompt", SYS]);
    assert_eq!(system(&request).as_deref(), Some(SYS));
    assert!(reminder(&request).contains(STYLE));
}

#[test]
fn bare_mode_sends_only_the_replacement() {
    let request = sent(&["--bare", "--system-prompt", SYS]);
    assert_eq!(system(&request).as_deref(), Some(SYS));
    assert_eq!(user_blocks(&request), ["go"]);
    assert!(system(&sent(&["--bare"])).unwrap().contains("CWD: "));
}

#[test]
fn help_lists_only_the_text_flag() {
    let out = sandbox().command(0, &["--help"]).stdin(Stdio::null()).output().unwrap();
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    let listed = |flag: &str| help.lines().any(|l| l.trim_start().split([' ', '=']).next() == Some(flag));
    assert!(listed("--system-prompt"), "{help}");
    assert!(!listed("--system-prompt-file"), "{help}");
}

fn compact_replies() -> Vec<Reply> {
    let texts = ["END0", "END1", "<summary>SUMMARY-MARK-030</summary>", "END2"];
    texts.iter().map(|t| Reply::Json(vec![text(t)])).collect()
}

fn ask(term: &mut Term, prompt: &str, turn: usize) {
    term.send(&format!("{prompt}\r"));
    term.wait_done(turn);
}

fn compact(term: &mut Term) {
    term.send("/compact\r");
    term.wait("壓縮完成", |s| idle(s) && flat(&s.all()).contains("Compacted(ctrl+o"));
}

/// 所有會話檔的內容。
fn session_files(sb: &Sandbox) -> String {
    let files = std::fs::read_dir(sb.path("sessions")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_file());
    files.map(|p| String::from_utf8_lossy(&std::fs::read(p).unwrap()).into_owned()).collect()
}

/// 互動兩輪、壓縮、再一輪，最後續接一輪：每個請求恰好一份指示檔，會話檔沒有。
#[test]
fn every_request_has_the_reminder_once_and_the_session_does_not_store_it() {
    let sb = sandbox();
    let (stub, port) = Stub::start(compact_replies());
    let mut term = Term::start(&sb, port, SIZE, &["--system-prompt", SYS]);
    ask(&mut term, "first-question", 1);
    ask(&mut term, "second-question", 2);
    let before = session_files(&sb);
    compact(&mut term);
    ask(&mut term, "third-question", 3);
    drop(term);
    assert_eq!(stub.received(), 4);
    let resumed = sent_from(&sb, &["--continue", "--system-prompt", SYS]);

    let mut requests: Vec<Value> = (1..=4).map(|n| stub.request(n)).collect();
    // 前提：第 3 個是帶完整歷史的摘要請求，之後的請求都帶摘要。
    assert!(count(&requests[2], "second-question") > 0 && count(&requests[2], "SUMMARY-MARK-030") == 0);
    requests.push(resumed);
    for (i, request) in requests.iter().enumerate() {
        assert_eq!(system(request).as_deref(), Some(SYS), "第 {} 個請求", i + 1);
        assert_eq!(count(request, RULES), 1, "第 {} 個請求：{request:#}", i + 1);
        assert!(user_blocks(request)[0].contains(RULES), "第 {} 個請求", i + 1);
        assert_eq!(count(request, "SUMMARY-MARK-030") > 0, i >= 3, "第 {} 個請求", i + 1);
    }
    for (stored, question) in [(before, "first-question"), (session_files(&sb), "third-question")] {
        assert!(stored.contains(question), "{stored}");
        assert!(!stored.contains(RULES), "{stored}");
    }
}

/// 壓縮後重新讀取指示檔：下一個請求只有新內容。
#[test]
fn compaction_reloads_the_project_file() {
    let sb = sandbox();
    let (stub, port) = Stub::start(compact_replies());
    let mut term = Term::start(&sb, port, SIZE, &["--system-prompt", SYS]);
    ask(&mut term, "first-question", 1);
    write(&sb.path("proj/AGENTS.md"), "NEW-CONTENT-030");
    ask(&mut term, "second-question", 2);
    compact(&mut term);
    ask(&mut term, "third-question", 3);
    assert_eq!(stub.received(), 4);
    let has = |n: usize, mark: &str| count(&stub.request(n), mark);
    assert_eq!((has(2, RULES), has(2, "NEW-CONTENT-030")), (1, 0), "壓縮前沿用啟動時的內容");
    assert_eq!((has(4, RULES), has(4, "NEW-CONTENT-030")), (0, 1), "壓縮後只有新內容");
}

#[test]
fn interactive_sessions_use_the_same_text() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let mut term = Term::start(&sb, port, SIZE, &["--append-system-prompt", APPEND, "--system-prompt", SYS]);
    term.send("go\r");
    let request = stub.request(1);
    assert_eq!(system(&request), Some(format!("{SYS}\n\n{APPEND}")));
    assert!(reminder(&request).contains(RULES));
}
