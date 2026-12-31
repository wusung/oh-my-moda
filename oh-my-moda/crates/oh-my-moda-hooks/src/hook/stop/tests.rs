use super::{Verdict, first_time, judge, warnings};
use crate::hook::HookOutcome;
use crate::{HookPaths, Hooks, StopInput, StopOutcome};
use oh_my_moda_config::settings::{HookCommand, HookMatcher, HttpHookFields, Settings};
use serde_json::{Value, json};
use std::fs;
use tempfile::TempDir;

const BLOCK: &str = r#"echo '{"decision":"block","reason":"RB"}'"#;
const END: &str = r#"echo '{"continue":false,"stopReason":"SR"}'"#;

fn hook(command: &str) -> HookCommand {
    HookCommand { command: command.to_string(), ..Default::default() }
}

async fn run_with(commands: &[&str], input: StopInput<'_>) -> StopOutcome {
    let mut settings = Settings::default();
    let hooks = commands.iter().map(|c| hook(c)).collect();
    settings.hooks.hooks.insert("Stop".to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    Hooks::new(settings).run_stop(input).await
}

async fn run(commands: &[&str]) -> StopOutcome {
    run_with(commands, StopInput { session_id: "sess", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await
}

fn judged(stdout: impl ToString) -> Verdict {
    judge("Stop", HookOutcome::Success { stdout: stdout.to_string() }, false)
}

fn context(event: Value, text: Value) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": event, "additionalContext": text}})
}

#[tokio::test]
async fn block_is_adopted_on_other_exit_codes() {
    assert_eq!(run(&[&format!("{BLOCK}; exit 1")]).await.reasons, ["RB"]);
    assert_eq!(run(&[&format!("{BLOCK}; echo ERR >&2; exit 2")]).await.reasons, ["ERR", "RB"]);
    assert_eq!(run(&[&format!("{BLOCK}; exit 2")]).await.reasons, ["RB"]);
    assert_eq!(run(&["exit 2"]).await.reasons, ["blocked by Stop hook (exit 2)"]);
    assert_eq!(run(&["exit 1"]).await, StopOutcome::default());
}

#[tokio::test]
async fn continue_false_ends_the_turn() {
    let both = r#"echo '{"continue":false,"decision":"block","reason":"RB","stopReason":"SR"}'"#;
    for command in [both.to_string(), END.to_string(), format!("{END}; exit 1"), format!("{END}; echo ERR >&2; exit 2")] {
        let got = run(&[&command]).await;
        assert!(got.end && !got.continues(), "{command}: {got:?}");
        assert_eq!(got.stop_reason.as_deref(), Some("SR"), "{command}");
    }
}

/// 兩種順序都執行兩個 hook，並以 `continue: false` 為準。
#[tokio::test]
async fn every_hook_runs_before_merging() {
    let dir = tempfile::tempdir().unwrap();
    for (n, pair) in [[BLOCK, END], [END, BLOCK]].iter().enumerate() {
        let marks: Vec<_> = (0..2).map(|i| dir.path().join(format!("{n}-{i}"))).collect();
        let commands: Vec<_> = pair.iter().zip(&marks).map(|(c, m)| format!("touch '{}'; {c}", m.display())).collect();
        assert!(run(&[&commands[0], &commands[1]]).await.end);
        assert!(marks.iter().all(|m| m.exists()));
    }
    let got = run(&[BLOCK, "echo ERR >&2; exit 2"]).await;
    assert!(got.continues());
    assert_eq!(got.reasons, ["RB", "ERR"]);
}

#[tokio::test]
async fn input_tells_whether_a_hook_already_continued() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("in");
    let save = format!("cat > '{}'", file.display());
    for active in [false, true] {
        run_with(
            &[&save],
            StopInput { session_id: "s", cwd: "/w", paths: HookPaths::default(), active, last_message: "ANSWER", ..Default::default() },
        )
        .await;
        let got: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let want = json!({"hook_event_name": "Stop", "session_id": "s", "cwd": "/w",
            "stop_hook_active": active, "last_assistant_message": "ANSWER"});
        assert_eq!(got, want);
    }
}

#[test]
fn additional_context_needs_the_event_name() {
    assert_eq!(judged(context(json!("Stop"), json!("CTXA"))).outcome.contexts, ["CTXA"]);
    let ignored = [
        context(json!("PreToolUse"), json!("CTXA")),
        context(Value::Null, json!("CTXA")),
        context(json!("Stop"), json!("  ")),
        json!({"additionalContext": "CTXA"}),
    ];
    for output in ignored {
        assert_eq!(judged(&output).outcome, StopOutcome::default(), "{output}");
    }
}

/// 遮蔽後網址相同、標頭值不同的兩個 HTTP hook 仍是不同的鍵：同一個
/// 會話中兩者都算第一次；同一個 hook 第二次不是；換會話又是第一次。
#[test]
fn http_hook_warning_keeps_distinct_hooks() {
    let hook = |headers: &[(&str, &str)]| HookCommand {
        http: HttpHookFields {
            url: "http://127.0.0.1:9/hook".to_string(),
            headers: headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            allowed_env_vars: Vec::new(),
        },
        ..Default::default()
    };
    let a = hook(&[("X-D339-Header", "one")]);
    let b = hook(&[("X-D339-Header", "two")]);
    assert!(first_time("d339-stop-s1", &a, "w"), "a 第一次應為 true");
    assert!(!first_time("d339-stop-s1", &a, "w"), "a 第二次應為 false");
    assert!(first_time("d339-stop-s1", &b, "w"), "標頭值不同的 b 仍應為 true");
    assert!(!first_time("d339-stop-s1", &b, "w"), "b 第二次應為 false");
    assert!(first_time("d339-stop-s2", &a, "w"), "換會話 a 又應為 true");
}

/// 欄位型別錯誤時整份輸出無效，並有警告。
#[test]
fn malformed_fields_are_ignored_with_a_warning() {
    let mut context = context(json!("Stop"), json!(1));
    context["decision"] = json!("block");
    let outputs = [
        json!({"decision": "block", "reason": 1}),
        json!({"decision": "block", "continue": "false"}),
        json!({"decision": "BLOCK", "reason": "RB"}),
        json!({"decision": "block", "hookSpecificOutput": "x"}),
        context,
    ];
    for output in outputs {
        let verdict = judged(&output);
        assert_eq!(verdict.outcome, StopOutcome::default(), "{output}");
        assert!(warnings("malformed", "Stop", &hook("x"), &verdict)[0].contains("(invalid output)"), "{output}");
    }
    assert!(warnings("valid", "Stop", &hook("x"), &judged(json!({"decision": "block"}))).is_empty());
}

/// OQ-2：前後夾雜文字的 `block` 不採用，每個 hook 每個會話警告一次；只有空白時照常採用。
#[test]
fn block_mixed_with_text_warns_once() {
    let block = json!({"decision": "block", "reason": "RB"});
    for (session, stdout) in [("before", format!("done {block}")), ("after", format!("{block} done")), ("lines", format!("done\n{block}"))] {
        let verdict = judged(stdout);
        assert_eq!(verdict.outcome, StopOutcome::default(), "{session}");
        assert_eq!(warnings(session, "Stop", &hook("x"), &verdict).len(), 1, "{session}");
        assert!(warnings(session, "Stop", &hook("x"), &verdict).is_empty(), "{session}");
        assert_eq!(warnings(session, "Stop", &hook("y"), &verdict).len(), 1, "{session}");
    }
    let verdict = judged(format!("\n  {block}\n\n"));
    assert_eq!(verdict.outcome.reasons, ["RB"]);
    assert!(warnings("blank", "Stop", &hook("x"), &verdict).is_empty());
}

/// `SubagentStop` 的輸入寫入 `agent_transcript_path`，並帶 `agent_id`／`agent_type`；
/// 主會話的 `Stop` 則省略這些欄位。
#[tokio::test]
async fn subagent_stop_writes_agent_transcript_path() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("input.json");
    let agent_dir = dir.path().join("subagents");
    fs::create_dir_all(&agent_dir).unwrap();
    let agent_path = agent_dir.join("agent-5a347b34-7b34-4b34-8b34-000000000349.jsonl");
    fs::write(&agent_path, "{}").unwrap();
    let save = format!("cat > '{}'", out.display());
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        "SubagentStop".to_string(),
        vec![HookMatcher { hooks: vec![hook(&save)], ..Default::default() }],
    );
    let input = StopInput {
        session_id: "s",
        cwd: "/w",
        paths: HookPaths {
            scratchpad_dir: None,
            transcript_path: None,
            agent: Some(("aid", "zt")),
        },
        active: false,
        last_message: "ANSWER",
        agent_transcript: Some(&agent_path),
    };
    Hooks::new(settings).run_stop(input).await;
    let got: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(got["hook_event_name"], "SubagentStop");
    assert_eq!(got["agent_id"], "aid");
    assert_eq!(got["agent_type"], "zt");
    assert_eq!(
        got["agent_transcript_path"],
        Value::String(agent_path.to_string_lossy().to_string())
    );
    assert_eq!(got["transcript_path"], Value::Null);
}

