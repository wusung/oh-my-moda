//! SA-346（REQ-309 FR-309-19）：子代理給出最終回答時執行 `SubagentStop`，主會話仍執行 `Stop`。
//!
//! hook 把收到的輸入附加到檔案，以輸入份數與內容判斷是否執行；每個「沒有執行」
//! 都有只差一個條件、會執行的對照。hook 設在 settings 的 `hooks.SubagentStop`。

use crate::sa381_agent_files::{is_sub, read_request, text, write_file, Run, SENTINEL};
use crate::sa392_agent_hooks::{Case, delegate, read, one_read, sub_saw};
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const REASON: &str = "BLOCKED-346";
const CTX: &str = "CTX-346";

/// settings 的 `hooks.SubagentStop`；`matcher` 依案子而定（空字串符合全部代理類型）。
fn subagent_stop(matcher: &str, command: &str) -> Value {
    json!({"SubagentStop": [{"matcher": matcher, "hooks": [{"type": "command", "command": command}]}]})
}

/// 記錄輸入到 `home/name`；第 1 次回 `first` 檔案內容，之後回 `{}`。
fn record_then_file(case: &Case, name: &str, first: &PathBuf) -> String {
    let path = case.home.path().join(name);
    let file = path.display();
    let first_disp = first.display();
    format!(
        "cat >> {file}; n=$(wc -l < {file}); if [ \"$n\" = 1 ]; then cat {first_disp}; else echo {{}}; fi",
    )
}

/// 兩個事件都設 hook：SubagentStop 記到 `sub-stop`，Stop 記到 `stop`，皆第 1 次放行。
fn both_hooks(case: &mut Case) -> (String, String) {
    let sub_cmd = case.record("sub-stop", "");
    let stop_cmd = case.record("stop", "");
    case.settings = json!({
        "hooks": {
            "SubagentStop": [{"matcher": "", "hooks": [{"type": "command", "command": sub_cmd}]}],
            "Stop": [{"matcher": "Read", "hooks": [{"type": "command", "command": stop_cmd}]}],
        }
    });
    (sub_cmd, stop_cmd)
}

/// `start_stub` 的變體：子代理請求（系統提示含 SENTINEL）回 HTTP 400，其餘依 script 回 200。
fn start_stub_subagent_400(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let script = Mutex::new(script.into_iter());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (status, body) = match read_request(&mut stream) {
                Some(req) => {
                    sink.lock().unwrap().push(req.clone());
                    if req.to_string().contains(SENTINEL) {
                        ("400 Bad Request", "{}".to_string())
                    } else {
                        ("200 OK", script.lock().unwrap().next().unwrap_or_else(|| text("(script exhausted)")).to_string())
                    }
                }
                None => ("404 Not Found", "{}".to_string()),
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.flush();
        }
    });
    (port, requests)
}

#[test]
fn sa346_subagent_and_main_each_run_own_event() {
    let mut case = Case::new();
    both_hooks(&mut case);
    let run = case.run(&[], vec![delegate("a1", "zt"), read("r1"), text("sub-end"), text("end")]);
    assert_eq!(case.inputs("sub-stop").len(), 1, "stderr={}", run.stderr);
    assert_eq!(case.inputs("stop").len(), 1, "stderr={}", run.stderr);
    let sub = &case.inputs("sub-stop")[0];
    assert_eq!(sub["hook_event_name"], "SubagentStop", "{sub:?}");
    assert_eq!(sub["agent_type"], "zt", "{sub:?}");
    assert!(
        sub["agent_id"].as_str().is_some_and(|id| !id.is_empty()),
        "{sub:?}"
    );
    assert_eq!(sub["last_assistant_message"], "sub-end", "{sub:?}");
    assert_eq!(sub["stop_hook_active"], false, "{sub:?}");
    let tp = sub["transcript_path"].as_str().unwrap();
    let atp = sub["agent_transcript_path"].as_str().unwrap();
    assert!(!tp.is_empty() && !atp.is_empty() && tp != atp, "{sub:?}");
    assert!(std::path::Path::new(tp).exists(), "{tp}");
    assert!(std::path::Path::new(atp).exists(), "{atp}");
    let stop = &case.inputs("stop")[0];
    assert_eq!(stop["hook_event_name"], "Stop", "{stop:?}");
    assert_eq!(stop["last_assistant_message"], "end", "{stop:?}");
    assert!(stop.get("agent_id").is_none(), "{stop:?}");
    assert!(stop.get("agent_type").is_none(), "{stop:?}");
    assert!(stop.get("agent_transcript_path").is_none(), "{stop:?}");
    assert!(sub_saw(&run, "zt", "INPUT-392"), "stderr={}", run.stderr);
}

