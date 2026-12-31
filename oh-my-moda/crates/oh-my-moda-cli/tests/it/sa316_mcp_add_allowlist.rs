//! SA-316：`ommd mcp add`、`add-json` 不能新增白名單以外的伺服器（FR-295-09、AC-295-08）。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::Sandbox;
use serde_json::json;

const ADD: [&str; 7] = ["mcp", "add", "-s", "user", "new", "sh", "a.sh"];
const ADD_JSON: [&str; 6] = ["mcp", "add-json", "-s", "user", "new", r#"{"command": "sh", "args": ["a.sh"]}"#];

/// 執行後回傳（結束碼，stderr，使用者 MCP 設定檔內容）。
fn add(sandbox: &Sandbox, args: &[&str]) -> (Option<i32>, String, String) {
    sandbox.put("home/.claude.json", "{}");
    let out = sandbox.cli(args);
    let file = std::fs::read_to_string(sandbox.path("home/.claude.json")).unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), file)
}

#[test]
fn servers_outside_the_list_are_not_added() {
    let sandbox = Sandbox::without_servers();
    for rules in [json!([]), json!([{"serverName": "other"}]), json!([{"serverCommand": ["sh"]}, {"serverName": "new"}])] {
        sandbox.put("managed.json", json!({"allowedMcpServers": rules}));
        for args in [&ADD[..], &ADD_JSON[..]] {
            let (code, stderr, file) = add(&sandbox, args);
            assert_eq!(code, Some(1), "{rules} {args:?}: {stderr}");
            assert!(stderr.contains("'new'") && stderr.contains("allowedMcpServers"), "{stderr}");
            assert_eq!(file, "{}", "設定檔不得改變");
        }
    }
}

#[test]
fn listed_servers_are_added() {
    let sandbox = Sandbox::without_servers();
    for managed in [
        json!({}),
        json!({"allowedMcpServers": [{"serverName": "new"}]}),
        json!({"allowedMcpServers": [{"serverCommand": ["sh", "a.sh"]}]}),
    ] {
        sandbox.put("managed.json", &managed);
        for args in [&ADD[..], &ADD_JSON[..]] {
            let (code, stderr, file) = add(&sandbox, args);
            assert_eq!(code, Some(0), "{managed} {args:?}: {stderr}");
            assert!(file.contains("a.sh"), "{file}");
        }
    }
}
