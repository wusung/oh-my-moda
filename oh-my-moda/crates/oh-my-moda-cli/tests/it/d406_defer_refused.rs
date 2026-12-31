//! D-406（REQ-169 FR-169-02、03）：PreToolUse hook 回 `defer` 時，`-p` 拒絕該工具；互動模式忽略並警告。
//! 以工具建立的標記檔與模型收到的工具結果判斷。隔離 HOME、127.0.0.1 stub、假金鑰。

use crate::d217_support::stub::{bash, result, text, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};
use std::io::Write;
use std::process::Stdio;

const DEFERRED: &str = "Hook deferred tool bash: deferred tool calls are not supported yet";
const WARNING: &str = "\"defer\" is not supported in interactive mode";
const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];

/// 輸入含 `only` 的呼叫回 `decision`（`None` 為沒有輸出）；輸出另存 `hook.log`。
fn sandbox(decision: Option<&str>, only: &str, allow: &[&str]) -> Sandbox {
    let sb = Sandbox::new();
    let reply = decision.map(|d| {
        json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": d, "permissionDecisionReason": "D406-CANARY"}})
            .to_string()
    });
    let command = reply.map_or_else(
        || "cat >/dev/null".to_string(),
        |reply| format!("case \"$(cat)\" in *{only}*) echo '{reply}' | tee -a hook.log;; esac"),
    );
    sb.settings(json!({
        "permissions": {"allow": allow},
        "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]},
    }));
    sb
}

/// `-p` 執行到結束；回傳 stub。
fn print(sb: &Sandbox, args: &[&str], replies: Vec<Vec<Value>>) -> std::sync::Arc<Stub> {
    let (stub, port) = Stub::start(replies.into_iter().map(Reply::Json).collect());
    assert!(sb.print(port, &[args, &["-p", "go"]].concat(), &[]));
    stub
}

fn one_touch() -> Vec<Vec<Value>> {
    vec![vec![bash("t1", "touch ran")], vec![text("done")]]
}

#[test]
fn d406_print_refuses_under_bypass() {
    for (decision, ran) in [(Some("defer"), false), (None, true)] {
        let sb = sandbox(decision, "touch", &[]);
        let stub = print(&sb, BYPASS, one_touch());
        assert_eq!(sb.ran("ran"), ran, "{decision:?}");
        let result = result(&stub.request(2), "t1");
        assert_eq!(result.contains(DEFERRED), !ran, "{result}");
        assert!(!result.contains("D406-CANARY"), "{result}");
        if !ran {
            assert!(std::fs::read_to_string(sb.path("proj/hook.log")).unwrap().contains("D406-CANARY"));
        }
    }
}

#[test]
fn d406_print_refuses_despite_an_allow_rule() {
    for (decision, ran) in [("defer", false), ("allow", true)] {
        let sb = sandbox(Some(decision), "touch", &["Bash(touch:*)"]);
        print(&sb, &[], one_touch());
        assert_eq!(sb.ran("ran"), ran, "{decision}");
    }
}

#[test]
fn d406_print_refuses_only_the_deferred_call_of_a_batch() {
    for (decision, first_ran) in [(Some("defer"), false), (None, true)] {
        let sb = sandbox(decision, "first", &[]);
        let batch = vec![bash("t1", "touch first"), bash("t2", "touch second")];
        print(&sb, BYPASS, vec![batch, vec![text("done")]]);
        assert_eq!((sb.ran("first"), sb.ran("second")), (first_ran, true), "{decision:?}");
    }
}

#[test]
fn d406_print_refuses_inside_a_subagent() {
    for (decision, ran) in [(Some("defer"), false), (None, true)] {
        let sb = sandbox(decision, "touch", &[]);
        let agent = json!({"type": "tool_use", "id": "a1", "name": "Agent",
            "input": {"description": "probe", "prompt": "run it", "subagent_type": "general-purpose"}});
        let replies = vec![vec![agent], vec![bash("t1", "touch ran")], vec![text("child done")], vec![text("done")]];
        let stub = print(&sb, BYPASS, replies);
        assert_eq!(sb.ran("ran"), ran, "{decision:?}");
        let child = result(&stub.request(3), "t1");
        assert_eq!(child.contains(DEFERRED), !ran, "{child}");
    }
}

/// 沒寫 `-p`、提示從管線送入：沒有終端機，同樣拒絕。
#[test]
fn d406_piped_input_without_print_refuses() {
    for (decision, ran) in [(Some("defer"), false), (None, true)] {
        let sb = sandbox(decision, "touch", &[]);
        let (stub, port) = Stub::start(vec![Reply::Sse(vec![bash("t1", "touch ran")]), Reply::Sse(vec![text("done")])]);
        let mut cmd = sb.command(port, &[BYPASS, &["--interactive"]].concat());
        cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        let mut child = cmd.spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"go\n").unwrap();
        let result = result(&stub.request(2), "t1");
        assert_eq!(result.contains(DEFERRED), !ran, "{result}");
        assert_eq!(sb.ran("ran"), ran, "{decision:?}");
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// 互動模式照一般權限流程執行，並看得到警告；hook 沒有輸出時沒有警告。
#[test]
fn d406_interactive_ignores_defer_with_a_warning() {
    for (decision, warned) in [(Some("defer"), true), (None, false)] {
        let sb = sandbox(decision, "touch", &["Bash(touch:*)"]);
        let replies = vec![Reply::Sse(vec![bash("t1", "touch ran")]), Reply::Sse(vec![text("D406-DONE")])];
        let (_stub, port) = Stub::start(replies);
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        tui.send("go\r");
        tui.wait_count("D406-DONE", 1);
        assert!(sb.ran("ran"), "{decision:?} {}", tui.screen());
        assert_eq!(tui.raw().contains(WARNING), warned, "{}", tui.screen());
    }
}