#[test]
fn sa346_no_subagent_no_subagent_stop() {
    let mut case = Case::new();
    both_hooks(&mut case);
    let run = case.run(&[], vec![read("r1"), text("end")]);
    assert_eq!(case.inputs("stop").len(), 1, "stderr={}", run.stderr);
    assert_eq!(case.inputs("sub-stop").len(), 0, "stderr={}", run.stderr);
    assert!(run.success);
}

#[test]
fn sa346_input_fields_first_time_not_active() {
    let mut case = Case::new();
    both_hooks(&mut case);
    let run = case.run(&[], vec![delegate("a1", "zt"), read("r1"), text("sub-end"), text("end")]);
    let sub = &case.inputs("sub-stop")[0];
    for key in [
        "hook_event_name",
        "session_id",
        "cwd",
        "stop_hook_active",
        "last_assistant_message",
        "agent_id",
        "agent_type",
        "transcript_path",
        "agent_transcript_path",
    ] {
        assert!(sub.get(key).is_some(), "缺欄位 {key}: {sub:?}");
    }
    assert_eq!(sub["stop_hook_active"], false);
    assert_eq!(sub["agent_type"], "zt");
    let tp = sub["transcript_path"].as_str().unwrap();
    let atp = sub["agent_transcript_path"].as_str().unwrap();
    assert_ne!(tp, atp);
    assert!(std::path::Path::new(tp).exists());
    assert!(std::path::Path::new(atp).exists());
    // 主會話的 Stop 輸入不帶子代理欄位
    let stop = &case.inputs("stop")[0];
    assert!(stop.get("agent_id").is_none());
    assert!(stop.get("agent_type").is_none());
    assert!(stop.get("agent_transcript_path").is_none());
    assert!(run.success);
}

#[test]
fn sa346_block_then_allow() {
    let mut case = Case::new();
    write_file(
        &case.home.path().join("block.json"),
        &json!({"decision": "block", "reason": REASON}).to_string(),
    );
    let sub_cmd = record_then_file(&case, "sub-stop", &case.home.path().join("block.json"));
    case.settings = json!({"hooks": subagent_stop("", &sub_cmd)});
    let run = case.run(
        &[],
        vec![
            delegate("a1", "zt"),
            read("r1"),
            text("sub-end"),
            text("after-block"),
            text("end"),
        ],
    );
    let inputs = case.inputs("sub-stop");
    assert_eq!(inputs.len(), 2, "{inputs:?}");
    assert_eq!(inputs[0]["stop_hook_active"], false, "{inputs:?}");
    assert_eq!(inputs[1]["stop_hook_active"], true, "{inputs:?}");
    // 理由送給子代理模型：第二個子代理請求附上回饋
    assert!(
        run.requests[2..].iter().any(|r| is_sub(r) && r.to_string().contains(REASON)),
        "stderr={}", run.stderr
    );
    assert_eq!(
        run.requests.iter().filter(|r| is_sub(r)).count(),
        3,
        "stderr={}", run.stderr
    );
}

