//! SA-394（REQ-332）：代理定義的 `Stop` 在子代理結束時以 `SubagentStop` 執行。
//!
//! hook 把收到的輸入附加到檔案，以輸入的份數與內容判斷有沒有執行。
//! 每個「沒有執行」都有只差一個條件、會執行的對照。

use crate::sa381_agent_files::{agent_file, is_sub, text, write_file, SENTINEL};
use crate::sa392_agent_hooks::{Case, delegate, hooks_field, one_read, read, sub_saw};
use serde_json::{json, Value};

const INPUT_392: &str = "INPUT-392";
const REASON: &str = "WHY-394";

/// 設定檔的 `hooks.SubagentStop`（matcher 空字串符合全部代理類型）。
fn settings_subagent_stop(command: &str) -> Value {
    json!({"hooks": {"SubagentStop": [{"matcher": "", "hooks": [{"type": "command", "command": command}]}]}})
}

/// 代理定義的 `hooks.Stop`（matcher 寫 `Read`，對 `Stop` 不看）。
fn agent_stop(case: &Case, command: &str) -> String {
    case.record("agent-stop", command)
}

#[test]
fn runs_as_subagent_stop() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, ""))]));
    let run = case.run(&[], one_read());
    let inputs = case.inputs("agent-stop");
    assert_eq!(inputs.len(), 1, "{inputs:?}; stderr={}", run.stderr);
    let input = &inputs[0];
    assert_eq!(input["hook_event_name"], "SubagentStop", "{input:?}");
    assert_eq!(input["agent_type"], "zt", "{input:?}");
    assert!(input["agent_id"].as_str().is_some_and(|id| !id.is_empty()), "{input:?}");
    assert_eq!(input["stop_hook_active"], false, "{input:?}");
    assert!(!run.stderr.contains("目前不會執行"), "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}

#[test]
fn exit_2_makes_the_subagent_continue() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, &format!("echo {REASON} >&2; exit 2")))]));
    let run = case.run(
        &[],
        vec![
            delegate("a1", "zt"),
            read("r1"),
            text("sub-end"),
            text("after"),
            text("end"),
        ],
    );
    let inputs = case.inputs("agent-stop");
    assert_eq!(inputs.len(), 2, "{inputs:?}; stderr={}", run.stderr);
    assert_eq!(inputs[1]["stop_hook_active"], true, "{inputs:?}");
    assert_eq!(
        run.requests.iter().filter(|r| is_sub(r)).count(),
        3,
        "stderr={}",
        run.stderr
    );
    assert!(
        run.requests
            .iter()
            .filter(|r| is_sub(r))
            .last()
            .unwrap()
            .to_string()
            .contains(REASON),
        "stderr={}",
        run.stderr
    );
    assert!(
        !run.requests.iter().any(|r| !is_sub(r) && r.to_string().contains(REASON)),
        "stderr={}",
        run.stderr
    );
    assert!(run.stdout.contains("end"), "stdout={}", run.stdout);
}

#[test]
fn always_blocking_stops_at_the_limit() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, &format!("echo {REASON} >&2; exit 2")))]));
    let mut script = vec![delegate("a1", "zt")];
    script.extend(std::iter::repeat(text("sub-end")).take(9));
    script.push(text("end"));
    let run = case.run(&[], script);
    let inputs = case.inputs("agent-stop");
    assert_eq!(inputs.len(), 9, "{inputs:?}; stderr={}", run.stderr);
    assert!(
        run.stderr.contains("SubagentStop hook blocked the stop"),
        "stderr={}",
        run.stderr
    );
    assert!(run.success);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}

#[test]
fn another_agent_does_not_run_it() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, ""))]));
    case.user_agent("zu", "");
    // 只委派 zu → 0 份。
    let run = case.run(
        &[],
        vec![
            delegate("a1", "zu"),
            read("r1"),
            text("sub-end"),
            text("end"),
        ],
    );
    assert_eq!(case.inputs("agent-stop").len(), 0, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zu", INPUT_392), "stderr={}", run.stderr);
    // 對照：只委派 zt → 1 份。
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("agent-stop").len(), 1, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}

