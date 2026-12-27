//! SA-050 / REQ-050 第 1 批：`--restricted` 移除 `bash`、`webfetch`（AC-050-01～05、12；L7）。
//!
//! 以送往 127.0.0.1 stub 的請求與 stream-json 的 `system/init` 為準；隔離 HOME、假 token。
#![cfg(unix)]

use crate::d182_support::*;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use crate::d182_support;

/// 小寫集合；`Task` 與 `Agent` 視為同一工具（REQ-016 OQ-4）。
fn set(names: &[String]) -> BTreeSet<String> {
    names
        .iter()
        .map(|n| {
            let l = n.to_ascii_lowercase();
            if l == "task" { "agent".to_string() } else { l }
        })
        .collect()
}

fn lower(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|s| s.to_ascii_lowercase()).collect()
}

fn init_tools(run: &Run) -> Vec<String> {
    let line = run.stdout.lines().find(|l| l.contains("\"subtype\":\"init\"")).unwrap_or_else(|| panic!("無 init 行：{}", run.stdout));
    let v: Value = serde_json::from_str(line).expect("init 是 JSON");
    v["tools"].as_array().unwrap().iter().filter_map(|t| t.as_str().map(str::to_string)).collect()
}

fn print_json(env: &Env, args: &[&str], settings: Value, script: Vec<Vec<Call>>, extra: &[(&'static str, String)]) -> Run {
    let mut full = vec!["--output-format", "stream-json"];
    full.extend_from_slice(args);
    let full: Vec<&str> = full.into_iter().chain(["-p", PROMPT]).collect();
    env.command_env(&full, settings, script, extra)
}

fn bypass_with_allow(rule: &str) -> Value {
    json!({"permissions": {"defaultMode": "bypassPermissions", "allow": [rule]}})
}

fn delegate() -> Call {
    call("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose"}))
}

/// AC-050-01 的斷言：沒有 bash、webfetch；有 read、write、edit、glob、grep；init 與請求相同。
fn assert_restricted_default(run: &Run, context: &str) {
    let request = set(&run.tools(0));
    for removed in ["bash", "webfetch"] {
        assert!(!request.contains(removed), "{context}：請求仍有 {removed}：{request:?}");
    }
    for kept in ["read", "write", "edit", "glob", "grep"] {
        assert!(request.contains(kept), "{context}：請求缺 {kept}：{request:?}");
    }
    assert_eq!(set(&init_tools(run)), request, "{context}：init 與請求不一致");
}

// ---- AC-050-01 ----

#[test]
fn ac050_01_print_restricted_removes_bash_and_webfetch() {
    let run = print_json(&Env::new(), &["--restricted"], json!({}), vec![], &[]);
    assert_restricted_default(&run, "-p --restricted");
}

#[test]
fn ac050_01_interactive_restricted_removes_bash_and_webfetch() {
    let (requests, screen) = Env::new().interactive(&["--restricted"], json!({}), "hi");
    let request = set(&tool_names(&requests[0]));
    assert!(!request.contains("bash") && !request.contains("webfetch"), "{request:?}\n{screen}");
    assert!(lower(&["read", "write", "edit", "glob", "grep"]).is_subset(&request), "{request:?}");
}

// ---- AC-050-02：恢復與設定來源 ----

#[test]
fn ac050_02_explicit_tools_restore_only_named() {
    let run = print_json(&Env::new(), &["--restricted", "--tools", "bash,read"], json!({}), vec![], &[]);
    assert_eq!(set(&run.tools(0)), lower(&["bash", "read"]), "{}", run.stderr);
}

#[test]
fn ac050_02_default_allowed_and_settings_do_not_restore_bash() {
    let default = print_json(&Env::new(), &["--restricted", "--tools", "default"], json!({}), vec![], &[]);
    assert!(!set(&default.tools(0)).contains("bash"), "--tools default 恢復了 bash：{:?}", default.tools(0));
    let allowed = print_json(&Env::new(), &["--restricted", "--allowed-tools", "bash"], json!({}), vec![], &[]);
    assert!(!set(&allowed.tools(0)).contains("bash"), "--allowed-tools 恢復了 bash：{:?}", allowed.tools(0));
    let settings = print_json(&Env::new(), &["--restricted"], json!({"tools": ["bash", "read"]}), vec![], &[]);
    assert!(!set(&settings.tools(0)).contains("bash"), "設定檔 tools 恢復了 bash：{:?}", settings.tools(0));
}

// ---- AC-050-03：模型呼叫被移除的 bash 不執行 ----

#[test]
fn ac050_03_removed_bash_call_does_not_run_main_and_subagent() {
    let env = Env::new();
    let probe = env.at_work("restricted-probe.txt");
    let touch = call("bash", json!({"command": format!("touch {}", probe.display())}));
    let run = env.command_env(
        &["--restricted", "-p", PROMPT],
        bypass_with_allow("Bash(touch *)"),
        vec![vec![touch.clone()]],
        &[],
    );
    assert!(!probe.exists(), "主會話執行了被移除的 bash：{}", run.stderr);
    let (text, is_error) = run.result(0);
    assert!(is_error, "工具結果應為錯誤：{text}");

    let env = Env::new();
    let probe = env.at_work("restricted-sub.txt");
    let touch = call("bash", json!({"command": format!("touch {}", probe.display())}));
    let run = env.command_env(
        &["--restricted", "-p", PROMPT],
        bypass_with_allow("Bash(touch *)"),
        vec![vec![delegate()], vec![touch]],
        &[],
    );
    assert!(!probe.exists(), "子代理執行了被移除的 bash：{}", run.stderr);
    for (i, request) in run.requests.iter().enumerate() {
        assert!(!tool_names(request).iter().any(|t| t.eq_ignore_ascii_case("bash")), "請求 {i} 仍有 bash");
    }
}

// ---- AC-050-05：啟用方式 ----

#[test]
fn ac050_05_env_variables_enable_restricted() {
    for (key, value) in [("OMMD_RESTRICTED", "1"), ("CLAUDE_CODE_RESTRICTED", "1")] {
        let run = print_json(&Env::new(), &[], json!({}), vec![], &[(key, value.to_string())]);
        assert_restricted_default(&run, key);
    }
}

#[test]
fn ac050_05_settings_env_does_not_enable_restricted() {
    let settings = json!({"env": {"OMMD_RESTRICTED": "1", "CLAUDE_CODE_RESTRICTED": "1"}});
    let run = print_json(&Env::new(), &[], settings, vec![], &[]);
    assert!(set(&run.tools(0)).contains("bash"), "設定檔 env 啟用了受限模式：{:?}", run.tools(0));
}

#[test]
fn ac050_05_flag_wins_over_env_zero() {
    let run = print_json(&Env::new(), &["--restricted"], json!({}), vec![], &[("OMMD_RESTRICTED", "0".to_string())]);
    assert!(!set(&run.tools(0)).contains("bash"), "環境 0 關閉了旗標：{:?}", run.tools(0));
}

// ---- AC-050-12（FR-050-13）與 L7：--dry-run 互斥已移除 ----

#[test]
fn ac050_12_restricted_with_dry_run_is_accepted() {
    let run = print_json(&Env::new(), &["--restricted", "--dry-run"], json!({}), vec![], &[]);
    assert!(!run.stderr.contains("Cannot use --restricted with --dry-run"), "{}", run.stderr);
    assert_restricted_default(&run, "--restricted --dry-run");
}
