use super::{notice, rows, Row, Status};
use oh_my_moda_agent::plugin::mcp::{PluginMcp, PluginServer};
use oh_my_moda_config::denied_mcp::DeniedMcpServers;
use oh_my_moda_config::mcp::McpConfig;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

fn plugin(name: &str, servers: &[(&str, Value)]) -> PluginMcp {
    let server = |(key, value): &(&str, Value)| PluginServer {
        key: key.to_string(),
        entry: serde_json::from_value(value.clone()).unwrap(),
        source: ".mcp.json".into(),
    };
    PluginMcp {
        plugin: name.into(),
        registered: Some(name.into()),
        root: format!("/fake/{name}").into(),
        data_dir: Some(format!("/fake/data/{name}").into()),
        servers: servers.iter().map(server).collect(),
    }
}

fn run(plugins: &[PluginMcp], user: Value, disabled: &[&str]) -> Vec<Row> {
    let others = McpConfig::from_str(&json!({"mcpServers": user}).to_string()).unwrap();
    let disabled: BTreeSet<String> = disabled.iter().map(|s| s.to_string()).collect();
    rows(plugins, &others, &DeniedMcpServers::default(), &disabled, Path::new("/fake/project"))
}

fn statuses(rows: &[Row]) -> Vec<Status> {
    rows.iter().map(|r| r.status.clone()).collect()
}

#[test]
fn skips_disabled_and_duplicate_servers() {
    let same = json!({"command": "c", "args": ["a"]});
    let plugins = [plugin("one", &[("s", same.clone())]), plugin("two", &[("s", same.clone())])];
    assert_eq!(statuses(&run(&plugins, json!({}), &[])), [Status::Start, Status::Duplicate("plugin:one:s".into())]);
    // 先前的那一個被停用時，後面的照常啟動。
    assert_eq!(statuses(&run(&plugins, json!({}), &["plugin:one:s"])), [Status::Disabled, Status::Start]);
    let user = statuses(&run(&plugins[..1], json!({"u": same}), &[]));
    assert_eq!(user, [Status::Duplicate("u".into())]);
}

#[test]
fn servers_without_a_data_directory_are_unavailable_only_when_local() {
    let mut p = plugin("one", &[("l", json!({"command": "c"})), ("r", json!({"url": "https://h/mcp"}))]);
    p.data_dir = None;
    let found = statuses(&run(&[p], json!({}), &[]));
    assert!(matches!(found[0], Status::Unavailable(_)), "{found:?}");
    assert_eq!(found[1], Status::Start);
}

#[test]
fn notice_shows_the_configuration_as_written() {
    let servers = [
        ("a", json!({"command": "python3", "args": ["${CLAUDE_PLUGIN_ROOT}/srv.py"], "env": {"T": "${NPM_TOKEN}"}})),
        ("b", json!({"url": "https://mcp.example.com/mcp"})),
        ("c", json!({"command": "./go.sh"})),
    ];
    let found = run(&[plugin("demo", &servers)], json!({}), &[]);
    let text = notice::lines("demo", "demo", &found.iter().collect::<Vec<_>>());
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[1], "  a：以使用者權限執行 python3 ${CLAUDE_PLUGIN_ROOT}/srv.py（會取得環境變數 NPM_TOKEN）");
    assert_eq!(lines[2], "  b：連線到 https://mcp.example.com/mcp");
    assert_eq!(lines[3], "  c：以使用者權限執行 ./go.sh（以執行時的目前目錄解析）");
    assert!(lines[0].ends_with("停用：ommd plugin disable demo"), "{text}");
}
