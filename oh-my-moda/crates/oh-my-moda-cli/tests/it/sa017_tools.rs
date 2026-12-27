//! SA-017 / REQ-016：`--tools`、設定檔 `tools` 與工具清單的單一來源（L1～L6、L8）。
//!
//! 以送往 127.0.0.1 stub 的請求與 stream-json 的 `system/init` 為準；一律隔離 HOME、假 token，
//! 不寫主機路徑。預期在未修正的程式上多數失敗（L2～L5 必須先失敗）。
#![cfg(unix)]

use crate::d182_support::*;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;
use crate::d182_support;

/// 送往模型的工具名稱（小寫，`Task` 與 `Agent` 視為同一個，依 REQ-016 OQ-4）。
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
    set(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

/// 第 `i` 個請求的工具集合。
fn req_set(run: &Run, i: usize) -> BTreeSet<String> {
    set(&run.tools(i))
}

/// stream-json 第一行 `system/init` 的 `tools`。
fn init_tools(run: &Run) -> Vec<String> {
    let line = run.stdout.lines().find(|l| l.contains("\"subtype\":\"init\"")).unwrap_or_else(|| panic!("無 init 行：{}", run.stdout));
    let v: Value = serde_json::from_str(line).expect("init 是 JSON");
    v["tools"].as_array().unwrap().iter().filter_map(|t| t.as_str().map(str::to_string)).collect()
}

/// 以 stream-json 執行 `-p`（不含 `-p` 之後的 prompt 以外參數由呼叫端給）。
fn print_json(env: &Env, args: &[&str], settings: Value, script: Vec<Vec<Call>>) -> Run {
    let mut full = vec!["--output-format", "stream-json"];
    full.extend_from_slice(args);
    env.print(&full, settings, script)
}

fn bypass_with_allow(rule: &str) -> Value {
    json!({"permissions": {"defaultMode": "bypassPermissions", "allow": [rule]}})
}

/// 委派給子代理的 Agent 呼叫（子代理本身的 subagent_type 用 general-purpose）。
fn delegate() -> Call {
    call("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose"}))
}

// ---- L1：AC-016-01～11 ----

#[test]
fn ac016_01_empty_tools_removes_all_builtins() {
    let run = print_json(&Env::new(), &["--tools", ""], json!({}), vec![]);
    assert!(init_tools(&run).is_empty(), "init: {:?}", init_tools(&run));
    assert!(run.tools(0).is_empty(), "請求：{:?}", run.tools(0));
    assert!(run.stdout.contains("\"type\":\"result\""), "沒有結果訊息：{}", run.stdout);
}

#[test]
fn ac016_02_default_matches_unset() {
    let unset = print_json(&Env::new(), &[], json!({}), vec![]);
    let default = print_json(&Env::new(), &["--tools", "default"], json!({}), vec![]);
    assert_eq!(init_tools(&unset), init_tools(&default));
    assert_eq!(unset.tools(0), default.tools(0));
    let (inter_unset, _) = Env::new().interactive(&[], json!({}), "hi");
    let (inter_default, _) = Env::new().interactive(&["--tools", "default"], json!({}), "hi");
    assert_eq!(tool_names(&inter_unset[0]), tool_names(&inter_default[0]));
}

#[test]
fn ac016_03_comma_and_space_forms_match() {
    let comma = print_json(&Env::new(), &["--tools", "Bash,Edit,Read"], json!({}), vec![]);
    let space = print_json(&Env::new(), &["--tools", "Bash", "Edit", "Read"], json!({}), vec![]);
    assert_eq!(set(&init_tools(&comma)), lower(&["bash", "edit", "read"]));
    assert_eq!(set(&init_tools(&space)), lower(&["bash", "edit", "read"]));
}

#[test]
fn ac016_04_names_are_case_insensitive() {
    // REQ-016 OQ-1（PM 2026-12-20）：小寫名作為別名保留一版，stderr 印一行 deprecation。
    let run = print_json(&Env::new(), &["--tools", "bash,read"], json!({}), vec![]);
    assert_eq!(set(&init_tools(&run)), lower(&["bash", "read"]), "{}", run.stderr);
    let notices: Vec<&str> = run.stderr.lines().filter(|l| l.contains("已棄用")).collect();
    assert_eq!(notices.len(), 1, "stderr：{}", run.stderr);
    let cased = print_json(&Env::new(), &["--tools", "Bash,Read"], json!({}), vec![]);
    assert!(!cased.stderr.contains("已棄用"), "CC 名稱不得印 deprecation：{}", cased.stderr);
}

#[test]
fn ac016_05_unknown_names_are_silently_ignored() {
    let bogus = print_json(&Env::new(), &["--tools", "Bogus"], json!({}), vec![]);
    assert!(init_tools(&bogus).is_empty(), "{:?}", init_tools(&bogus));
    for line in bogus.stdout.lines().filter(|l| !l.trim().is_empty()) {
        serde_json::from_str::<Value>(line).unwrap_or_else(|_| panic!("stdout 混入非 JSON：{line}"));
    }
    assert!(!bogus.stderr.to_lowercase().contains("unknown"), "stderr：{}", bogus.stderr);
    let mixed = print_json(&Env::new(), &["--tools", "Read,Bogus"], json!({}), vec![]);
    assert_eq!(set(&init_tools(&mixed)), lower(&["read"]));
}

