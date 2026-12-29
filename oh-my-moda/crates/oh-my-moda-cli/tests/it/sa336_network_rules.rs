//! SA-336（REQ-073 FR-073-03、FR-073-09）沙箱的網域權限規則與 auto 模式的分類器。
//!
//! 只連本機 stub。每個「收到 0 次」都有只差該條件的對照組收到 1 次。
//! 編號對應交接單的情境表。bwrap 無法使用時印出 `SKIPPED（未驗證）`，不代表通過。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Judged};
use crate::sa336_sandbox_net::{available, env, mode, must_contain, must_hits, run, stub, text, Stub};
use serde_json::{json, Value};

const RULE: &str = "SandboxNetworkAccess(domain:localhost)";

/// 經 proxy 連到 stub；成功輸出 OK，被擋時輸出 FAIL。
fn curl(s: &Stub) -> String {
    format!("curl -f --noproxy '' -s -m 30 http://localhost:{}/ >/dev/null && echo OK || echo FAIL", s.port)
}

fn enabled() -> Value {
    json!({"enabled": true})
}

/// default 模式，允許 Bash 與 `rules`。
fn allow(rules: &[&str]) -> Value {
    let rules = [&["Bash"][..], rules].concat();
    json!({"allow": rules})
}

/// 執行一次 `curl`：允許時收到 1 次；`refused` 為擋下時結果必須包含的文字，並收到 0 次。
fn check(env: &Env, refused: Option<&str>, what: &str) {
    let s = stub();
    let result = text(&run(env, &[curl(&s)]), 0);
    if let Some(reason) = refused {
        must_contain(&result, "FAIL");
        must_contain(&result, reason);
        must_hits(&s, 0, what);
    } else {
        must_contain(&result, "OK");
        must_hits(&s, 1, what);
    }
}

/// 專案層設定只有 `permissions`。
fn with_project(env: Env, permissions: Value) -> Env {
    std::fs::create_dir_all(env.at("work/.claude")).unwrap();
    std::fs::write(env.at("work/.claude/settings.json"), json!({"permissions": permissions}).to_string()).unwrap();
    env
}

fn with_managed(env: Env, managed: Value) -> Env {
    let path = env.at("managed.json");
    std::fs::write(&path, managed.to_string()).unwrap();
    env.var("OMMD_MANAGED_SETTINGS_FILE", path.to_str().unwrap())
}

/// 情境 1、2：兩種允許規則都放行。對照：沒有規則時擋下。
#[test]
fn allow_rules_let_the_host_through() {
    if !available("allow_rules_let_the_host_through") {
        return;
    }
    for rule in [RULE, "WebFetch(domain:localhost)"] {
        check(&env(enabled(), allow(&[rule])), None, rule);
    }
    check(&env(enabled(), allow(&[])), Some("sandbox.network.allowedDomains"), "沒有規則");
}

/// 情境 3、4：拒絕規則優先於允許清單，也不受 bypassPermissions 影響。對照：同樣設定去掉拒絕規則。
#[test]
fn deny_rules_win_over_the_allow_list_and_bypass() {
    if !available("deny_rules_win_over_the_allow_list_and_bypass") {
        return;
    }
    let sandbox = json!({"enabled": true, "network": {"allowedDomains": ["localhost"]}});
    for name in ["default", "bypassPermissions"] {
        check(&env(sandbox.clone(), mode(name)), None, name);
        for rule in [RULE, "WebFetch(domain:localhost)"] {
            let mut permissions = mode(name);
            permissions["deny"] = json!([rule]);
            check(&env(sandbox.clone(), permissions), Some("permissions.deny"), &format!("{name}：{rule}"));
        }
    }
}

/// 情境 5：規則帶連接埠時，只放行該連接埠。
#[test]
fn a_rule_with_a_port_allows_only_that_port() {
    if !available("a_rule_with_a_port_allows_only_that_port") {
        return;
    }
    let (listed, other) = (stub(), stub());
    let rule = format!("SandboxNetworkAccess(domain:localhost:{})", listed.port);
    let out = run(&env(enabled(), allow(&[&rule])), &[curl(&listed), curl(&other)]);
    must_contain(&text(&out, 0), "OK");
    must_contain(&text(&out, 1), "FAIL");
    must_hits(&listed, 1, "規則列出的連接埠");
    must_hits(&other, 0, "另一個連接埠");
}

/// 情境 6：`strictAllowlist` 生效時，專案層的規則沒有作用，使用者層的有。
#[test]
fn strict_allowlist_ignores_project_rules() {
    if !available("strict_allowlist_ignores_project_rules") {
        return;
    }
    let strict = json!({"enabled": true, "network": {"strictAllowlist": true}});
    let project = with_project(env(strict.clone(), allow(&[])), allow(&[RULE]));
    check(&project, Some("sandbox.network.strictAllowlist"), "規則在專案層");
    check(&env(strict, allow(&[RULE])), None, "規則在使用者層");
}

/// 情境 7：`allowManagedDomainsOnly` 生效時，只有 managed 的規則有作用。
#[test]
fn managed_domains_only_ignores_user_rules() {
    if !available("managed_domains_only_ignores_user_rules") {
        return;
    }
    let only = json!({"network": {"allowManagedDomainsOnly": true}});
    let user = with_managed(env(enabled(), allow(&[RULE])), json!({"sandbox": only}));
    check(&user, Some("sandbox.network.allowManagedDomainsOnly"), "規則在使用者層");
    let managed = with_managed(env(enabled(), allow(&[])), json!({"sandbox": only, "permissions": allow(&[RULE])}));
    check(&managed, None, "規則在 managed");
}

