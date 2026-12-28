//! SA-040（REQ-040「恢復」語義）：`--from-pr` 找到會話後與 `--resume <uuid>` 相同，載入對話並呼叫模型。
//! 模型請求由本機 stub 接收；請求內容以 JSON 字串檢查標記是否出現。

use crate::d214_support::stub::Stub;
use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::{Duration, Instant};

const UUID: &str = "123e4567-e89b-12d3-a456-426655440040";
const FIRST: &str = "FIRST-MARK";
const SECOND: &str = "SECOND-MARK";

fn run(sb: &Sandbox, port: u16, args: &[&str], stdin: Option<&str>) -> Output {
    let mut child = sb
        .command(port, args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    if let Some(text) = stdin {
        pipe.write_all(text.as_bytes()).unwrap();
    }
    drop(pipe);
    child.wait_with_output().unwrap()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn code(out: &Output) -> Option<i32> {
    out.status.code()
}

/// 最後一個請求的完整 JSON 文字（含歷史 messages 與本次提問）。
fn last_request(stub: &Stub) -> String {
    serde_json::to_string(stub.requests().last().expect("沒有模型請求")).unwrap()
}

/// 先以 `--session-id <UUID> --pr 123` 建立並標記會話，之後的 `--from-pr` 才會找到它。
fn tag_session(sb: &Sandbox, port: u16) {
    let out = run(sb, port, &["--session-id", UUID, "--pr", "123", "-p", FIRST], None);
    assert_eq!(code(&out), Some(0), "{}", stderr(&out));
}

/// 會話目錄內所有檔案的內容快照（相對於目錄的路徑 → 位元組）。
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                todo.push(path);
            } else {
                out.insert(path.clone(), std::fs::read(&path).unwrap());
            }
        }
    }
    out
}

fn is_messages(path: &Path) -> bool {
    path.to_string_lossy().ends_with(".messages.jsonl")
}

#[test]
fn from_pr_resumes_history_and_calls_model() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    tag_session(&sb, port);
    let before = stub.requests().len();

    let out = run(&sb, port, &["--from-pr", "123", "-p", SECOND], None);
    assert_eq!(code(&out), Some(0), "{}", stderr(&out));
    assert!(stderr(&out).contains(&format!("Session: {UUID} (loaded)")), "{}", stderr(&out));
    assert_eq!(stub.requests().len(), before + 1, "應恰好一個模型請求");
    let req = last_request(&stub);
    assert!(req.contains(FIRST) && req.contains(SECOND), "{req}");
    assert_eq!(stdout(&out).trim(), "END", "stdout 應只有模型回覆");
    assert!(!stdout(&out).contains("Print output"));
}

/// AC-040-03：以 PR URL 查詢，結果與數字查詢相同。
#[test]
fn from_pr_url_query_resumes_same_session() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    tag_session(&sb, port);
    let before = stub.requests().len();

    let out = run(&sb, port, &["--from-pr", "https://github.com/foo/bar/pull/123", "-p", SECOND], None);
    assert_eq!(code(&out), Some(0), "{}", stderr(&out));
    assert_eq!(stub.requests().len(), before + 1);
    let req = last_request(&stub);
    assert!(req.contains(FIRST) && req.contains(SECOND), "{req}");
}

/// `--fork-session`：產生新的會話；原會話的 messages 檔內容不變。
#[test]
fn from_pr_fork_session_keeps_original_messages() {
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(vec![]);
    tag_session(&sb, port);
    let sessions = sb.path("sessions");
    let before = snapshot(&sessions);
    let originals: Vec<&PathBuf> = before.keys().filter(|p| is_messages(p)).collect();
    assert!(!originals.is_empty(), "原會話應有 messages 檔");

    let out = run(&sb, port, &["--from-pr", "123", "--fork-session", "-p", SECOND], None);
    assert_eq!(code(&out), Some(0), "{}", stderr(&out));
    let after = snapshot(&sessions);
    for path in originals {
        assert_eq!(after.get(path), before.get(path), "原會話 {} 不應改變", path.display());
    }
    assert!(
        after.keys().any(|p| is_messages(p) && !before.contains_key(p)),
        "fork 應寫入新的會話 messages 檔"
    );
}

/// 找不到會話：結束碼 1，且不發送模型請求。
#[test]
fn from_pr_missing_session_exits_1_without_request() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);

    let out = run(&sb, port, &["--from-pr", "999", "-p", SECOND], None);
    assert_eq!(code(&out), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("No session found for PR identifier"), "{}", stderr(&out));
    assert!(stub.requests().is_empty(), "不應有模型請求");
}

/// 裁決 3：與持久化及其他會話選項併用 → 結束碼 2，且不發送模型請求。
#[test]
fn from_pr_conflicts_exit_2_without_request() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    let session_flag = format!("--session-id={UUID}");
    let cases: [(&str, &str); 6] = [
        ("--resume=123e4567-e89b-12d3-a456-426655440041", "--from-pr and --resume cannot be used together"),
        ("--continue", "--from-pr and --continue cannot be used together"),
        (session_flag.as_str(), "--from-pr and --session-id cannot be used together"),
        ("--cloud=x", "--from-pr and --cloud cannot be used together"),
        ("--teleport=x", "--from-pr and --teleport cannot be used together"),
        ("--no-session-persistence", "--from-pr requires session persistence"),
    ];
    for (flag, expect) in cases {
        let out = run(&sb, port, &["--from-pr", "123", flag, "-p", SECOND], None);
        assert_eq!(code(&out), Some(2), "{flag}: {}", stderr(&out));
        assert!(stderr(&out).contains(expect), "{flag}: {}", stderr(&out));
    }
    assert!(stub.requests().is_empty(), "併用錯誤不應有模型請求");
}

/// stdin 非終端、不帶 prompt：與 `--resume` 相同，stdin 內容作為提問。
#[test]
fn from_pr_reads_prompt_from_stdin_like_resume() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    tag_session(&sb, port);
    let before = stub.requests().len();

    let out = run(&sb, port, &["--from-pr", "123"], Some(&format!("{SECOND}\n")));
    assert_eq!(code(&out), Some(0), "{}", stderr(&out));
    assert_eq!(stub.requests().len(), before + 1);
    let req = last_request(&stub);
    assert!(req.contains(FIRST) && req.contains(SECOND), "{req}");
}

/// 互動模式：`--from-pr 123` 進入輸入列，送出的提問請求中含前次對話。
#[test]
fn from_pr_interactive_continues_restored_session() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    tag_session(&sb, port);

    let mut term = Term::start(&sb, port, (80, 24), &["--from-pr", "123"]);
    term.send(&format!("{SECOND}\r"));
    let deadline = Instant::now() + Duration::from_secs(20);
    while stub.requests().len() < 2 {
        assert!(Instant::now() < deadline, "互動模式沒有送出模型請求");
        std::thread::sleep(Duration::from_millis(20));
    }
    let req = last_request(&stub);
    assert!(req.contains(FIRST) && req.contains(SECOND), "{req}");
}