#[test]
fn ac016_06_default_only_alone_expands() {
    let run = print_json(&Env::new(), &["--tools", "Read,Read,default"], json!({}), vec![]);
    assert_eq!(set(&init_tools(&run)), lower(&["read"]));
}

#[test]
fn ac016_07_allowed_tools_never_adds() {
    let run = print_json(&Env::new(), &["--tools", "Read", "--allowed-tools", "Bash"], json!({}), vec![]);
    assert_eq!(set(&init_tools(&run)), lower(&["read"]));
}

#[test]
fn ac016_08_bare_deny_removes_scoped_deny_keeps() {
    let bare = print_json(&Env::new(), &["--tools", "Bash,Read", "--disallowed-tools", "Bash"], json!({}), vec![]);
    assert_eq!(set(&init_tools(&bare)), lower(&["read"]));
    let scoped = print_json(&Env::new(), &["--tools", "Bash,Read", "--disallowed-tools", "Bash(rm *)"], json!({}), vec![]);
    assert_eq!(set(&init_tools(&scoped)), lower(&["bash", "read"]));
}

/// AC-016-09（REQ-016 FR-016-05，2026-12-25 修訂）：stub 宣告 resources 能力並提供一筆 resource；
/// 資源工具是內建工具（受 `--tools` 過濾），`mcp__*` 不移除它們，只有裸名才移除。以 init `tools` 判定。
#[test]
fn ac016_09_resource_tools_follow_builtin_rules_not_mcp_wildcard() {
    let env = Env::new();
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
    let cfg = json!({"mcpServers": {"t": {"command": "python3", "args": ["-I", fixture],
        "env": {"STUB_PAGES": "[[\"ping\"]]", "STUB_LOG": env.at_work("mcp-stub.log").display().to_string()}}}});
    let path = env.at_work("mcp.json");
    std::fs::write(&path, cfg.to_string()).unwrap();
    let path = path.display().to_string();
    let sorted = |run: &Run| {
        let mut names = init_tools(run);
        names.sort();
        names
    };
    let ping = "mcp__t__ping".to_string();
    let list = "ListMcpResourcesTool".to_string();
    let read = "ReadMcpResourceTool".to_string();

    // 1. `--tools ""`：只剩 MCP 工具，資源工具被 --tools 過濾。
    let empty = print_json(&env, &["--tools", "", "--mcp-config", &path, "--strict-mcp-config"], json!({}), vec![]);
    assert_eq!(sorted(&empty), vec![ping.clone()], "{}", empty.stderr);

    // 2. `--tools Read --disallowed-tools mcp__*`：ping 與資源工具都移除。
    let wildcard = print_json(&env, &["--tools", "Read", "--mcp-config", &path, "--strict-mcp-config", "--disallowed-tools", "mcp__*"], json!({}), vec![]);
    assert_eq!(sorted(&wildcard), vec!["read".to_string()], "{}", wildcard.stderr);

    // 3. 資源工具以裸名移除（與 ping 的全名一起）。
    let bare = print_json(
        &env,
        &["--tools", "Read", "--mcp-config", &path, "--strict-mcp-config", "--disallowed-tools", "ListMcpResourcesTool,ReadMcpResourceTool,mcp__t__ping"],
        json!({}),
        vec![],
    );
    assert_eq!(sorted(&bare), vec!["read".to_string()], "{}", bare.stderr);

    // 4. 不加 --tools，只加 `mcp__*`：ping 移除，資源工具仍在（CC 實測，FR-016-05）。
    // 註：REQ 原文另列 ReadMcpResourceDirTool；ommd 尚未實作該工具（屬 REQ-250），不在本單斷言內。
    let default_wildcard = print_json(&env, &["--mcp-config", &path, "--strict-mcp-config", "--disallowed-tools", "mcp__*"], json!({}), vec![]);
    let names = sorted(&default_wildcard);
    assert!(!names.contains(&ping), "{names:?}");
    assert!(names.contains(&list) && names.contains(&read), "資源工具不得被 mcp__* 移除：{names:?}");
    assert_eq!(names.len(), set(&names).len(), "init 不得有重複");
}

#[test]
fn ac016_10_model_call_to_removed_tool_does_not_run() {
    let env = Env::new();
    let probe = env.at_work("probe.txt");
    let touch = call("bash", json!({"command": format!("touch {}", probe.display())}));
    let run = env.print(&["--tools", "read"], bypass_with_allow("Bash(touch *)"), vec![vec![touch]]);
    assert!(!probe.exists(), "被移除的 bash 仍執行了 touch");
    let (text, is_error) = run.result(0);
    assert!(is_error && text.contains("No such tool available: bash"), "{text}");
}

