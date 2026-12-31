//! SA-346：`-p` 模式中 `PermissionRequest` hook 的決策（REQ-309 FR-309-13、14、16）。
//! 每個「沒有執行」都同時檢查 hook 執行的次數，否則 hook 根本沒觸發也會通過。
#![cfg(target_os = "linux")]

use crate::d196_support::{decide, each, tool, Case, Run};
use serde_json::{json, Value};

const EVENT: &str = "PermissionRequest";
const BLOCKING: &str = "blocking because onFailure";

/// 合法的 hook 輸出，`decision` 為決策物件。
fn output(decision: Value) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": EVENT, "decision": decision}})
}

fn allow() -> Value {
    output(json!({"behavior": "allow"}))
}

fn deny() -> Value {
    output(json!({"behavior": "deny"}))
}

/// 核准並把參數改為 `input`。
fn allow_as(input: Value) -> Value {
    output(json!({"behavior": "allow", "updatedInput": input}))
}

fn touch(marker: &str) -> Value {
    json!({"command": format!("touch {marker}")})
}

/// 模型執行 `touch m1`；之後加入的 hook 設在 `PermissionRequest`。
fn asks(mode: &str) -> Case {
    Case::new(mode).call("bash", touch("m1")).event(EVENT, "Bash")
}

/// 執行，核對產生的標記檔與第一個 hook 的執行次數。
fn check(case: Case, label: &str, want: &[&str], runs: usize) -> Run {
    let run = case.expect(label, want);
    assert_eq!(case.runs(0), runs, "{label}：hook 執行次數；{}", run.stderr);
    run
}

/// 需要詢問的呼叫由 hook 核准；沒有 hook 時照舊拒絕。
#[test]
fn allow_approves_a_call_that_nobody_can_answer() {
    check(asks("default"), "沒有 hook", &[], 0);
    check(asks("default").hook(&allow()), "allow", &["m1"], 1);
    let rule = json!({"ask": ["Bash(touch *)"]});
    check(asks("default").permissions(rule.clone()), "ask 規則、沒有 hook", &[], 0);
    check(asks("default").permissions(rule).hook(&allow()), "ask 規則", &["m1"], 1);
}

/// 受保護路徑可由 hook 核准。
#[test]
fn allow_approves_a_protected_path() {
    for (hooked, runs) in [(false, 0), (true, 1)] {
        let case = asks("default").call("bash", touch(".git/hooks/p"));
        let case = if hooked { case.hook(&allow()) } else { case };
        case.put("work/.git/hooks/keep", "");
        let run = case.run();
        assert_eq!(case.exists(".git/hooks/p"), hooked, "{}", run.stderr);
        assert_eq!(case.runs(0), runs, "{}", run.stderr);
    }
}

/// `deny` 的訊息送給模型，並列在 `permission_denials`。
#[test]
fn deny_tells_the_model_why() {
    let cases = [
        (output(json!({"behavior": "deny", "message": "WHY-HOOK"})), "WHY-HOOK"),
        (deny(), "Permission denied by hook"),
    ];
    for (reply, message) in cases {
        let case = asks("default").args(&["--output-format", "json"]).hook(&reply);
        let run = check(case, message, &[], 1);
        assert!(run.result.contains(message), "{}", run.result);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
        let result: Value = serde_json::from_str(&run.stdout).unwrap();
        let denials = result["permission_denials"].as_array().unwrap();
        assert_eq!(denials.len(), 1, "{denials:?}");
        assert_eq!(denials[0]["tool_name"], "bash");
        assert_eq!(denials[0]["tool_input"], touch("m1"));
        assert_eq!(denials[0]["decision_reason_type"], "hook");
    }
}

/// `interrupt` 結束回合：不再請求模型，其餘工具不執行。
#[test]
fn interrupt_ends_the_turn() {
    let both = || {
        let call = |id: &str, marker: &str| json!({"type": "tool_use", "id": id, "name": "bash", "input": touch(marker)});
        Case::new("default").replies(vec![json!([call("toolu_1", "m1"), call("toolu_2", "m2")])]).event(EVENT, "Bash")
    };
    let made = |case: &Case| case.exists("m1") || case.exists("m2");

    let case = both().hook(&output(json!({"behavior": "deny", "message": "STOP-NOW", "interrupt": true})));
    let run = case.run();
    assert!(!made(&case), "{}", run.stderr);
    assert_eq!((run.requests.len(), case.runs(0), run.code), (1, 1, Some(1)), "{}", run.stderr);
    assert!(run.stderr.contains("PermissionRequest hook ended the turn: STOP-NOW"), "{}", run.stderr);

    let case = both().hook(&deny());
    let run = case.run();
    assert!(!made(&case), "{}", run.stderr);
    assert_eq!((run.requests.len(), case.runs(0), run.code), (2, 2, Some(0)), "{}", run.stderr);
}

