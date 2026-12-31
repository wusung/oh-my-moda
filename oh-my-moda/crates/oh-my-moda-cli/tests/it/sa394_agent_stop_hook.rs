//! SA-394（REQ-332）：代理定義的 `Stop` 在子代理結束時以 `SubagentStop` 執行。
//!
//! hook 把收到的輸入附加到檔案，以輸入的份數與內容判斷有沒有執行。
//! 每個「沒有執行」都有只差一個條件、會執行的對照。

use crate::sa346_subagent_stop::record_then;
use crate::sa381_agent_files::{agent_file, is_sub, text, write_file, Run, SENTINEL};
use crate::sa392_agent_hooks::{delegate, hooks_field, hooks_json, one_read, read, sub_saw, Case, CONTENT};
use serde_json::{json, Value};

const REASON: &str = "WHY-394";

/// 代理 `zt` 的 `Stop` 執行 `command`（matcher 是 `Read`，`Stop` 不看 matcher）。
fn zt_stop(case: &Case, command: &str) {
    case.user_agent("zt", &hooks_field(&[("Stop", command)]));
}

/// 第 1 次擋下，之後放行。
fn block_once(case: &Case) -> String {
    record_then(case, "stop", &format!("echo {REASON} >&2; exit 2"))
}

fn sub_requests(run: &Run) -> Vec<&Value> {
    run.requests.iter().filter(|r| is_sub(r)).collect()
}

/// `delegate, read`，子代理回答兩次，主會話回答 `end`。
fn answers_twice() -> Vec<Value> {
    vec![delegate("a1", "zt"), read("r1"), text("sub-end"), text("after"), text("end")]
}

#[test]
fn sa394_runs_as_subagent_stop() {
    let case = Case::new();
    zt_stop(&case, &case.record("stop", ""));
    let run = case.run(&[], one_read());
    let inputs = case.inputs("stop");
    assert_eq!(inputs.len(), 1, "{inputs:?}；stderr={}", run.stderr);
    let input = &inputs[0];
    assert_eq!((&input["hook_event_name"], &input["agent_type"]), (&json!("SubagentStop"), &json!("zt")), "{input}");
    assert!(input["agent_id"].as_str().is_some_and(|id| !id.is_empty()), "{input}");
    assert_eq!(input["stop_hook_active"], false, "{input}");
    assert!(!run.stderr.contains("目前不會執行"), "stderr={}", run.stderr);
}

#[test]
fn sa394_exit_2_makes_the_subagent_continue() {
    let case = Case::new();
    zt_stop(&case, &block_once(&case));
    let run = case.run(&[], answers_twice());
    let inputs = case.inputs("stop");
    assert_eq!(inputs.len(), 2, "{inputs:?}；stderr={}", run.stderr);
    assert_eq!(inputs[1]["stop_hook_active"], true, "{inputs:?}");
    let sub = sub_requests(&run);
    assert_eq!(sub.len(), 3, "stderr={}", run.stderr);
    assert!(sub[2].to_string().contains(REASON), "{}", sub[2]);
    assert!(run.requests.iter().filter(|r| !is_sub(r)).all(|r| !r.to_string().contains(REASON)), "原因不給主會話");
    let result = run.stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|e| e["type"] == "result");
    assert_eq!(result.unwrap()["result"], "end", "{}", run.stdout);
}

#[test]
fn sa394_always_blocking_stops_at_the_limit() {
    let case = Case::new();
    zt_stop(&case, &case.record("stop", &format!("; echo {REASON} >&2; exit 2")));
    let mut script = vec![delegate("a1", "zt")];
    script.extend(std::iter::repeat_n(text("sub-end"), 9));
    script.push(text("end"));
    let run = case.run(&[], script);
    assert_eq!(case.inputs("stop").len(), 9, "stderr={}", run.stderr);
    assert!(run.stderr.contains("SubagentStop hook blocked the stop"), "stderr={}", run.stderr);
}

#[test]
fn sa394_another_agent_does_not_run_it() {
    let case = Case::new();
    zt_stop(&case, &case.record("stop", ""));
    case.user_agent("zu", "");
    let run = case.run(&[], vec![delegate("a1", "zu"), read("r1"), text("sub-end"), text("end")]);
    assert!(sub_saw(&run, "zu", CONTENT), "stderr={}", run.stderr);
    assert_eq!(case.inputs("stop").len(), 0, "stderr={}", run.stderr);
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("stop").len(), 1, "stderr={}", run.stderr);
}

