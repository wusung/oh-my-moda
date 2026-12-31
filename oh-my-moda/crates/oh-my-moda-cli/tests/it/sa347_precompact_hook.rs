//! SA-347 批次 6（REQ-309 FR-309-20、REQ-310 FR-310-12）：`PreCompact` hook 的端到端測試（`-p` 路徑）。
//!
//! 環境與 stub 沿用 `sa347_autocompact`。每個「沒有發生」的斷言都有只差一個條件的對照。
#![cfg(unix)]

use crate::sa347_autocompact::{
    Env, Run, SESSION, Stub, http_error, is_summary_request, read_call, second_turn_after, stderr, stdout, text, text_usage,
};
use serde_json::{Value, json};

const BLOCKED: &str = "Compaction blocked by PreCompact hook:";
const THRASHING: &str = "Autocompact is thrashing";
/// 三種擋下的寫法：（命令, `onFailure`）。
const BLOCKS: [(&str, Option<&str>); 3] = [
    (r#"echo '{"decision":"block","reason":"WHY-347"}'"#, None),
    ("echo WHY-347 >&2; exit 2", None),
    ("echo WHY-347 >&2; exit 1", Some("block")),
];

/// 設定一個 `PreCompact` hook：先把輸入記到 `payload.jsonl`，再執行 `command`。
fn hook(env: &Env, matcher: Option<&str>, command: &str, on_failure: Option<&str>) {
    let record = env.project.path().join("payload.jsonl");
    let mut hook = json!({"type": "command", "command": format!("cat >> '{0}'; echo >> '{0}'; {command}", record.display())});
    if let Some(value) = on_failure {
        hook["onFailure"] = json!(value);
    }
    let mut group = json!({"hooks": [hook]});
    if let Some(matcher) = matcher {
        group["matcher"] = json!(matcher);
    }
    let dir = env.project.path().join(".claude");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("settings.json"), json!({"hooks": {"PreCompact": [group]}}).to_string()).unwrap();
}

/// hook 收到的輸入，每次執行一筆。
fn payloads(env: &Env) -> Vec<Value> {
    let text = std::fs::read_to_string(env.project.path().join("payload.jsonl")).unwrap_or_default();
    text.lines().filter(|line| !line.is_empty()).map(|line| serde_json::from_str(line).unwrap()).collect()
}

/// 第一回合用量 168,000（超過門檻 167,000），第二回合送出前觸發自動壓縮。
fn over_threshold(env: &Env, script: Vec<Value>) -> Run {
    second_turn_after(env, 168_000, &[], &[], script)
}

fn summary() -> Value {
    text("<summary>SUMMARY-347</summary>")
}

/// `/compact`，不檢查結束碼。
fn compact(env: &Env, command: &str, script: Vec<Value>) -> Run {
    env.run(&["-p", command, "--session-id", SESSION], &[], Stub::new(script))
}

/// 照常壓縮：第 1 個是摘要請求，第 2 個是主請求。
#[track_caller]
fn assert_compacted(run: &Run) {
    assert_eq!(run.requests.len(), 2, "stderr: {}", stderr(run));
    assert!(is_summary_request(&run.requests[0]) && !is_summary_request(&run.requests[1]));
}

#[test]
fn auto_block_keeps_the_full_history() {
    for (command, on_failure) in BLOCKS {
        let env = Env::new();
        hook(&env, None, command, on_failure);
        let run = over_threshold(&env, vec![text("A2")]);
        assert_eq!(run.requests.len(), 1, "{command}: {}", stderr(&run));
        assert!(!is_summary_request(&run.requests[0]), "{command}");
        assert!(run.requests[0].to_string().contains("first-turn-question"), "{command}");
        let err = stderr(&run);
        assert!(err.contains(BLOCKED) && err.contains("WHY-347"), "{command}: {err}");
    }
}