/// 已經確定拒絕、或不該詢問時，不執行 hook。
#[test]
fn calls_that_are_not_asked_do_not_run_the_hook() {
    let rule = json!({"deny": ["Bash(touch *)"]});
    check(asks("default").permissions(rule).hook(&allow()), "deny 規則", &[], 0);
    check(asks("dontAsk").hook(&allow()), "dontAsk", &[], 0);
    check(asks("default").args(&["--permission-prompts", "none"]).hook(&allow()), "不詢問", &[], 0);
    check(asks("bypassPermissions").hook(&deny()), "已放行", &["m1"], 0);

    let case = Case::new("default").call("bash", touch("m1")).event("PreToolUse", "Bash").hook(&decide("ask"));
    let case = case.event(EVENT, "Bash").hook(&allow());
    let run = case.expect("PreToolUse ask", &[]);
    assert_eq!((case.runs(0), case.runs(1)), (1, 0), "{}", run.stderr);
}

/// 改寫後的參數才是執行的參數，而且要重新檢查規則與格式。
#[test]
fn updated_input_is_checked_again() {
    let rewritten = || asks("default").hook(&allow_as(touch("m2")));
    check(rewritten(), "改寫", &["m2"], 1);
    check(rewritten().permissions(json!({"deny": ["Bash(touch m2)"]})), "deny 規則", &[], 1);
    check(rewritten().permissions(json!({"ask": ["Bash(touch m2)"]})), "ask 規則", &[], 1);
    let run = check(asks("default").hook(&allow_as(json!({"command": 5}))), "格式錯誤", &[], 1);
    assert!(run.result.contains("PermissionRequest hook for bash returned updatedInput that failed schema validation"), "{}", run.result);
}

/// 不是有效決策的輸出：照原本的方式拒絕。
#[test]
fn other_outputs_are_not_decisions() {
    let cases = [
        ("沒有輸出", String::new(), 0),
        ("exit 2 沒有輸出", String::new(), 2),
        ("大寫", output(json!({"behavior": "ALLOW"})).to_string(), 0),
        ("頂層 decision", json!({"decision": "approve"}).to_string(), 0),
        ("permissionDecision", json!({"hookSpecificOutput": {"hookEventName": EVENT, "permissionDecision": "allow"}}).to_string(), 0),
        ("沒有 hookEventName", json!({"hookSpecificOutput": {"decision": {"behavior": "allow"}}}).to_string(), 0),
        ("JSON 前有文字", format!("note {}", allow()), 0),
    ];
    each(&cases, |(label, text, exit)| {
        check(asks("default").hook_with(text, *exit, json!({})), label, &[], 1);
    });
}

/// `allow` 搭配非 0 結束碼仍然有效；`onFailure: "block"` 只擋失敗（exit 2 不算失敗）。
#[test]
fn exit_codes_and_on_failure() {
    let block = json!({"onFailure": "block"});
    let text = allow().to_string();
    for exit in [1, 2] {
        check(asks("default").hook_with(&text, exit, json!({})), &format!("allow、exit {exit}"), &["m1"], 1);
    }
    check(asks("default").hook_with(&text, 2, block.clone()), "allow、exit 2、block", &["m1"], 1);
    let run = check(asks("default").hook_with(&text, 1, block), "allow、exit 1、block", &[], 1);
    assert!(run.result.contains(BLOCKING), "{}", run.result);
    let slow = json!({"delay": 30, "timeout": 1, "onFailure": "block"});
    let run = check(asks("default").hook_with(&text, 0, slow), "逾時、block", &[], 1);
    assert!(run.result.contains(BLOCKING), "{}", run.result);
}

