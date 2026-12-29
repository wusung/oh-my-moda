//! D-151（REQ-299 AC-299-15）：`deniedMcpServers` 與實際連線使用同一份展開結果。
#![cfg(unix)]

use crate::d151_support::{http, initializes, stdio, Remote, Sandbox};
use serde_json::{json, Value};
use crate::d151_support;

/// (規則的路徑, 不出現的伺服器, 仍出現的伺服器)；路徑接在 stub 網址之後。
const URL_ROWS: &[(&str, &[&str], &[&str])] = &[
    ("/${UNSET}", &["/${UNSET}"], &["/"]),
    ("/", &["/", "/${ANTHROPIC_API_KEY}", "/${MODA_API_KEY}"], &["/${UNSET}"]),
    ("/tv", &["/tv", "/${T}"], &["/ok"]),
    ("/${T}", &["/tv", "/${T}"], &["/ok"]),
    ("/df", &["/df", "/${UNSET:-df}"], &["/ok"]),
    ("/e", &["/e", "/e${EMPTY:-zz}"], &["/ok"]),
    ("/${MODA_API_KEY}", &["/", "/FAKE-C", "/${MODA_API_KEY}"], &["/ok"]),
];

fn sandbox() -> Sandbox {
    Sandbox::new().var("T", "tv").var("EMPTY", "").var("ANTHROPIC_API_KEY", "FAKE-B").var("MODA_API_KEY", "FAKE-C")
}

fn deny(sb: &Sandbox, rule: Value) {
    sb.write("managed.json", &json!({ "deniedMcpServers": [rule] }));
}

#[test]
fn ac299_15_url_rules() {
    let remote = Remote::start();
    for (rule, hidden, shown) in URL_ROWS {
        let sb = sandbox();
        deny(&sb, json!({"serverUrl": format!("{}{rule}", remote.base())}));
        let mut servers = serde_json::Map::new();
        for (kind, paths) in [("hidden", hidden), ("shown", shown)] {
            for (i, path) in paths.iter().enumerate() {
                servers.insert(format!("{kind}{i}"), http(&format!("{}{path}", remote.base()), json!({})));
            }
        }
        sb.user(Value::Object(servers));
        let run = sb.list();
        for (i, path) in hidden.iter().enumerate() {
            assert!(!run.lists(&format!("hidden{i}")), "規則 {rule} 應擋 {path}：{}", run.stdout);
        }
        for (i, path) in shown.iter().enumerate() {
            assert!(run.lists(&format!("shown{i}")), "規則 {rule} 不應擋 {path}：{}", run.stdout);
        }
        let all = remote.take();
        assert_eq!(initializes(&all).len(), shown.len(), "被擋的伺服器不得收到請求：{rule}");
        // 每個請求都只能來自允許的路徑；被擋的路徑一次都沒有。
        // reqwest（url 的 PATH 字元集）把路徑中的 `{`、`}` 送成 %7B、%7D，比對時用送出的形式。
        let sent = |p: &str| p.replace('{', "%7B").replace('}', "%7D");
        assert!(all.iter().all(|r| shown.iter().any(|p| r.target == sent(p))), "被擋的伺服器不得收到請求：{rule}：{all:?}");
    }
}

#[test]
fn ac299_15_command_rules() {
    let server = |arg: &str| json!({"command": "false", "args": [arg]});
    for (rule, hidden, shown) in [("${UNSET}", "${UNSET}", ""), ("${ANTHROPIC_API_KEY}", "FAKE-B", "")] {
        let sb = sandbox();
        deny(&sb, json!({"serverCommand": ["false", rule]}));
        sb.user(json!({"hidden": server(hidden), "shown": server(shown)}));
        let run = sb.list();
        assert!(!run.lists("hidden") && run.lists("shown"), "{rule}：{}", run.stdout);
    }
}

/// 會話：被擋的 stdio 伺服器（不論寫法）沒有啟動。
#[test]
fn ac299_15_denied_stdio_servers_do_not_start_in_a_session() {
    for rule in ["tv", "${T}"] {
        let sb = sandbox();
        let server = |arg: &str| stdio("SAME", &[arg], json!({}));
        let mut denied = vec![json!("python3")];
        denied.extend(server(rule)["args"].as_array().unwrap().clone());
        deny(&sb, json!({ "serverCommand": denied }));
        sb.user(json!({"lit": server("tv"), "var": server("${T}")}));
        sb.write("flag.json", &json!({"mcpServers": {"flag": server("${T}"), "ok": stdio("OK", &["ok"], json!({}))}}));
        let flag = sb.path("flag.json").display().to_string();
        sb.print(&["--mcp-config", &flag], &[]);
        assert!(!sb.started("SAME"), "規則 {rule}：被擋的伺服器啟動了");
        assert!(sb.started("OK"), "對照伺服器應啟動");
    }
}