/// 非 AC-016-11 驗收（PM 2026-12-25 裁決：不計入 AC-016-11）。AC-016-11 原文用 SessionStart 且須等
/// SA-346 部署後補驗；此處只用 Stop 驗證「`--tools ""` 不影響 hooks」這一件事，保留作為迴歸守門。
#[test]
fn alt_stop_hook_survives_empty_tools_not_ac016_11() {
    let env = Env::new();
    let marker = env.at_work("hook-ran.txt");
    let settings = json!({"hooks": {"Stop": [{"hooks": [{"type": "command",
        "command": format!("touch {}", marker.display())}]}]}});
    let run = env.print(&["--tools", ""], settings, vec![]);
    assert!(run.tools(0).is_empty(), "{:?}", run.tools(0));
    assert!(marker.exists(), "Stop hook 沒有執行：{}", run.stderr);
}

// ---- L3：子代理的工具也受限 ----

#[test]
fn l3_subagents_get_only_allowed_tools() {
    let run = Env::new().print(&["--tools", "read,agent"], json!({}), vec![vec![delegate()]]);
    assert!(run.requests.len() >= 3, "請求數 {}：{}", run.requests.len(), run.stderr);
    let allowed = lower(&["read", "agent"]);
    for i in 0..run.requests.len() {
        let got = req_set(&run, i);
        assert!(got.is_subset(&allowed), "請求 {i} 多出 {:?}", got.difference(&allowed).collect::<Vec<_>>());
    }
}

// ---- L4：互動模式 ----

#[test]
fn l4_interactive_cli_tools_flag() {
    let (requests, screen) = Env::new().interactive(&["--tools", "Read"], json!({}), "hi");
    assert_eq!(set(&tool_names(&requests[0])), lower(&["read"]), "{screen}");
}

#[test]
fn l4_interactive_settings_tools() {
    let (requests, screen) = Env::new().interactive(&[], json!({"tools": ["Read"]}), "hi");
    assert_eq!(set(&tool_names(&requests[0])), lower(&["read"]), "{screen}");
}

#[test]
fn l4_interactive_disallowed_bash() {
    let (requests, screen) = Env::new().interactive(&["--disallowed-tools", "bash"], json!({}), "hi");
    let got = set(&tool_names(&requests[0]));
    assert!(!got.contains("bash") && got.contains("read") && got.contains("write"), "{got:?}\n{screen}");
}

// ---- L5：模型呼叫被移除的工具不執行 ----

#[test]
fn l5_subagent_removed_bash_does_not_run() {
    let env = Env::new();
    let probe = env.at_work("sub-probe.txt");
    let touch = call("bash", json!({"command": format!("touch {}", probe.display())}));
    // 第 0 次請求（主會話）委派；第 1 次（子代理）嘗試 bash。
    let run = env.print(&["--tools", "read,agent"], bypass_with_allow("Bash(touch *)"), vec![vec![delegate()], vec![touch]]);
    assert!(!probe.exists(), "子代理執行了被移除的 bash：{}", run.stderr);
}

#[test]
fn l5_main_removed_bash_does_not_run_with_disallowed_flag() {
    let env = Env::new();
    let probe = env.at_work("dis-probe.txt");
    let touch = call("bash", json!({"command": format!("touch {}", probe.display())}));
    let run = env.print(&["--disallowed-tools", "bash"], bypass_with_allow("Bash(touch *)"), vec![vec![touch]]);
    assert!(!probe.exists(), "{}", run.stderr);
}

// ---- L6：init 與同次請求的工具一致 ----

#[test]
fn l6_init_matches_request_tools() {
    let run = print_json(&Env::new(), &["--tools", "read,agent"], json!({}), vec![]);
    let init = init_tools(&run);
    assert!(init.contains(&"Task".to_string()), "init 應顯示 Task（OQ-4）：{init:?}");
    assert_eq!(set(&init), req_set(&run, 0));
    assert_eq!(set(&init), lower(&["read", "agent"]));
}

// ---- L8：不加任何旗標與設定，工具清單與修改前相同 ----

/// 各模式各自與修改前的 golden 比對（`-p` 與互動本來就不同，L8 不要求兩者相同）。
fn check_golden(name: &str, got: &[String]) {
    let mut sorted = got.to_vec();
    sorted.sort();
    let text = format!("{}\n", sorted.join("\n"));
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/sa017_default_tools_{name}.txt"));
    if std::env::var_os("SA017_WRITE_BASELINE").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("缺 {path:?}（先以 SA017_WRITE_BASELINE=1 在修改前產生）"));
    assert_eq!(text, want, "{name} 的工具清單與修改前不同");
}

#[test]
fn l8_no_flags_print_tool_list_unchanged() {
    let print = print_json(&Env::new(), &[], json!({}), vec![]);
    check_golden("print", &print.tools(0));
}

#[test]
fn l8_no_flags_interactive_tool_list_unchanged() {
    let (inter, _) = Env::new().interactive(&[], json!({}), "hi");
    check_golden("interactive", &tool_names(&inter[0]));
}
