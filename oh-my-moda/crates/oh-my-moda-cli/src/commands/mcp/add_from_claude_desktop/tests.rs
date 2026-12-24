//! 平台檢查擋住 Linux 上的 `run`，因此直接測 `import`；用 project scope，不碰 HOME。
use super::*;
use serde_json::{json, Value};
use std::fs;

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// D-079：匯入多個條目時，既有條目（含同名）與頂層其他鍵原樣保留；沒有新條目時不寫檔。
#[test]
fn import_preserves_existing_entries() {
    let tmp = tempfile::tempdir().unwrap();
    let desktop = tmp.path().join("desktop.json");
    let target = tmp.path().join(".mcp.json");
    let existing = json!({"command": "mine", "timeout": 5000, "custom": {"k": null}});
    fs::write(&target, json!({"top": 1, "mcpServers": {"dup": existing}}).to_string()).unwrap();
    let source = json!({"mcpServers": {
        "dup": {"command": "theirs"},
        "a": {"command": "node", "args": ["x"], "env": {"K": "v"}},
        "b": {"url": "http://127.0.0.1:1/mcp"}
    }});
    fs::write(&desktop, source.to_string()).unwrap();

    assert_eq!(import(Scope::Project, tmp.path(), &desktop).unwrap(), 2);
    let want = json!({"top": 1, "mcpServers": {
        "dup": existing,
        "a": {"type": "stdio", "command": "node", "args": ["x"], "env": {"K": "v"}},
        "b": {"type": "http", "url": "http://127.0.0.1:1/mcp"}
    }});
    assert_eq!(read(&target), want);

    let before = fs::read_to_string(&target).unwrap();
    assert_eq!(import(Scope::Project, tmp.path(), &desktop).unwrap(), 0);
    assert_eq!(fs::read_to_string(&target).unwrap(), before);
}

/// D-079：目標檔根節點不是物件時回錯誤，內容不變。
#[test]
fn import_refuses_malformed_target() {
    let tmp = tempfile::tempdir().unwrap();
    let desktop = tmp.path().join("desktop.json");
    let target = tmp.path().join(".mcp.json");
    fs::write(&desktop, r#"{"mcpServers":{"a":{"command":"node"}}}"#).unwrap();
    fs::write(&target, "[1]").unwrap();
    assert!(import(Scope::Project, tmp.path(), &desktop).is_err());
    assert_eq!(fs::read_to_string(&target).unwrap(), "[1]");
}

/// D-207：依 `type` 決定類型，沒有時有 `command` 為 stdio；`command` 與 `url` 都保留。
#[test]
fn import_resolves_type_and_keeps_both_fields() {
    let tmp = tempfile::tempdir().unwrap();
    let desktop = tmp.path().join("desktop.json");
    let url = "http://127.0.0.1:1/mcp";
    let mut servers = json!({
        "both": {"command": "node", "url": url},
        "sse": {"type": "SSE", "command": "node", "url": url, "headers": {"X": "1"}},
        "odd": {"type": "ws", "url": url}
    });
    fs::write(&desktop, json!({ "mcpServers": servers }).to_string()).unwrap();
    assert_eq!(import(Scope::Project, tmp.path(), &desktop).unwrap(), 3);
    servers["both"]["type"] = json!("stdio");
    servers["sse"]["type"] = json!("sse");
    assert_eq!(read(&tmp.path().join(".mcp.json")), json!({ "mcpServers": servers }));
}

/// D-158：WSL 判定不分大小寫（`Microsoft` 與小寫 `microsoft` 都視為 WSL）。
#[test]
fn wsl_detection_is_case_insensitive() {
    assert!(is_wsl_version("Linux version 5.15 (microsoft-standard-WSL2)"));
    assert!(is_wsl_version("Linux version 5.15 (Microsoft@xyz)"));
    assert!(!is_wsl_version("Linux version 6.8.0-generic (buildd@ubuntu)"));
}
