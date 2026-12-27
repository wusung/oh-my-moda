//! D-219：串接命令經 hook 改寫後，依改寫後的命令逐段判定；核准工具的改寫不重驗（D-222）。
#![cfg(target_os = "linux")]

use crate::d196_support::{decide, rewrite, Case};
use serde_json::{json, Value};
use crate::d196_support;

const CHAINED: &str = "echo x a && touch m1";

fn command(text: &str) -> Value {
    json!({"command": text})
}

/// hook 的 `allow` 不能解除 deny、ask，不論命令是原本就串接，還是由 hook 改寫成串接。
#[test]
fn hook_allow_does_not_lift_deny_or_ask() {
    for list in ["deny", "ask"] {
        for mode in ["default", "bypassPermissions"] {
            let make = || Case::new(mode).permissions(json!({"allow": ["Bash"], list: ["Bash(touch *)"]}));
            let direct = make().hook(&decide("allow")).call("bash", command(CHAINED));
            let rewritten = make().hook(&rewrite(decide("allow"), command(CHAINED))).call("bash", command("echo x"));
            for (label, case) in [("allow", direct), ("改寫", rewritten)] {
                let run = case.expect(&format!("{list} {mode} {label}"), &[]);
                assert!(run.result.contains("Bash(touch *)"), "{list} {mode} {label}：{}", run.result);
            }
        }
    }
}

/// 沒有決策的 hook 改寫命令：allow 規則比對改寫後的命令，不是模型原本的命令。
#[test]
fn allow_rules_see_the_rewritten_command() {
    let make = |original: &str, updated: &str| {
        Case::new("default")
            .permissions(json!({"allow": ["Bash(echo x *)"]}))
            .hook(&rewrite(json!({}), command(updated)))
            .call("bash", command(original))
    };
    let run = make("echo x a", CHAINED).expect("改寫成串接", &[]);
    assert!(run.result.contains("「touch m1」"), "{}", run.result);
    let run = make(CHAINED, "echo x fine").run();
    assert!(!run.result.contains("\"is_error\":true") && run.result.contains("x fine"), "{}", run.result);
}

/// 核准工具以 `updatedInput` 改寫的命令照它的決定執行，不重驗 deny（照 CC，PM 裁決 D-222）；
/// 模型送出的命令命中 deny 時仍直接拒絕，不詢問核准工具。
#[test]
fn approver_rewrite_runs_as_approved() {
    let run_with = |deny: Value, original: &str| {
        let case = Case::new("default").permissions(json!({"deny": deny})).approver().call("bash", command(original));
        // `approver()` 寫入的設定原樣核准；這裡改成換掉命令
        let config = std::fs::read_to_string(case.path("mcp.json")).unwrap();
        let mut config: Value = serde_json::from_str(&config).unwrap();
        config["mcpServers"]["ap"]["env"]["APPROVER_SET"] = json!(command(CHAINED).to_string());
        case.put("mcp.json", &config.to_string());
        case
    };
    for deny in [json!([]), json!(["Bash(touch *)"])] {
        let case = run_with(deny.clone(), "mkdir x");
        case.expect(&format!("改寫 {deny}"), &["m1"]);
        assert_eq!(case.approvals().len(), 1, "{deny}");
    }
    let case = run_with(json!(["Bash(touch *)"]), CHAINED);
    let run = case.expect("原命令命中 deny", &[]);
    assert!(run.result.contains("Bash(touch *)"), "{}", run.result);
    assert!(case.approvals().is_empty(), "命中 deny 時不詢問");
}