/// 上一項的對照。
#[test]
fn auto_without_a_decision_compacts() {
    for (command, failed) in [("exit 0", false), ("echo WHY-347 >&2; exit 1", true)] {
        let env = Env::new();
        hook(&env, None, command, None);
        let run = over_threshold(&env, vec![summary(), text("A2")]);
        assert_compacted(&run);
        let err = stderr(&run);
        assert_eq!(err.contains("PreCompact hook failed"), failed, "{command}: {err}");
        assert!(!err.contains(BLOCKED), "{command}: {err}");
        assert_eq!(payloads(&env).len(), 1, "{command}");
    }
}

#[test]
fn matcher_selects_the_trigger() {
    let env = Env::new();
    hook(&env, Some("manual"), "exit 2", None);
    assert_compacted(&over_threshold(&env, vec![summary(), text("A2")]));
    assert!(payloads(&env).is_empty());

    let env = Env::new();
    hook(&env, Some("auto"), "exit 2", None);
    let run = over_threshold(&env, vec![text("A2")]);
    assert_eq!(run.requests.len(), 1, "stderr: {}", stderr(&run));
    assert_eq!(payloads(&env).len(), 1);
}

#[test]
fn payload_fields() {
    let env = Env::new();
    hook(&env, None, "exit 0", None);
    assert_compacted(&over_threshold(&env, vec![summary(), text("A2")]));
    let run = compact(&env, "/compact FOO", vec![summary()]);
    assert_eq!(run.requests.len(), 1, "stderr: {}", stderr(&run));

    let got = payloads(&env);
    assert_eq!(got.len(), 2, "{got:?}");
    for input in &got {
        assert_eq!(input["hook_event_name"], "PreCompact");
        assert_eq!(input["session_id"], SESSION);
        for key in ["permission_mode", "cwd", "transcript_path"] {
            assert!(input[key].as_str().is_some_and(|value| !value.is_empty()), "{key}: {input}");
        }
        assert!(input.get("agent_id").is_none() && input.get("agent_type").is_none(), "{input}");
    }
    assert_eq!(got[0]["trigger"], "auto");
    assert_eq!(got[0].get("custom_instructions"), Some(&Value::Null));
    assert_eq!((&got[1]["trigger"], &got[1]["custom_instructions"]), (&json!("manual"), &json!("FOO")));
}

#[test]
fn plain_text_joins_the_summary_instructions() {
    let env = Env::new();
    hook(&env, None, "echo HKTEXT", None);
    let run = over_threshold(&env, vec![summary(), text("A2")]);
    assert_compacted(&run);
    let sent = run.requests[0].to_string();
    assert!(sent.contains("Additional Instructions:") && sent.contains("HKTEXT"), "{sent}");
    assert!(!run.requests[1].to_string().contains("HKTEXT"));

    let run = compact(&env, "/compact FOO-347", vec![summary()]);
    let sent = run.requests[0].to_string();
    let (typed, added) = (sent.find("FOO-347").unwrap(), sent.find("HKTEXT").unwrap());
    assert!(typed < added, "使用者的指示要在前面：{sent}");
}

#[test]
fn json_output_is_not_added() {
    let env = Env::new();
    let output = r#"{"continue":false,"systemMessage":"SYS-347","hookSpecificOutput":{"hookEventName":"PreCompact","additionalContext":"CTX-347"}}"#;
    hook(&env, None, &format!("echo '{output}'"), None);
    let run = over_threshold(&env, vec![summary(), text("A2")]);
    assert_compacted(&run);
    assert_eq!(payloads(&env).len(), 1);
    let all = format!("{:?}{}{}", run.requests, stdout(&run), stderr(&run));
    assert!(!all.contains("SYS-347") && !all.contains("CTX-347"), "{all}");
}