/// 任一個 `deny` 就拒絕，與順序、先後無關。
#[test]
fn any_deny_wins() {
    let late = json!({"delay": 1});
    let (allow, deny) = (allow().to_string(), deny().to_string());
    // 每列：兩個 hook 的輸出與延遲。後回覆的那個不檢查執行次數：先收到 `deny` 時它可能還沒開始。
    let cases = [
        ("allow 先回", &allow, json!({}), &deny, late.clone()),
        ("deny 在前、後回", &deny, late.clone(), &allow, json!({})),
        ("deny 先回", &allow, late.clone(), &deny, json!({})),
    ];
    for (label, first, first_extra, second, second_extra) in cases {
        let case = asks("default").hook_with(first, 0, first_extra).hook_with(second, 0, second_extra);
        let run = case.expect(label, &[]);
        assert!(run.result.contains("Permission denied by hook"), "{label}：{}", run.result);
    }
    let case = asks("default").hook_with(&allow, 0, late).hook_with(&allow, 0, json!({}));
    let run = case.expect("都是 allow", &["m1"]);
    assert_eq!((case.runs(0), case.runs(1)), (1, 1), "{}", run.stderr);
}

/// 專案設定檔損毀時一律拒絕，hook 也不能核准。
#[test]
fn a_broken_settings_file_still_denies() {
    for (text, want, runs) in [("{broken", &[][..], 0), ("{}", &["m1"], 1)] {
        let case = asks("default").hook(&allow());
        case.put("work/.claude/settings.json", text);
        check(case, text, want, runs);
    }
}

#[test]
fn hook_input() {
    let case = asks("default").hook(&allow());
    let run = case.expect("輸入", &["m1"]);
    assert_eq!(case.runs(0), 1, "{}", run.stderr);
    let input = case.input(0);
    assert_eq!(input["hook_event_name"], EVENT);
    assert_eq!(input["tool_name"], "Bash");
    assert_eq!(input["tool_input"]["command"], "touch m1");
    assert_eq!(input["permission_mode"], "default");
    assert_eq!(input["cwd"].as_str(), case.path("work").to_str());
    assert!(!input["session_id"].as_str().unwrap().is_empty());
    assert!(input.get("tool_use_id").is_none(), "{input}");
}

#[test]
fn http_hooks_decide_too() {
    check(asks("default").http_hook(&allow()), "HTTP allow", &["m1"], 1);
    let run = check(asks("default").http_hook(&deny()), "HTTP deny", &[], 1);
    assert!(run.result.contains("Permission denied by hook"), "{}", run.result);
}

/// 停用使用者 hook 的方式對這個事件同樣有效。
#[test]
fn disabled_hooks_do_not_run() {
    for flag in ["--safe-mode", "--bare"] {
        check(asks("default").args(&[flag]).hook(&allow()), flag, &[], 0);
    }
    let case = asks("default").hook(&allow());
    case.put("managed.json", &json!({"allowManagedHooksOnly": true}).to_string());
    check(case, "allowManagedHooksOnly", &[], 0);
}

/// 需要核准的技能（有 `allowed-tools`）由 hook 核准後才載入。
#[test]
fn a_skill_can_be_approved() {
    for hooked in [false, true] {
        let case = Case::new("default").replies(vec![tool("Skill", json!({"skill": "sk"}))]).event(EVENT, "Skill");
        let case = if hooked { case.hook(&allow()) } else { case };
        case.put("home/.claude/skills/sk/SKILL.md", "---\ndescription: d\nallowed-tools: Bash(ls)\n---\nSKILL-BODY\n");
        let run = case.run();
        assert_eq!(run.requests.len(), 2, "{}", run.stderr);
        assert_eq!(run.requests[1].to_string().contains("SKILL-BODY"), hooked, "{}", run.stderr);
        assert_eq!(case.runs(0), usize::from(hooked), "{}", run.stderr);
    }
}

/// `--permission-prompt-tool` 先回答時以它為準。
#[test]
fn the_prompt_tool_can_answer_first() {
    let case = asks("default").approver().hook_with(&deny().to_string(), 0, json!({"delay": 15}));
    let run = case.expect("核准工具先回答", &["m1"]);
    assert_eq!(case.approvals().len(), 1, "{}", run.stderr);
    assert!(!run.stderr.contains("Denied by PermissionRequest hook"), "{}", run.stderr);
}