#[test]
fn sa394_the_main_session_keeps_stop() {
    let case = Case::new();
    zt_stop(&case, &case.record("stop", ""));
    let run = case.run(&["--agent", "zt"], vec![read("r1"), text("end")]);
    let inputs = case.inputs("stop");
    assert_eq!(inputs.len(), 1, "{inputs:?}；stderr={}", run.stderr);
    assert_eq!(inputs[0]["hook_event_name"], "Stop", "{inputs:?}");
    assert!(inputs[0].get("agent_id").is_none(), "{inputs:?}");
}

#[test]
fn sa394_it_blocks_even_when_settings_allow() {
    let mut case = Case::new();
    let allow = json!([{"hooks": [{"type": "command", "command": case.record("settings", "")}]}]);
    case.settings = json!({"hooks": {"SubagentStop": allow}});
    zt_stop(&case, &block_once(&case));
    let run = case.run(&[], answers_twice());
    assert_eq!((case.inputs("settings").len(), case.inputs("stop").len()), (2, 2), "stderr={}", run.stderr);
    assert_eq!(sub_requests(&run).len(), 3, "stderr={}", run.stderr);
}

/// 設定檔的 `Stop` 只在主會話結束時執行。
#[test]
fn sa394_a_settings_stop_hook_still_skips_subagents() {
    let mut case = Case::new();
    case.settings = json!({"hooks": hooks_json("Stop", &case.record("settings", ""))});
    zt_stop(&case, &case.record("stop", ""));
    let run = case.run(&[], one_read());
    let events = |name: &str| -> Vec<Value> { case.inputs(name).iter().map(|i| i["hook_event_name"].clone()).collect() };
    assert_eq!(events("settings"), ["Stop"], "stderr={}", run.stderr);
    assert_eq!(events("stop"), ["SubagentStop"], "stderr={}", run.stderr);
}

#[test]
fn sa394_policies_turn_it_off() {
    let cases = [
        ("對照", json!({}), json!({}), 1),
        ("disableAllHooks", json!({"disableAllHooks": true}), json!({}), 0),
        ("allowManagedHooksOnly", json!({}), json!({"allowManagedHooksOnly": true}), 0),
    ];
    for (name, settings, managed, runs) in cases {
        let mut case = Case::new();
        (case.settings, case.managed) = (settings, managed);
        zt_stop(&case, &case.record("stop", ""));
        let run = case.run(&[], one_read());
        assert!(sub_saw(&run, "zt", CONTENT), "{name}；stderr={}", run.stderr);
        assert_eq!(case.inputs("stop").len(), runs, "{name}；stderr={}", run.stderr);
    }
}

#[test]
fn sa394_a_project_agent_needs_a_trusted_folder() {
    for (trusted, runs) in [(false, 0), (true, 1)] {
        let case = Case::new();
        if trusted {
            case.trust(&case.work);
        }
        let extra = hooks_field(&[("Stop", &case.record("stop", ""))]);
        write_file(&case.work.join(".claude/agents/zt.md"), &agent_file("zt", "test agent", &extra));
        let run = case.run(&[], one_read());
        assert!(sub_saw(&run, "zt", CONTENT), "trusted={trusted}；stderr={}", run.stderr);
        assert_eq!(case.inputs("stop").len(), runs, "trusted={trusted}；stderr={}", run.stderr);
    }
}

#[test]
fn sa394_the_agents_flag_works_too() {
    let case = Case::new();
    let agents = json!({"zt": {"description": "d", "prompt": format!("{SENTINEL} 你是 zt。"),
        "hooks": hooks_json("Stop", &case.record("stop", ""))}});
    let run = case.run(&["--agents", &agents.to_string()], one_read());
    let inputs = case.inputs("stop");
    assert_eq!(inputs.len(), 1, "{inputs:?}；stderr={}", run.stderr);
    assert_eq!(inputs[0]["hook_event_name"], "SubagentStop", "{inputs:?}");
}
