//! D-196：PreToolUse hook 的決策在 `-p` 的效果。測試名稱開頭對應 REQ-004 AC-004-06 的編號。
#![cfg(unix)]

use crate::d196_support::{Case, MODES, decide, each, rewrite, run_marker, tool};
use serde_json::{Value, json};
use crate::d196_support;

const BYPASS: &str = "bypassPermissions";

fn top(decision: &str) -> Value {
    json!({"decision": decision})
}

/// 頂層 `decision` 與 `permissionDecision` 並存。
fn both(decision: &str, permission: &str) -> Value {
    let mut output = decide(permission);
    output["decision"] = json!(decision);
    output
}

#[test]
fn a1_top_level_block_stops_the_call() {
    let run = Case::new(BYPASS).hook(&json!({"decision": "block", "reason": "NO-BLOCK"})).expect("有理由", &[]);
    assert!(run.result.contains("NO-BLOCK"), "{}", run.result);
    let run = Case::new(BYPASS).hook(&top("block")).expect("沒有理由", &[]);
    assert!(run.result.contains("Blocked by hook"), "{}", run.result);
}

#[test]
fn a2_top_level_approve_runs_the_call() {
    Case::new("default").hook(&top("approve")).expect("approve", &["m1"]);
}

#[test]
fn a3_the_stricter_of_both_forms_wins() {
    each(&[("block", "allow"), ("block", "ask"), ("approve", "deny"), ("approve", "ask")], |(decision, permission)| {
        Case::new(BYPASS).hook(&both(decision, permission)).expect(&format!("{decision}＋{permission}"), &[]);
    });
}

#[test]
fn a4_malformed_allow_is_not_an_approval() {
    let mut wrong_event = decide("allow");
    wrong_event["hookSpecificOutput"]["hookEventName"] = json!("PostToolUse");
    let mut no_event = decide("allow");
    no_event["hookSpecificOutput"].as_object_mut().unwrap().remove("hookEventName");
    let outputs = [
        top("allow").to_string(),
        decide("ALLOW").to_string(),
        format!("log line\n{}", decide("allow")),
        wrong_event.to_string(),
        no_event.to_string(),
    ];
    each(&outputs, |output| {
        Case::new("default").hook_with(output, 0, json!({})).expect(output, &[]);
    });
}

#[test]
fn a5_invalid_value_blocks_with_on_failure_block() {
    let block = json!({"onFailure": "block"});
    let run = Case::new(BYPASS).hook_with(&top("maybe").to_string(), 0, block).expect("maybe", &[]);
    assert!(run.result.contains("blocking because onFailure is"), "{}", run.result);
    Case::new(BYPASS).hook(&top("maybe")).expect("預設不阻擋", &["m1"]);
}

#[test]
fn b1_ask_is_refused_in_every_mode_even_with_an_allow_rule() {
    let cases: Vec<_> = MODES.iter().flat_map(|mode| [(*mode, json!([])), (*mode, json!(["Bash(python3 *)"]))]).collect();
    each(&cases, |(mode, allow)| {
        let case = Case::new(mode).permissions(json!({"allow": allow})).hook(&decide("ask"));
        let run = case.expect(&format!("{mode} {allow}"), &[]);
        assert!(run.result.contains("WHY-ask"), "{mode}：{}", run.result);
        assert_eq!(run.classified, 0, "{mode}");
    });
}

#[test]
fn b2_ask_applies_to_calls_that_never_need_approval() {
    let case = Case::new(BYPASS).hook(&decide("ask"));
    case.put("work/r.txt", "READ-CONTENT");
    let run = case.call("read", json!({"path": "r.txt"})).run();
    assert!(run.result.contains("WHY-ask") && !run.result.contains("READ-CONTENT"), "{}", run.result);
}

#[test]
fn b3_automatic_prompts_do_not_approve_ask() {
    let prompts = ["auto", "none"];
    each(&prompts, |value| {
        let run = Case::new("default").args(&["--permission-prompts", value]).hook(&decide("ask")).expect(value, &[]);
        assert!(run.result.contains("WHY-ask"), "{value}：{}", run.result);
    });
}

#[test]
fn b4_the_prompt_tool_answers_ask_once() {
    each(&[BYPASS, "dontAsk"], |mode| {
        let case = Case::new(mode).hook(&decide("ask")).approver();
        case.expect(mode, &["m1"]);
        assert_eq!(case.approvals(), [run_marker("m1")], "{mode}");
    });
}

#[test]
fn c1_allow_skips_the_prompt_and_the_classifier() {
    each(&["default", "acceptEdits", "dontAsk", "auto"], |mode| {
        let case = Case::new(mode).hook(&decide("allow"));
        assert_eq!(case.expect(mode, &["m1"]).classified, 0, "{mode}");
    });
}

#[test]
fn c2_allow_does_not_lift_plan_mode() {
    Case::new("plan").hook(&decide("allow")).expect("plan", &[]);
}