#[tokio::test]
async fn main_session_omits_agent_fields() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("input.json");
    let save = format!("cat > '{}'", out.display());
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        "Stop".to_string(),
        vec![HookMatcher { hooks: vec![hook(&save)], ..Default::default() }],
    );
    let input = StopInput {
        session_id: "s",
        cwd: "/w",
        paths: HookPaths::default(),
        active: false,
        last_message: "ANSWER",
        agent_transcript: None,
    };
    Hooks::new(settings).run_stop(input).await;
    let got: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(got["hook_event_name"], "Stop");
    assert!(got.get("agent_transcript_path").is_none());
    assert!(got.get("agent_id").is_none());
    assert!(got.get("agent_type").is_none());
}

/// 失敗訊息與 `exit 2` 的預設理由帶事件名稱。
#[test]
fn event_name_in_failure_messages() {
    let stdout = r#"{"decision":"block","reason":"RB"}"#;
    let sub = judge("SubagentStop", HookOutcome::Exit2 { stdout: stdout.to_string(), stderr: String::new() }, false);
    assert_eq!(sub.outcome.reasons, ["RB"]);
    // exit 2 與空 stderr：預設理由放進 reasons，failure 為 None
    let stopped = judge(
        "Stop",
        HookOutcome::Exit2 { stdout: String::new(), stderr: String::new() },
        false,
    );
    assert_eq!(stopped.outcome.reasons, ["blocked by Stop hook (exit 2)"]);
    assert!(stopped.failure.is_none());
    let sub_stopped = judge(
        "SubagentStop",
        HookOutcome::Exit2 { stdout: String::new(), stderr: String::new() },
        false,
    );
    assert_eq!(sub_stopped.outcome.reasons, ["blocked by SubagentStop hook (exit 2)"]);
    assert!(sub_stopped.failure.is_none());
    // Failed：warnings 第一則以 `warning: SubagentStop hook failed` 開頭
    let verdict = judge(
        "SubagentStop",
        HookOutcome::Failed { code: Some(1), stderr: "boom".to_string() },
        false,
    );
    let ws = super::warnings("ev", "SubagentStop", &hook("x"), &verdict);
    assert!(!ws.is_empty());
    assert!(ws[0].starts_with("warning: SubagentStop hook failed"));
}


#[test]
fn d353_failure_text_appears_once() {
    let outcomes = [
        (HookOutcome::Failed { code: Some(1), stderr: "D353-MARK".into() }, "D353-MARK"),
        (HookOutcome::TimedOut(std::time::Duration::from_secs(7)), "timed out after 7s"),
    ];
    for (outcome, mark) in outcomes {
        let failure = judge("Stop", outcome, false).failure.unwrap();
        assert_eq!(failure.matches(mark).count(), 1, "{failure}");
    }
}