/// 情境 8：管理員鎖定沙箱時，專案層的規則沒有作用。對照：managed 沒有鎖定。
#[test]
fn a_locked_sandbox_ignores_project_rules() {
    if !available("a_locked_sandbox_ignores_project_rules") {
        return;
    }
    let project = |managed: Value| {
        with_managed(with_project(env(enabled(), allow(&[])), allow(&[RULE])), json!({"sandbox": managed}))
    };
    let locked = project(json!({"enabled": true, "allowUnsandboxedCommands": false}));
    check(&locked, Some("sandbox.network.allowedDomains"), "鎖定");
    check(&project(json!({"enabled": true})), None, "沒有鎖定");
}

/// 情境 14：`disableBypassPermissionsMode` 生效時，設定的 bypassPermissions 不放寬網路。對照：沒有這個設定。
#[test]
fn a_disabled_bypass_mode_does_not_open_the_network() {
    if !available("a_disabled_bypass_mode_does_not_open_the_network") {
        return;
    }
    let mut permissions = mode("bypassPermissions");
    check(&env(enabled(), permissions.clone()), None, "可以使用 bypassPermissions");
    permissions["disableBypassPermissionsMode"] = json!("disable");
    check(&env(enabled(), permissions), Some("sandbox.network.allowedDomains"), "bypassPermissions 已停用");
}

// ---- auto 模式 ----

/// auto 模式執行 `command`。命令本身的判斷一律允許；網路的判斷回覆 `answer`，`None` 為 HTTP 500。
fn auto(sandbox: Value, command: &str, answer: Option<&'static str>) -> Judged {
    let env = env(sandbox, mode("auto")).var("CLAUDE_CODE_MAX_RETRIES", "1");
    env.print_judged(vec![bash(command)], move |prompt| if about_network(prompt) { answer } else { Some("allow") })
}

fn about_network(prompt: &str) -> bool {
    prompt.contains("Tool: SandboxNetworkAccess\n")
}

/// 分類器收到的網路詢問，已去除空白。
fn asked(out: &Judged) -> Vec<String> {
    let network = out.prompts.iter().filter(|p| about_network(p));
    network.map(|p| p.split_whitespace().collect()).collect()
}

/// 情境 9：分類器允許時連線，詢問內容含主機與連接埠。
#[test]
fn auto_mode_connects_when_the_classifier_allows() {
    if !available("auto_mode_connects_when_the_classifier_allows") {
        return;
    }
    let s = stub();
    let out = auto(enabled(), &curl(&s), Some("allow"));
    must_contain(&text(&out.run, 0), "OK");
    must_hits(&s, 1, "分類器允許");
    let asked = asked(&out);
    assert_eq!(asked.len(), 1, "{asked:?}");
    must_contain(&asked[0], "\"host\":\"localhost\"");
    must_contain(&asked[0], &format!("\"port\":{}", s.port));
    assert!(out.status.success(), "{}", out.run.stderr);
}

/// 情境 10、11：分類器拒絕或無法使用時都不連線，原因不同；無法使用時 `-p` 以失敗結束。
#[test]
fn auto_mode_refuses_without_an_allow_from_the_classifier() {
    if !available("auto_mode_refuses_without_an_allow_from_the_classifier") {
        return;
    }
    let cases = [
        (Some("deny"), "denied by the auto mode classifier", true),
        (None, "the auto mode classifier could not decide", false),
    ];
    for (answer, reason, success) in cases {
        let s = stub();
        let out = auto(enabled(), &curl(&s), answer);
        let result = text(&out.run, 0);
        must_contain(&result, "FAIL");
        must_contain(&result, reason);
        must_hits(&s, 0, reason);
        assert!(!asked(&out).is_empty(), "要先詢問分類器");
        assert_eq!(out.status.success(), success, "{reason}：{}", out.run.stderr);
    }
}

/// 情境 12：一個命令同時連同一個目標 5 次，只詢問一次。對照：兩個連接埠是兩個目標，各問一次。
#[test]
fn auto_mode_asks_once_per_target() {
    if !available("auto_mode_asks_once_per_target") {
        return;
    }
    let s = stub();
    let command = format!("for i in 1 2 3 4 5; do ({}) & done; wait", curl(&s));
    let out = auto(enabled(), &command, Some("allow"));
    let result = text(&out.run, 0);
    assert_eq!(result.matches("OK").count(), 5, "{result}");
    must_hits(&s, 5, "每個連線都到達");
    assert_eq!(asked(&out).len(), 1);

    let (a, b) = (stub(), stub());
    let out = auto(enabled(), &format!("{}; {}", curl(&a), curl(&b)), Some("allow"));
    assert_eq!(asked(&out).len(), 2);
    must_hits(&a, 1, "第一個目標");
    must_hits(&b, 1, "第二個目標");
}

/// 情境 13：設定已決定的主機不詢問分類器。
#[test]
fn auto_mode_does_not_ask_about_listed_hosts() {
    if !available("auto_mode_does_not_ask_about_listed_hosts") {
        return;
    }
    for (key, answer, result, hits) in [("allowedDomains", "deny", "OK", 1), ("deniedDomains", "allow", "FAIL", 0)] {
        let s = stub();
        let out = auto(json!({"enabled": true, "network": {key: ["localhost"]}}), &curl(&s), Some(answer));
        must_contain(&text(&out.run, 0), result);
        must_hits(&s, hits, key);
        assert_eq!(asked(&out), Vec::<String>::new(), "{key}");
    }
}