#[test]
fn sa346_additional_context_then_allow() {
    let mut case = Case::new();
    write_file(
        &case.home.path().join("ctx.json"),
        &json!({"hookSpecificOutput": {"hookEventName": "SubagentStop", "additionalContext": CTX}}).to_string(),
    );
    let sub_cmd = record_then_file(&case, "sub-stop", &case.home.path().join("ctx.json"));
    case.settings = json!({"hooks": subagent_stop("", &sub_cmd)});
    let run = case.run(
        &[],
        vec![
            delegate("a1", "zt"),
            read("r1"),
            text("sub-end"),
            text("after-ctx"),
            text("end"),
        ],
    );
    let inputs = case.inputs("sub-stop");
    assert_eq!(inputs.len(), 2, "{inputs:?}");
    assert_eq!(inputs[1]["stop_hook_active"], true, "{inputs:?}");
    assert!(
        run.requests[2..].iter().any(|r| is_sub(r) && r.to_string().contains(CTX)),
        "stderr={}", run.stderr
    );
    assert_eq!(
        run.requests.iter().filter(|r| is_sub(r)).count(),
        3,
        "stderr={}", run.stderr
    );
}

#[test]
fn sa346_exit_2_then_allow() {
    let mut case = Case::new();
    write_file(
        &case.home.path().join("exit2.json"),
        &json!({"decision": "block", "reason": "EXIT2-346"}).to_string(),
    );
    let sub_stop_path = case.home.path().join("sub-stop");
    let exit2_path = case.home.path().join("exit2.json");
    let sub_stop = sub_stop_path.display();
    let exit2 = exit2_path.display();
    let sub_cmd = format!(
        "cat >> {sub_stop}; n=$(wc -l < {sub_stop}); if [ \"$n\" = 1 ]; then cat {exit2}; exit 2; else echo {{}}; fi",
    );
    case.settings = json!({"hooks": subagent_stop("", &sub_cmd)});
    let run = case.run(
        &[],
        vec![
            delegate("a1", "zt"),
            read("r1"),
            text("sub-end"),
            text("after-exit2"),
            text("end"),
        ],
    );
    let inputs = case.inputs("sub-stop");
    assert_eq!(inputs.len(), 2, "{inputs:?}");
    assert_eq!(inputs[1]["stop_hook_active"], true, "{inputs:?}");
    assert!(
        run.requests[2..].iter().any(|r| is_sub(r) && r.to_string().contains("EXIT2-346")),
        "stderr={}", run.stderr
    );
    assert_eq!(
        run.requests.iter().filter(|r| is_sub(r)).count(),
        3,
        "stderr={}", run.stderr
    );
}

#[test]
fn sa346_allow_only_no_extra_request() {
    let mut case = Case::new();
    let sub_cmd = case.record("sub-stop", "; echo {}");
    case.settings = json!({"hooks": subagent_stop("", &sub_cmd)});
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("sub-stop").len(), 1, "stderr={}", run.stderr);
    assert_eq!(
        run.requests.iter().filter(|r| is_sub(r)).count(),
        2,
        "放行時子代理有 read 與 text 兩個請求；stderr={}", run.stderr
    );
}

#[test]
fn sa346_continue_false_with_block_ends_subagent() {
    let mut case = Case::new();
    write_file(
        &case.home.path().join("end.json"),
        &json!({
            "continue": false,
            "decision": "block",
            "reason": REASON,
            "stopReason": "SR-346"
        }).to_string(),
    );
    let sub_stop_path = case.home.path().join("sub-stop");
    let end_path = case.home.path().join("end.json");
    let sub_stop = sub_stop_path.display();
    let end = end_path.display();
    let sub_cmd = format!("cat >> {sub_stop}; cat {end}");
    case.settings = json!({"hooks": subagent_stop("", &sub_cmd)});
    let run = case.run(&[], vec![delegate("a1", "zt"), read("r1"), text("sub-end"), text("end")]);
    assert_eq!(case.inputs("sub-stop").len(), 0, "hook 只輸出不記錄輸入；stderr={}", run.stderr);
    // 主會話收到子代理的回答並正常結束
    assert!(
        run.requests.iter().any(|r| !is_sub(r) && r.to_string().contains("sub-end")),
        "stderr={}", run.stderr
    );
    assert_eq!(
        run.requests.iter().filter(|r| is_sub(r)).count(),
        2,
        "stderr={}", run.stderr
    );
    // 主會話收到子代理的回答並正常結束
    assert!(
        run.requests.iter().any(|r| !is_sub(r) && r.to_string().contains("sub-end")),
        "stderr={}", run.stderr
    );
    assert!(run.success);
}