#[test]
fn c3_allow_does_not_override_deny_rules() {
    let cases: Vec<_> = MODES.iter().flat_map(|mode| [(*mode, false), (*mode, true)]).collect();
    each(&cases, |(mode, managed)| {
        let rules = json!({"deny": ["Bash(python3 *)"]});
        let case = Case::new(mode).hook(&decide("allow"));
        let case = if *managed {
            case.put("managed.json", &json!({"permissions": rules}).to_string());
            case
        } else {
            case.permissions(rules)
        };
        let run = case.expect(&format!("{mode} managed={managed}"), &[]);
        assert!(run.result.contains("Bash(python3 *)"), "{mode}：{}", run.result);
    });
}

/// FR-004-07 第 3、4 步：hook 與 deny 規則都拒絕時，回覆 hook 的理由。
#[test]
fn c3_hook_deny_comes_before_deny_rules() {
    let case = Case::new(BYPASS).permissions(json!({"deny": ["Bash(python3 *)"]}));
    let run = case.hook(&json!({"decision": "block", "reason": "NO-BLOCK"})).expect("都拒絕", &[]);
    assert!(run.result.contains("NO-BLOCK") && !run.result.contains("Bash(python3 *)"), "{}", run.result);
}

#[test]
fn c4_allow_does_not_override_ask_rules() {
    each(&MODES, |mode| {
        let case = Case::new(mode).permissions(json!({"ask": ["Bash(python3 *)"]})).hook(&decide("allow"));
        case.expect(mode, &[]);
    });
}

#[test]
fn c5_allow_does_not_approve_protected_paths() {
    each(&["default", "acceptEdits", "dontAsk"], |mode| {
        let case = Case::new(mode).hook(&decide("allow")).call("write", json!({"path": ".git/hooks/p", "content": "x"}));
        let run = case.run();
        assert!(!case.exists(".git/hooks/p") && run.result.contains("\"is_error\":true"), "{mode}：{}", run.result);
    });
}

/// auto 模式把受保護路徑送分類器；hook 的 `allow` 不能略過。
#[test]
fn c5_protected_path_still_reaches_the_classifier_in_auto_mode() {
    let case = Case::new("auto").hook(&decide("allow")).call("write", json!({"path": ".git/hooks/p", "content": "x"}));
    let run = case.run();
    assert!(!case.exists(".git/hooks/p") && run.classified > 0, "{}", run.result);
}

#[test]
fn c6_allow_does_not_override_broken_settings() {
    each(&["default", BYPASS], |mode| {
        let case = Case::new(mode).hook(&decide("allow"));
        case.put("work/.claude/settings.json", "{\"permissions\": ");
        let run = case.expect(mode, &[]);
        assert!(run.result.contains("fail-closed"), "{mode}：{}", run.result);
    });
}

#[test]
fn d1_rewritten_command_runs_instead() {
    let case = Case::new("default").hook(&rewrite(decide("allow"), run_marker("m2")));
    let run = case.expect("allow＋改寫", &["m2"]);
    assert_eq!(case.input(0)["tool_input"], run_marker("m1"), "hook 收到原始參數");
    assert!(run.requests[1].to_string().contains("python3 s.py m1"), "歷史維持模型的參數");
}

#[test]
fn d2_rewrite_alone_is_not_an_approval() {
    Case::new("default").hook(&rewrite(json!({}), run_marker("m2"))).expect("default", &[]);
    Case::new(BYPASS).hook(&rewrite(json!({}), run_marker("m2"))).expect(BYPASS, &["m2"]);
}

#[test]
fn d3_rules_match_the_rewritten_command() {
    each(&["deny", "ask"], |list| {
        let case = Case::new(BYPASS).permissions(json!({*list: ["Bash(python3 s.py m2)"]}));
        case.hook(&rewrite(decide("allow"), run_marker("m2"))).expect(list, &[]);
    });
}

#[test]
fn d4_rules_that_match_only_the_original_do_not_apply() {
    let case = Case::new("default").permissions(json!({"deny": ["Bash(python3 s.py m1)"]}));
    case.hook(&rewrite(decide("allow"), run_marker("m2"))).expect("deny m1", &["m2"]);
}

#[test]
fn d5_invalid_rewrite_never_runs() {
    each(&[json!({"content": "x"}), json!({}), json!({"file_path": 7, "content": "x"})], |input| {
        let case = Case::new("default").hook(&rewrite(decide("allow"), input.clone()));
        let case = case.call("write", json!({"path": "w1", "content": "old"}));
        let run = case.run();
        assert!(run.result.contains("PreToolUse hook for Write returned updatedInput that failed schema validation"), "{input}：{}", run.result);
        assert!(!case.exists("w1") && !case.exists("7"), "{input}");
    });
}

#[test]
fn d6_file_path_redirects_the_write() {
    let case = Case::new("default");
    let input = json!({"file_path": case.work("w2"), "content": "NEW"});
    let case = case.hook(&rewrite(decide("allow"), input)).call("write", json!({"path": "w1", "content": "old"}));
    let run = case.run();
    assert_eq!(std::fs::read_to_string(case.work("w2")).ok().as_deref(), Some("NEW"), "{}", run.result);
    assert!(!case.exists("w1"));
}

