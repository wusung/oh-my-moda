use super::PluginDirs;
use crate::mcp::{McpServer, McpServerEntry};
use crate::mcp_source::McpSource;
use serde_json::{json, Value};

fn dirs(plugin: &str) -> PluginDirs {
    let path = |what: &str| format!("/fake/{plugin}/{what}-directory");
    PluginDirs { plugin: plugin.into(), root: path("root"), data: path("data"), project: "/fake/project-directory".into() }
}

fn entry(value: Value) -> McpServerEntry {
    serde_json::from_value(value).unwrap()
}

fn from_plugin(plugin: &str, value: Value) -> McpServer {
    McpServer::from_plugin("s", entry(value), &dirs(plugin), "plugin.json").1
}

fn other(value: Value) -> McpServer {
    McpServer::new("s", entry(value), &crate::mcp_expand::server_vars(), "user", McpSource::User)
}

#[test]
fn substitutes_plugin_paths_once_and_names_the_server() {
    let value = json!({"command": "${CLAUDE_PLUGIN_ROOT}/run", "args": ["${CLAUDE_PLUGIN_DATA}", "${CLAUDE_PROJECT_DIR}"]});
    let (name, server) = McpServer::from_plugin("s1", entry(value), &dirs("demo"), "plugin.json");
    assert_eq!((name.as_str(), server.plugin()), ("plugin:demo:s1", Some("demo")));
    let d = dirs("demo");
    assert_eq!(server.expanded().command_line(), [format!("{}/run", d.root).as_str(), &d.data, &d.project]);
    let mut nested = dirs("demo");
    nested.root = "${CLAUDE_PLUGIN_DATA}".into();
    let (_, server) = McpServer::from_plugin("s", entry(json!({"command": "${CLAUDE_PLUGIN_ROOT}"})), &nested, "x");
    assert_eq!(server.expanded().command(), Some("${CLAUDE_PLUGIN_DATA}"), "代換進去的值不再展開");
}

/// 工具結果中的路徑原樣保留；對照：一般變數的值仍換回名稱。
#[test]
fn plugin_paths_are_not_redacted() {
    let server = from_plugin("demo", json!({"command": "c", "args": ["${CLAUDE_PROJECT_DIR}", "${PATH}"]}));
    let project = dirs("demo").project;
    let path = server.expanded().args()[1].clone();
    let shown = server.expanded().redactor().redact(&format!("{project}/a.rs {path}"));
    assert_eq!(shown, format!("{project}/a.rs ${{PATH}}"));
}

#[test]
fn stdio_servers_receive_the_variables_and_their_own_env_wins() {
    let server = from_plugin("demo", json!({"command": "c", "env": {"CLAUDE_PLUGIN_ROOT": "mine"}}));
    let env = server.expanded().env();
    assert_eq!(env["CLAUDE_PLUGIN_ROOT"], "mine");
    assert_eq!((env["CLAUDE_PLUGIN_DATA"].clone(), env["CLAUDE_PROJECT_DIR"].clone()), (dirs("demo").data, dirs("demo").project));
    assert!(from_plugin("demo", json!({"url": "https://h/mcp"})).expanded().env().is_empty());
}

#[test]
fn duplicates_between_plugins_also_compare_env() {
    let server = |plugin, env: &str| from_plugin(plugin, json!({"command": "c", "args": ["a"], "env": {"K": env}}));
    assert!(server("two", "1").duplicates(&server("one", "1")));
    assert!(!server("two", "2").duplicates(&server("one", "1")));
    assert!(!from_plugin("two", json!({"command": "c", "args": ["b"]})).duplicates(&from_plugin("one", json!({"command": "c", "args": ["a"]}))));
    // 路徑不同的外掛各自的檔案不算重複。
    let own = json!({"command": "${CLAUDE_PLUGIN_ROOT}/run"});
    assert!(!from_plugin("two", own.clone()).duplicates(&from_plugin("one", own)));
}

#[test]
fn duplicates_of_other_sources_ignore_env() {
    let mine = from_plugin("demo", json!({"command": "c", "args": ["a"], "env": {"K": "1"}}));
    assert!(mine.duplicates(&other(json!({"command": "c", "args": ["a"], "env": {"K": "2"}}))));
    assert!(!mine.duplicates(&other(json!({"command": "c", "args": ["other"]}))));
    assert!(!mine.duplicates(&other(json!({"url": "https://h/mcp"}))));
}

#[test]
fn remote_duplicates_compare_the_normalized_url_only() {
    let mine = from_plugin("demo", json!({"url": "https://Host.example/mcp", "headers": {"A": "1"}}));
    for same in ["HTTPS://host.EXAMPLE/mcp", "https://host.example:443/mcp"] {
        assert!(mine.duplicates(&other(json!({"url": same, "headers": {"A": "2"}}))), "{same}");
    }
    for different in ["https://host.example/mcq", "https://host.example/MCP", "https://host.example:8443/mcp", "http://host.example/mcp", "https://host.example/mcp?x=1"] {
        assert!(!mine.duplicates(&other(json!({"url": different}))), "{different}");
    }
    assert!(from_plugin("demo", json!({"url": "https://h"})).duplicates(&other(json!({"url": "https://h/"}))));
}

#[test]
fn lists_credential_variables_of_stdio_fields() {
    let server = from_plugin("demo", json!({"command": "c", "args": ["${NPM_TOKEN}", "${GITHUB_TOKEN}", "${CLAUDE_PLUGIN_ROOT}", "${PATH}"]}));
    // 憑證類依 FR-299-05 的清單；`GITHUB_TOKEN` 不在清單內。
    assert_eq!(server.credential_names(), ["NPM_TOKEN"]);
    let remote = from_plugin("demo", json!({"url": "https://h", "headers": {"A": "${NPM_TOKEN}"}}));
    assert!(remote.credential_names().is_empty());
}