#[test]
fn sa346_always_block_hits_cap() {
    let mut case = Case::new();
    write_file(
        &case.home.path().join("block.json"),
        &json!({"decision": "block", "reason": REASON}).to_string(),
    );
    let sub_cmd = format!(
        "cat >> {}; cat {}",
        case.home.path().join("sub-stop").display(),
        case.home.path().join("block.json").display(),
    );
    case.settings = json!({"hooks": subagent_stop("", &sub_cmd)});
    let mut script = vec![delegate("a1", "zt")];
    script.extend(std::iter::repeat(text("sub-end")).take(9));
    script.push(text("end"));
    let run = case.run(&[], script);
    let inputs = case.inputs("sub-stop");
    assert_eq!(inputs.len(), 9, "{inputs:?}");
    assert!(
        run.stderr.contains("SubagentStop hook blocked the stop"),
        "stderr={}", run.stderr
    );
    assert!(run.success);
}

#[test]
fn sa346_matcher_does_not_run_for_other() {
    matcher_count("other", 0);
}

#[test]
fn sa346_matcher_runs_for_zt() {
    matcher_count("zt", 1);
}

#[test]
fn sa346_matcher_runs_for_regex() {
    matcher_count("z.*", 1);
}

#[test]
fn sa346_matcher_runs_for_empty() {
    matcher_count("", 1);
}

fn matcher_count(matcher: &str, want: usize) {
    let mut case = Case::new();
    let sub_cmd = case.record("sub-stop", "");
    case.settings = json!({"hooks": subagent_stop(matcher, &sub_cmd)});
    let run = case.run(&[], one_read());
    assert_eq!(
        case.inputs("sub-stop").len(),
        want,
        "matcher={matcher}; stderr={}", run.stderr
    );
}

#[test]
fn sa346_main_session_runs_stop_not_subagent_stop() {
    let mut case = Case::new();
    both_hooks(&mut case);
    let run = case.run(&["--agent", "zt"], vec![read("r1"), text("end")]);
    assert_eq!(case.inputs("stop").len(), 1, "stderr={}", run.stderr);
    assert_eq!(case.inputs("sub-stop").len(), 0, "stderr={}", run.stderr);
    let stop = &case.inputs("stop")[0];
    assert!(stop.get("agent_id").is_none(), "{stop:?}");
    assert!(stop.get("agent_type").is_none(), "{stop:?}");
    assert!(run.success);
}

#[test]
fn sa346_subagent_http_400_no_subagent_stop() {
    let mut case = Case::new();
    let sub_cmd = case.record("sub-stop", "");
    case.settings = json!({"hooks": subagent_stop("", &sub_cmd)});
    let (port, requests) = start_stub_subagent_400(vec![delegate("a1", "zt")]);
    assert!(
        requests.lock().unwrap().iter().any(is_sub),
        "子代理真的送出過請求"
    );
    let mut cmd = case.command(&["-p", "go", "--output-format", "stream-json"], port);
    let out = cmd.output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(case.inputs("sub-stop").len(), 0, "子代理請求失敗時不執行 SubagentStop；stderr={stderr}");
    // 主會話收到失敗結果後仍會再送一次請求
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("(script exhausted)"), "stderr={stderr}");
}