#[test]
fn the_main_session_keeps_stop() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, ""))]));
    let run = case.run(&["--agent", "zt"], vec![read("r1"), text("end")]);
    let inputs = case.inputs("agent-stop");
    assert_eq!(inputs.len(), 1, "{inputs:?}; stderr={}", run.stderr);
    assert_eq!(inputs[0]["hook_event_name"], "Stop", "{inputs:?}");
    assert!(inputs[0].get("agent_id").is_none(), "{inputs:?}");
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}

#[test]
fn it_blocks_even_when_settings_allow() {
    let mut case = Case::new();
    let settings_cmd = case.record("settings-stop", "; echo {}");
    case.settings = settings_subagent_stop(&settings_cmd);
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, &format!("echo {REASON} >&2; exit 2")))]));
    let run = case.run(&[], one_read());
    let settings_inputs = case.inputs("settings-stop");
    let agent_inputs = case.inputs("agent-stop");
    assert_eq!((settings_inputs.len(), agent_inputs.len()), (2, 2), "stderr={}", run.stderr);
    assert_eq!(run.requests.iter().filter(|r| is_sub(r)).count(), 3, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}

#[test]
fn a_settings_stop_hook_still_skips_subagents() {
    let mut case = Case::new();
    let settings_cmd = case.record("settings-stop", "; echo {}");
    case.settings = json!({"hooks": {"Stop": [{"matcher": "", "hooks": [{"type": "command", "command": settings_cmd}]}]}});
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, "; echo {}"))]));
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("settings-stop").len(), 1, "stderr={}", run.stderr);
    assert_eq!(case.inputs("agent-stop").len(), 1, "stderr={}", run.stderr);
    assert_eq!(case.inputs("settings-stop")[0]["hook_event_name"], "Stop", "{inputs:?}");
    assert_eq!(case.inputs("agent-stop")[0]["hook_event_name"], "SubagentStop", "{inputs:?}");
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}

#[test]
fn policies_and_trust_turn_it_off() {
    // 對照：1 份。
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, ""))]));
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("agent-stop").len(), 1, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);

    // disableAllHooks：0 份。
    let mut case = Case::new();
    case.settings = json!({"disableAllHooks": true});
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, ""))]));
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("agent-stop").len(), 0, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);

    // allowManagedHooksOnly：0 份。
    let mut case = Case::new();
    case.managed = json!({"allowManagedHooksOnly": true});
    case.user_agent("zt", &hooks_field(&[("Stop", &agent_stop(&case, ""))]));
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("agent-stop").len(), 0, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);

    // 專案層代理檔，沒有信任資料夾：0 份。
    let mut case = Case::new();
    let cmd = agent_stop(&case, "");
    write_file(
        &case.work.join(".claude/agents/zt.md"),
        &agent_file("zt", "test agent", &hooks_field(&[("Stop", &cmd)])),
    );
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("agent-stop").len(), 0, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);

    // 信任後：1 份。
    case.trust(&case.work);
    let run = case.run(&[], one_read());
    assert_eq!(case.inputs("agent-stop").len(), 1, "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}

#[test]
fn the_agents_flag_works_too() {
    let case = Case::new();
    let agents = json!({"zt": {"description": "d", "prompt": format!("{SENTINEL} 你是 zt。"), "hooks": hooks_json("Stop", &case.record("stop", ""))}});
    let run = case.run(&["--agents", &agents.to_string()], one_read());
    assert_eq!(case.inputs("stop").len(), 1, "stderr={}", run.stderr);
    assert_eq!(case.inputs("stop")[0]["hook_event_name"], "SubagentStop", "{inputs:?}");
    assert!(sub_saw(&run, "zt", INPUT_392), "stderr={}", run.stderr);
}
