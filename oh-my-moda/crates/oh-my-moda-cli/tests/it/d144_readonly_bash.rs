//! D-144 與 D-172：唯讀的 Bash 命令免詢問，但先受工具名稱含 `*` 的規則與 `Read` 規則的各種寫法限制。
#![cfg(unix)]

use crate::d196_support::{each, Case, Run};
use serde_json::{json, Value};
use crate::d196_support;

const MODES: [&str; 5] = ["default", "acceptEdits", "plan", "dontAsk", "bypassPermissions"];

fn bash(command: &str) -> Value {
    json!({ "command": command })
}

fn failed(run: &Run) -> bool {
    run.result.contains("\"is_error\":true")
}

/// 以 `permissions` 執行 `command`；工作目錄有 `secret.txt`。
fn run(mode: &str, permissions: Value, args: &[&str], command: &str) -> Run {
    let case = Case::new(mode).permissions(permissions).args(args).call("bash", bash(command));
    case.put("work/secret.txt", "TOPSECRET\n");
    case.run()
}

#[test]
fn star_rules_come_before_the_readonly_exemption() {
    each(&MODES, |mode| {
        let free = run(mode, json!({}), &[], "ls");
        assert!(!failed(&free) && free.result.contains("secret.txt"), "{mode}：{}", free.result);
        for rule in ["*", "Ba*", "Bash"] {
            let denied = run(mode, json!({"deny": [rule]}), &[], "ls");
            assert!(failed(&denied) && denied.result.contains("No such tool available"), "{mode} {rule}：{}", denied.result);
            let asked = run(mode, json!({"ask": [rule], "allow": ["Bash"]}), &[], "ls");
            assert!(failed(&asked) && asked.result.contains("ask "), "{mode} {rule}：{}", asked.result);
            assert!(!asked.result.contains("secret.txt"), "{mode} {rule}：{}", asked.result);
        }
    });
}

/// 有人能回答時，命中 `ask` 的唯讀命令詢問一次；沒有規則時不詢問。
#[test]
fn star_ask_rules_prompt_for_readonly_commands() {
    for mode in ["default", "bypassPermissions"] {
        for (rules, asks) in [(vec!["*"], 1), (vec!["Ba*"], 1), (vec![], 0)] {
            let case = Case::new(mode).permissions(json!({ "ask": rules })).call("bash", bash("ls")).approver();
            let run = case.run();
            assert!(!failed(&run), "{mode} {rules:?}：{}", run.result);
            assert_eq!(case.approvals().len(), asks, "{mode} {rules:?}");
        }
    }
}

/// `Read(路徑)` 的別名同樣限制 `cat`；看不懂的寫法（含 `*` 又帶括號）使大範圍讀取改為詢問。
#[test]
fn read_rules_restrict_commands_under_any_name() {
    let rules = ["Read(secret.txt)", "ReadTool(secret.txt)", "read(secret.txt)"];
    each(&rules, |rule| {
        for command in ["cat secret.txt", "cat *.txt", "grep -r TOP ."] {
            for list in ["deny", "ask"] {
                let run = run("default", json!({list: [rule]}), &[], command);
                assert!(failed(&run) && !run.result.contains("TOPSECRET"), "{list} {rule} {command}：{}", run.result);
            }
        }
    });
    each(&["Read(!../x)", "ReadTool(!../x)", "Re*(secret.txt)", "*(secret.txt)", "Re*(secret.txt"], |rule| {
        for command in ["cat *.txt", "grep -r TOP ."] {
            for (permissions, args) in
                [(json!({"deny": [rule]}), vec![]), (json!({"ask": [rule]}), vec![]), (json!({}), vec!["--disallowed-tools", rule])]
            {
                let run = run("default", permissions.clone(), &args, command);
                assert!(failed(&run) && !run.result.contains("TOPSECRET"), "{permissions} {args:?} {command}：{}", run.result);
            }
        }
    });
}

/// 只寫工具名稱的 `Read` 不限制 Bash 命令（REQ-298，CC C24）；`Re*` 與它相同，兩者都移除 `read`。
#[test]
fn a_star_that_covers_read_equals_the_bare_name() {
    for rule in ["Read", "Re*"] {
        let run = run("default", json!({"deny": [rule]}), &[], "cat secret.txt");
        assert!(!failed(&run) && run.result.contains("TOPSECRET"), "{rule}：{}", run.result);
        let case = Case::new("bypassPermissions").permissions(json!({"deny": [rule]}));
        let file = case.work("secret.txt");
        let case = case.call("read", json!({ "path": file }));
        case.put("work/secret.txt", "TOPSECRET\n");
        assert!(case.run().result.contains("No such tool available"), "{rule}");
    }
}
