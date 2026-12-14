use super::*;
use oh_my_moda_config::settings::{PermissionsSettings, WorktreeSettings};
use oh_my_moda_config::settings::Settings;

fn test_settings() -> Settings {
    Settings {
        permissions: PermissionsSettings {
            block_writes_outside_working_directories: false,
            ..Default::default()
        },
        worktree: WorktreeSettings::default(),
        ..Default::default()
    }
}

#[test]
fn test_lexical_normalize() {
    let p = Path::new("/a/b/../c");
    assert_eq!(lexical_normalize(p), Path::new("/a/c"));
}

#[test]
fn test_path_within() {
    assert!(path_within(Path::new("/a/b/c"), Path::new("/a/b")));
    assert!(!path_within(Path::new("/a/b2/c"), Path::new("/a/b")));
}

#[test]
fn test_is_write_tool() {
    assert!(is_write_tool("write", &serde_json::json!({})));
    assert!(is_write_tool("edit", &serde_json::json!({})));
    assert!(!is_write_tool("read", &serde_json::json!({})));
    assert!(is_write_tool(
        "fs",
        &serde_json::json!({"operation": "write"})
    ));
    assert!(!is_write_tool(
        "fs",
        &serde_json::json!({"operation": "read"})
    ));
}

#[test]
fn test_tool_main_path() {
    let p = tool_main_path("read", &serde_json::json!({"path": "/foo/bar"}));
    assert_eq!(p.as_deref(), Some(Path::new("/foo/bar")));
    // Bash：提取第一個絕對/tilde 路徑；無則整個命令當路徑檢查
    let p = tool_main_path("bash", &serde_json::json!({"command": "cat /etc/passwd"}));
    assert_eq!(p.as_deref(), Some(Path::new("/etc/passwd")));
    let p = tool_main_path("bash", &serde_json::json!({"command": "ls"}));
    assert_eq!(p.as_deref(), Some(Path::new("ls")));
    let p = tool_main_path("bash", &serde_json::json!({"command": "~/notes.md"}));
    assert_eq!(p.as_deref(), Some(Path::new("~/notes.md")));
}

#[test]
fn test_is_write_tool_bash() {
    assert!(is_write_tool("bash", &serde_json::json!({"command": "rm /tmp/x"})));
    assert!(is_write_tool("bash", &serde_json::json!({"command": "echo hi > out.txt"})));
    assert!(is_write_tool("bash", &serde_json::json!({"command": "cargo build"})));
    assert!(!is_write_tool("bash", &serde_json::json!({"command": "ls -la"})));
    assert!(!is_write_tool("bash", &serde_json::json!({"command": "cat /etc/passwd"})));
    assert!(!is_write_tool("read", &serde_json::json!({"path": "/foo"})));
}
