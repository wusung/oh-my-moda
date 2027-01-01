use super::{load, present};
use crate::plugin::{discover, discover_loadable};
use serde_json::{json, Value};
use std::path::Path;

const SECRET: &str = "fake-secret-value";

/// 有一個技能的外掛；`manifest` 併入 `plugin.json`，`files` 為其他檔案。
fn plugin(manifest: Value, files: &[(&str, Value)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut full = json!({"name": "demo"});
    full.as_object_mut().unwrap().extend(manifest.as_object().cloned().unwrap());
    put(dir.path(), ".claude-plugin/plugin.json", &full.to_string());
    put(dir.path(), "skills/s/SKILL.md", "---\nname: s\ndescription: d\n---\nbody\n");
    for (path, value) in files {
        put(dir.path(), path, &value.to_string());
    }
    dir
}

fn put(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn servers(root: &Path) -> Vec<(String, String, String)> {
    let loaded = load(root).unwrap();
    loaded.servers.into_iter().map(|s| (s.key, s.entry.command.or(s.entry.url).unwrap(), s.source)).collect()
}

fn row(key: &str, command: &str, source: &str) -> (String, String, String) {
    (key.into(), command.into(), source.into())
}

#[test]
fn reads_default_file_and_manifest_in_order_with_later_winning() {
    for default in [json!({"mcpServers": {"a": {"command": "one"}}}), json!({"a": {"command": "one"}})] {
        let dir = plugin(json!({}), &[(".mcp.json", default)]);
        assert_eq!(servers(dir.path()), [row("a", "one", ".mcp.json")]);
    }
    let dir = plugin(
        json!({"mcpServers": ["./extra.json", {"a": {"command": "three"}, "c": {"url": "https://h/mcp"}}]}),
        &[(".mcp.json", json!({"a": {"command": "one"}})), ("extra.json", json!({"a": {"command": "two"}, "b": {"command": "b"}}))],
    );
    assert_eq!(servers(dir.path()), [row("a", "three", "plugin.json"), row("b", "b", "./extra.json"), row("c", "https://h/mcp", "plugin.json")]);
    let object = plugin(json!({"mcpServers": {"a": {"command": "one"}}}), &[]);
    assert_eq!(servers(object.path()), [row("a", "one", "plugin.json")]);
}

fn invalid() -> Vec<Value> {
    vec![
        json!({"env": {"K": SECRET}}),
        json!({"command": "", "args": [SECRET]}),
        json!({"command": "x", "args": SECRET}),
        json!({"url": "https://h", "type": "nope", "headers": {"A": SECRET}}),
        json!({"type": "stdio", "url": "https://h", "headers": {"A": SECRET}}),
        json!({"type": "http", "command": "x", "args": [SECRET]}),
        json!([SECRET]),
        json!(SECRET),
    ]
}

/// `.mcp.json` 與路徑指向的檔案：只略過該項，其他伺服器與技能照常。
#[test]
fn invalid_entry_in_a_file_skips_only_that_entry() {
    for bad in invalid() {
        let table = json!({"bad": bad, "good": {"command": "ok"}});
        for (manifest, file) in [(json!({}), ".mcp.json"), (json!({"mcpServers": "./s.json"}), "s.json")] {
            let dir = plugin(manifest, &[(file, table.clone())]);
            let loaded = discover_loadable(dir.path()).unwrap();
            assert_eq!(loaded.skills.len(), 1);
            assert_eq!(loaded.mcp.servers.len(), 1, "{table}");
            let [p] = loaded.mcp.problems.as_slice() else { panic!("{:?}", loaded.mcp.problems) };
            assert_eq!((p.server.as_deref(), p.unsupported), (Some("bad"), false));
            assert!(p.file.ends_with(file) && !format!("{p:?}").contains(SECRET), "{p:?}");
            assert!(discover(dir.path()).is_ok(), "安裝照常");
        }
    }
}

/// manifest 行內（含陣列中的物件）：整個外掛不載入；對照只改正該伺服器即載入。
#[test]
fn invalid_inline_entry_rejects_the_whole_plugin() {
    for bad in invalid() {
        for wrap in [false, true] {
            let manifest = |server: &Value| {
                let table = json!({"bad": server, "good": {"command": "ok"}});
                json!({"mcpServers": if wrap { json!([table]) } else { table }})
            };
            let dir = plugin(manifest(&bad), &[]);
            for err in [discover_loadable(dir.path()).err(), discover(dir.path()).err()] {
                let err = err.expect("應拒絕").to_string();
                assert!(err.contains("demo") && err.contains("plugin.json") && err.contains("'bad'"), "{err}");
                assert!(err.contains("整個外掛不載入") && !err.contains(SECRET), "{err}");
            }
            let fixed = plugin(manifest(&json!({"command": "fixed"})), &[]);
            assert_eq!(discover_loadable(fixed.path()).unwrap().mcp.servers.len(), 2);
        }
    }
}

#[test]
fn unsupported_settings_are_skipped_not_rejected() {
    for value in ["./a.mcpb", "./a.DXT"] {
        let dir = plugin(json!({"mcpServers": value}), &[]);
        let loaded = load(dir.path()).unwrap();
        assert!(loaded.problems[0].unsupported && loaded.servers.is_empty(), "{value}");
    }
    let dir = plugin(json!({"mcpServers": {"a": {"command": "x", "env": {"K": "${user_config.k}"}}, "b": {"command": "y"}}}), &[]);
    let loaded = load(dir.path()).unwrap();
    assert_eq!((loaded.servers.len(), loaded.problems[0].unsupported), (1, true));
}

#[test]
fn manifest_paths_must_stay_inside_the_plugin() {
    for bad in [json!("x.json"), json!("./../x.json"), json!(3), json!(["./x.json", true])] {
        let dir = plugin(json!({"mcpServers": bad}), &[("x.json", json!({}))]);
        assert!(load(dir.path()).is_err(), "{bad}");
    }
    let missing = plugin(json!({"mcpServers": "./none.json"}), &[(".mcp.json", json!({"a": {"command": "x"}}))]);
    assert_eq!(servers(missing.path()), [row("a", "x", ".mcp.json")]);
    let broken = plugin(json!({"mcpServers": "./b.json"}), &[]);
    put(broken.path(), "b.json", "{");
    assert_eq!(load(broken.path()).unwrap().problems.len(), 1);
}

#[cfg(unix)]
#[test]
fn symlinks_outside_are_rejected_for_manifest_paths_but_not_for_the_default_file() {
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "s.json", r#"{"a":{"command":"x"}}"#);
    let dir = plugin(json!({"mcpServers": "./link.json"}), &[]);
    std::os::unix::fs::symlink(outside.path().join("s.json"), dir.path().join("link.json")).unwrap();
    assert!(load(dir.path()).is_err());
    let default = plugin(json!({}), &[]);
    std::os::unix::fs::symlink(outside.path().join("s.json"), default.path().join(".mcp.json")).unwrap();
    assert_eq!(servers(default.path()), [row("a", "x", ".mcp.json")]);
}

#[test]
fn present_counts_damaged_content() {
    let dir = plugin(json!({}), &[]);
    assert!(!present(dir.path()));
    put(dir.path(), ".mcp.json", "{");
    assert!(present(dir.path()));
    assert!(present(plugin(json!({"mcpServers": 3}), &[]).path()));
}
