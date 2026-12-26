use super::*;
use std::fs;

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn empty_plugin_has_no_components() {
    let dir = tempfile::tempdir().unwrap();
    assert!(counts(dir.path()).is_empty());
    assert!(!present(dir.path()));
    assert!(warning(dir.path(), "demo").is_none());
}

#[test]
fn mcp_servers_from_default_file_are_counted() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), ".mcp.json", r#"{"mcpServers":{"a":{},"b":{}}}"#);
    assert_eq!(counts(dir.path()), vec![("MCP servers", 2)]);
}

#[test]
fn same_named_mcp_server_in_manifest_and_file_is_counted_once() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), ".mcp.json", r#"{"mcpServers":{"a":{}}}"#);
    write(dir.path(), ".claude-plugin/plugin.json", r#"{"name":"p","mcpServers":{"a":{},"c":{}}}"#);
    assert_eq!(counts(dir.path()), vec![("MCP servers", 2)]);
}

#[test]
fn agents_and_commands_scan_directories_recursively() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "agents/top.md", "x");
    write(dir.path(), "agents/rev/sec.md", "x");
    write(dir.path(), "commands/about.md", "x");
    write(dir.path(), "commands/notes.txt", "x");
    assert_eq!(counts(dir.path()), vec![("agents", 2), ("commands", 1)]);
}

#[test]
fn manifest_declared_agents_replace_directory_scan() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "agents/top.md", "x");
    write(dir.path(), ".claude-plugin/plugin.json", r#"{"name":"p","agents":["./custom/one.md"]}"#);
    assert_eq!(counts(dir.path()), vec![("agents", 1)]);
}

#[test]
fn output_styles_are_listed_and_count_as_present() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "output-styles/terse.md", "x");
    assert_eq!(counts(dir.path()), vec![("output styles", 1)]);
    assert!(present(dir.path()));
}

#[test]
fn manifest_declared_output_styles_alone_count_as_present() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "styles/terse.md", "x");
    write(dir.path(), "styles/nested/verbose.md", "x");
    write(dir.path(), ".claude-plugin/plugin.json", r#"{"name":"p","outputStyles":"./styles/"}"#);
    assert_eq!(counts(dir.path()), vec![("output styles", 2)]);
    assert!(present(dir.path()));
}

#[test]
fn manifest_declared_output_style_array_and_default_dir_are_unioned() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "output-styles/terse.md", "x");
    write(dir.path(), "styles/verbose.md", "x");
    write(dir.path(), "styles/notes.txt", "x");
    write(
        dir.path(),
        ".claude-plugin/plugin.json",
        r#"{"name":"p","outputStyles":["./styles/verbose.md","./output-styles","./styles"]}"#,
    );
    assert_eq!(counts(dir.path()), vec![("output styles", 2)]);
}

#[test]
fn manifest_declared_commands_object_counts_each_key() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        ".claude-plugin/plugin.json",
        r#"{"name":"p","commands":{"about":{"content":"a"},"status":{"content":"b"}}}"#,
    );
    assert_eq!(counts(dir.path()), vec![("commands", 2)]);
}

#[test]
fn warning_lists_each_kind_with_count() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), ".mcp.json", r#"{"mcpServers":{"a":{}}}"#);
    write(dir.path(), "commands/about.md", "x");
    let msg = warning(dir.path(), "demo").unwrap();
    assert!(msg.starts_with("plugin \"demo\": ommd does not load"), "{msg}");
    assert!(msg.contains("MCP servers 1, commands 1"), "{msg}");
}
