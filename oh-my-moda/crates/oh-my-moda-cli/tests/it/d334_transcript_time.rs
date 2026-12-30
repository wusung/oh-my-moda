//! D-334：會話紀錄每筆寫入時間戳（design 表第 4～7 列）。
//!
//! 用 `d217_support` 的 `Sandbox` 與 `Stub`；`stub.request(n)` 從 1 起算。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{bash, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::Value;
use std::path::{Path, PathBuf};

const AUTO: &[&str] = &["--permission-prompts", "auto"];

/// 沙盒內唯一的 `.messages.jsonl`。
fn transcript(sb: &Sandbox) -> PathBuf {
    let mut files: Vec<PathBuf> = std::fs::read_dir(sb.path("sessions"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().map(|e| e == "messages.jsonl").unwrap_or(false))
        .collect();
    files.sort();
    assert_eq!(files.len(), 1, "{files:?}");
    files.remove(0)
}

/// 會話目錄內唯一的 session 記錄（`.json`），回傳其 `id`。
fn session_id(sb: &Sandbox) -> String {
    let mut files: Vec<PathBuf> = std::fs::read_dir(sb.path("sessions"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().map(|e| e == "json").unwrap_or(false))
        .collect();
    files.sort();
    assert_eq!(files.len(), 1, "{files:?}");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&files[0]).unwrap()).unwrap();
    v["id"].as_str().unwrap().to_string()
}

/// 檔案內的全部非空行。
fn lines_of(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// 行的 `timestamp`：必須可被 `parse_from_rfc3339` 解析，並以 `Z` 結尾。
fn stamp_of(line: &str) -> String {
    let v: Value = serde_json::from_str(line).unwrap();
    let ts = v["timestamp"]
        .as_str()
        .expect("行應有字串形式的 timestamp：{line}")
        .to_string();
    chrono::DateTime::parse_from_rfc3339(&ts).expect("timestamp 應為 RFC3339：{ts}");
    assert!(ts.ends_with('Z'), "timestamp 應以 Z 結尾：{ts}");
    ts
}

fn seconds_between(a: &str, b: &str) -> f64 {
    let x = chrono::DateTime::parse_from_rfc3339(a).unwrap();
    let y = chrono::DateTime::parse_from_rfc3339(b).unwrap();
    (y - x).to_std().unwrap().as_secs_f64()
}

/// 第 `n` 個模型請求的 `messages`（用於比對恢復後送給模型的內容）。
fn request_messages(stub: &Stub, n: usize) -> Value {
    stub.request(n)["messages"].clone()
}

/// `-p` 執行到結束（auto 權限，不彈選單）。
fn run_print(sb: &Sandbox, port: u16, args: &[&str]) {
    assert!(
        sb.print(port, &[AUTO, args].concat(), &[]),
        "ommd -p 應成功結束：{args:?}"
    );
}

/// 第 4 列：模型呼叫 bash `sleep 1`，tool_result 與前一筆 assistant 的時間差在 1～10 秒。
#[test]
fn d334_tool_result_after_sleep_1() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Sse(vec![text("Working on it."), bash("t1", "sleep 1")]),
        Reply::Sse(vec![text("done")]),
    ]);
    run_print(&sb, port, &["-p", "go"]);

    let mut assistant_ts: Option<String> = None;
    let mut result_ts: Option<String> = None;
    for line in lines_of(&transcript(&sb)) {
        let v: Value = serde_json::from_str(&line).unwrap();
        match v["type"].as_str() {
            Some("assistant") if assistant_ts.is_none() => assistant_ts = Some(stamp_of(&line)),
            Some("tool_result") => result_ts = Some(stamp_of(&line)),
            _ => {}
        }
    }
    let (Some(a), Some(t)) = (assistant_ts, result_ts) else {
        panic!("缺少 assistant/tool_result 行")
    };
    let diff = seconds_between(&a, &t);
    assert!(
        (1.0..=10.0).contains(&diff),
        "tool_result 應在 assistant 後 1～10 秒，實際 {diff} 秒"
    );
}