#[test]
fn d7_rewritten_path_is_judged_again() {
    each(&[".git/hooks/p", "../outside"], |target| {
        let case = Case::new("acceptEdits");
        let input = json!({"file_path": case.work(target), "content": "x"});
        let case = case.hook(&rewrite(json!({}), input)).call("write", json!({"path": "w1", "content": "x"}));
        let run = case.run();
        assert!(!case.exists(target) && !case.exists("w1"), "{target}：{}", run.result);
    });
}

#[test]
fn e1_every_hook_runs_and_the_strictest_wins() {
    let strict = [decide("deny"), decide("ask"), top("block")];
    let cases: Vec<_> = strict.iter().flat_map(|s| [(s.clone(), decide("allow")), (decide("allow"), s.clone())]).collect();
    each(&cases, |(first, second)| {
        let case = Case::new(BYPASS).hook(first).hook(second);
        case.expect(&format!("{first} {second}"), &[]);
        assert_eq!((case.runs(0), case.runs(1)), (1, 1), "{first} {second}");
    });
}

#[test]
fn e2_the_last_rewrite_in_settings_order_wins() {
    let slow = rewrite(decide("allow"), run_marker("m2")).to_string();
    let case = Case::new("default").hook_with(&slow, 0, json!({"delay": 1}));
    let case = case.hook(&rewrite(decide("allow"), run_marker("m3")));
    case.expect("兩個 allow", &["m3"]);
    assert_eq!(case.input(1)["tool_input"], run_marker("m1"), "第二個 hook 也收到原始參數");
}

#[test]
fn e3_the_rewrite_of_the_winning_decision_is_used() {
    let case = Case::new("default").hook(&rewrite(decide("ask"), run_marker("m2")));
    let case = case.hook(&rewrite(decide("allow"), run_marker("m3"))).approver();
    case.expect("ask＋allow", &["m2"]);
    assert_eq!(case.approvals(), [run_marker("m2")]);
}

#[test]
fn f1_decisions_count_with_exit_1() {
    each(&[decide("deny"), top("block"), decide("ask")], |output| {
        Case::new(BYPASS).hook_with(&output.to_string(), 1, json!({})).expect(&output.to_string(), &[]);
    });
}

#[test]
fn f2_allow_with_exit_1_yields_to_on_failure_block() {
    let allow = decide("allow").to_string();
    Case::new("default").hook_with(&allow, 1, json!({})).expect("預設", &["m1"]);
    Case::new("default").hook_with(&allow, 1, json!({"onFailure": "block"})).expect("block", &[]);
}

#[test]
fn f3_exit_2_ignores_the_json() {
    let output = rewrite(decide("allow"), run_marker("m2")).to_string();
    let run = Case::new(BYPASS).hook_with(&output, 2, json!({})).expect("exit 2", &[]);
    assert!(run.result.contains("STDERR-2"), "{}", run.result);
}

/// AC-004-08：HTTP hook 重做 a1、b1、c1、d1。
#[test]
fn http_hooks_decide_the_same_way() {
    let block = json!({"decision": "block", "reason": "NO-BLOCK"});
    let rewritten = rewrite(decide("allow"), run_marker("m2"));
    let cases: [(&str, Value, &[&str], &str); 5] = [
        (BYPASS, block, &[], "NO-BLOCK"),
        (BYPASS, top("block"), &[], "Blocked by hook"),
        (BYPASS, decide("ask"), &[], "WHY-ask"),
        ("default", decide("allow"), &["m1"], ""),
        ("default", rewritten, &["m2"], ""),
    ];
    each(&cases, |(mode, output, want, text)| {
        let case = Case::new(mode).http_hook(output);
        let run = case.expect(&output.to_string(), want);
        assert!(run.result.contains(text), "{}", run.result);
        assert_eq!(case.runs(0), 1);
    });
}

/// OQ-1：四種寬鬆寫法仍擋下，各警告一次；同一會話的第二次呼叫不再警告。
#[test]
fn oq1_loose_deny_still_blocks_with_one_warning() {
    let without_event = |name: Option<&str>| {
        let mut output = decide("deny");
        let fields = output["hookSpecificOutput"].as_object_mut().unwrap();
        fields.remove("hookEventName");
        fields.extend(name.map(|n| ("hookEventName".to_string(), json!(n))));
        output.to_string()
    };
    let outputs =
        [decide("DENY").to_string(), without_event(None), without_event(Some("Stop")), format!("log\n{}", decide("deny"))];
    each(&outputs, |output| {
        let case = Case::new(BYPASS).hook_with(output, 0, json!({}));
        let calls = ["m1", "m2"].map(|m| tool("bash", run_marker(m))).to_vec();
        let case = case.replies(calls);
        let run = case.expect(output, &[]);
        assert_eq!(case.runs(0), 2, "{output}");
        let warnings = run.stderr.lines().filter(|l| l.contains("Claude Code would ignore this deny")).count();
        assert_eq!(warnings, 1, "{output}：{}", run.stderr);
    });
    let run = Case::new(BYPASS).hook(&decide("deny")).expect("標準寫法", &[]);
    assert!(!run.stderr.contains("Claude Code would ignore"), "{}", run.stderr);
}