#[test]
fn manual_block_sends_nothing() {
    let env = Env::new();
    hook(&env, None, "echo WHY-347 >&2; exit 2", None);
    env.print("first-turn-question", &[], &[], vec![text("A1")]);
    let run = compact(&env, "/compact", vec![summary()]);
    assert!(run.requests.is_empty(), "{:?}", run.requests);
    let out = stdout(&run);
    assert!(out.contains(BLOCKED) && out.contains("WHY-347"), "stdout: {out}\nstderr: {}", stderr(&run));

    // 對話不變；拿掉 hook 之後可以壓縮。
    let run = env.print("second-turn-question", &[], &[], vec![text("A2")]);
    assert!(run.requests[0].to_string().contains("first-turn-question"));
    std::fs::remove_file(env.project.path().join(".claude/settings.json")).unwrap();
    let run = compact(&env, "/compact", vec![summary()]);
    assert_eq!(run.requests.len(), 1, "stderr: {}", stderr(&run));
}

#[test]
fn no_conversation_does_not_run_the_hook() {
    let env = Env::new();
    hook(&env, None, "exit 2", None);
    let run = compact(&env, "/compact", vec![]);
    assert!(stdout(&run).contains("Error: No messages to compact"), "stdout: {}", stdout(&run));
    assert!(payloads(&env).is_empty());

    // 對照：有對話之後，同一個 hook 會執行。
    env.print("first-turn-question", &[], &[], vec![text("A1")]);
    compact(&env, "/compact", vec![]);
    assert_eq!(payloads(&env).len(), 1);
}

#[test]
fn overflow_block_fails_the_turn() {
    let overflow = || http_error(400, "prompt is too long: 250000 tokens > 200000 maximum");
    for (command, requests, code) in [("echo WHY-347 >&2; exit 2", 1, 1), ("exit 0", 3, 0)] {
        let env = Env::new();
        hook(&env, None, command, None);
        env.print("first-turn-question", &[], &[], vec![text_usage("A1", 100, 1)]);
        let args = ["-p", "second-turn-question", "--session-id", SESSION];
        let run = env.run(&args, &[], Stub::new(vec![overflow(), summary(), text("A2")]));
        let err = stderr(&run);
        assert_eq!((run.requests.len(), run.out.status.code()), (requests, Some(code)), "{command}: {err}");
        assert_eq!(err.contains("Prompt is too long"), code == 1, "{command}: {err}");
        assert_eq!(err.contains("WHY-347"), code == 1, "{command}: {err}");
        assert_eq!(payloads(&env)[0]["trigger"], "auto");
    }
}

#[test]
fn repeated_blocks_do_not_count_as_thrashing() {
    let start = || {
        let env = Env::new();
        // 每次讀不同的檔案：連續相同的呼叫會被判定為沒有進展。
        let read = |i: usize| {
            let path = env.project.path().join(format!("file-{i}.txt"));
            std::fs::write(&path, "x").unwrap();
            read_call(&path.to_string_lossy(), 168_000)
        };
        let reads: Vec<Value> = (0..5).map(read).collect();
        env.print("first-turn-question", &[], &[], vec![text_usage("A1", 100, 1)]);
        (env, reads)
    };
    let args = ["-p", "second-turn-question", "--session-id", SESSION];

    let (env, mut script) = start();
    hook(&env, None, "exit 2", None);
    script.push(text("A2"));
    let run = env.run(&args, &[], Stub::new(script));
    let err = stderr(&run);
    assert!(run.out.status.success(), "{err}");
    assert!(!run.requests.iter().any(is_summary_request));
    assert_eq!(payloads(&env).len(), 5, "{err}");
    assert_eq!(err.matches(BLOCKED).count(), 1, "同一回合相同的訊息只顯示一次：{err}");
    assert!(!err.contains(THRASHING), "{err}");

    // 對照：沒有 hook，每次壓縮後又立刻達到門檻 → 判定為反覆壓縮。
    let (env, reads) = start();
    let script = reads.into_iter().flat_map(|read| [read, summary()]).collect();
    let run = env.run(&args, &[], Stub::new(script));
    assert!(!run.out.status.success());
    assert!(stderr(&run).contains(THRASHING), "{}", stderr(&run));
}