/// 第 5 列：同一回應呼叫兩個 bash（第一個 `true`、第二個 `sleep 2`），兩筆 tool_result 時間差至少 1.5 秒。
#[test]
fn d334_two_tool_results_spaced_by_sleep_2() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Sse(vec![text("go"), bash("t1", "true"), bash("t2", "sleep 2")]),
        Reply::Sse(vec![text("done")]),
    ]);
    run_print(&sb, port, &["-p", "go"]);

    let mut result_ts = Vec::new();
    for line in lines_of(&transcript(&sb)) {
        let v: Value = serde_json::from_str(&line).unwrap();
        if v["type"].as_str() == Some("tool_result") {
            result_ts.push(stamp_of(&line));
        }
    }
    assert!(result_ts.len() >= 2, "應有兩筆 tool_result");
    let diff = seconds_between(&result_ts[0], &result_ts[1]);
    assert!(diff >= 1.5, "兩筆 tool_result 時間差應 ≥ 1.5 秒，實際 {diff} 秒");
}

/// 第 6 列：`--resume` 後舊行逐字不變；`--fork-session` 新檔的舊行保留原時間戳。
#[test]
fn d334_resume_and_fork_keep_old_lines() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Sse(vec![text("first-reply")]),
        Reply::Sse(vec![text("again-reply")]),
        Reply::Sse(vec![text("fork-reply")]),
    ]);
    run_print(&sb, port, &["-p", "first"]);
    let before_path = transcript(&sb);
    let before = std::fs::read_to_string(&before_path).unwrap();

    // --resume 後再問一次：舊行必須是新檔的開頭，逐字相同
    assert!(sb.print(port, &["--continue", "-p", "again"], &[]));
    let _ = request_messages(&stub, 2);
    let after = std::fs::read_to_string(&transcript(&sb)).unwrap();
    assert!(
        after.starts_with(&before),
        "resume 後舊行不得改寫；\n前：{before}\n後：{after}"
    );

    // --fork-session：新檔的舊行保留原時間戳（逐字出現）
    let id = session_id(&sb);
    assert!(sb.print(port, &["--resume", &id, "--fork-session", "-p", "forked"], &[]));
    let _ = request_messages(&stub, 3);
    let all: Vec<PathBuf> = std::fs::read_dir(sb.path("sessions"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().map(|e| e == "messages.jsonl").unwrap_or(false))
        .collect();
    let forked = all
        .iter()
        .find(|p| p != &before_path)
        .expect("應產生分叉後的新紀錄檔");
    let forked_text = std::fs::read_to_string(forked).unwrap();
    for line in before.lines() {
        assert!(
            forked_text.lines().any(|l| l == line),
            "forked 紀錄應保留原行：{line}"
        );
    }
}

/// 第 7 列：同一份紀錄複製成兩份，一份把每行的 `timestamp` 移除，各自恢復並問同一句，
/// 兩次請求的 `messages` 完全相同。
#[test]
fn d334_stripped_timestamps_send_same_messages() {
    let ask = "same question";

    // 沙盒 A：原始紀錄（含 timestamp）。
    let sb_a = Sandbox::new();
    let (stub_a, port_a) = Stub::start(vec![Reply::Sse(vec![text("hello-reply")])]);
    run_print(&sb_a, port_a, &["-p", "hello"]);
    let original = std::fs::read_to_string(&transcript(&sb_a)).unwrap();

    // 沙盒 B：同一份紀錄，每行移除 timestamp。
    let sb_b = Sandbox::new();
    let (stub_b, port_b) = Stub::start(vec![Reply::Sse(vec![text("hello-reply")])]);
    run_print(&sb_b, port_b, &["-p", "hello"]);
    let stripped: String = original
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            match trimmed.rfind(",\"timestamp\":\"") {
                Some(pos) if trimmed.ends_with('}') => format!("{}}}", &trimmed[..pos]),
                None => trimmed.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let path_b = transcript(&sb_b);
    std::fs::write(&path_b, &stripped).unwrap();

    // 各自恢復並問同一句；比對第 2 個請求的 messages。
    assert!(sb_a.print(port_a, &["--continue", "-p", ask], &[]));
    let messages_a = request_messages(&stub_a, 2);
    assert!(sb_b.print(port_b, &["--continue", "-p", ask], &[]));
    let messages_b = request_messages(&stub_b, 2);
    assert_eq!(
        messages_a, messages_b,
        "移除 timestamp 前後，送給模型的 messages 應完全相同"
    );
}
