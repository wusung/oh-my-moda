//! D-079 Redo：新增或移除 MCP server 只動那一條，其他條目與頂層其他鍵原樣保留；
//! user／local 不需核准；舊檔 `~/.claude/mcp.json` 的條目標示來源。
//!
//! HOME 一律為 tempdir，不碰使用者的設定檔。`add-from-claude-desktop` 只支援 Mac 與 WSL，
//! 測試在 `src/commands/mcp/add_from_claude_desktop/tests.rs`。

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

struct Env {
    _tmp: tempfile::TempDir,
    home: PathBuf,
    project: PathBuf,
}

impl Env {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let project = tmp.path().join("proj");
        std::fs::create_dir_all(home.join(".claude")).unwrap();
        std::fs::create_dir_all(&project).unwrap();
        // 與 `std::env::current_dir()` 相同的解析結果（tempdir 可能經過 symlink）。
        let project = project.canonicalize().unwrap();
        Env { _tmp: tmp, home, project }
    }

    fn mcp(&self, args: &[&str]) -> assert_cmd::assert::Assert {
        Command::cargo_bin("ommd")
            .unwrap()
            .current_dir(&self.project)
            .env("HOME", &self.home)
            .env("OMMD_MANAGED_SETTINGS_FILE", self.home.join("no-managed.json"))
            .env_remove("OMMD_SETTINGS_FILE")
            .env_remove("OMD_SETTINGS_FILE")
            .env_remove("OMD_MANAGED_SETTINGS_FILE")
            .env_remove("OMMD_SETTING_SOURCES")
            .arg("mcp")
            .args(args)
            .assert()
    }

    fn old_file(&self) -> PathBuf {
        self.home.join(".claude/mcp.json")
    }

    fn file(&self, scope: &str) -> PathBuf {
        match scope {
            "user" => self.home.join(".claude.json"),
            "project" => self.project.join(".mcp.json"),
            _ => self.home.join(".ommd.json"),
        }
    }

    /// 該範圍設定檔的內容：`servers` 放在該範圍的 `mcpServers`，另有頂層與其他專案的鍵。
    fn document(&self, scope: &str, servers: Value) -> Value {
        let other = json!({"allowedTools": ["a"], "mcpServers": {"inner": {"command": "q", "timeout": 1}}});
        let mut doc = json!({"topKey": {"x": [1, 2]}, "nullKey": null, "projects": {"/other": other}});
        if scope == "local" {
            let key = self.project.to_string_lossy().into_owned();
            doc["projects"][key] = json!({"history": ["h"], "mcpServers": servers});
        } else {
            doc["mcpServers"] = servers;
        }
        doc
    }
}

const SCOPES: [&str; 3] = ["user", "project", "local"];

/// Claude Code 風格的既有條目：含 ommd 不認得的欄位，沒有 `approved`。
fn foreign() -> Value {
    json!({
        "stdio1": {"type": "stdio", "command": "node", "args": ["a"], "timeout": 5000, "custom": {"k": null}},
        "web": {"url": "http://127.0.0.1:1/mcp", "type": "http", "timeout": 9, "custom": [1]},
        "legacy": {"transport": "sse", "url": "http://127.0.0.1:1/sse"}
    })
}

fn with(mut servers: Value, name: &str, entry: Value) -> Value {
    servers[name] = entry;
    servers
}

fn write(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_string(value).unwrap()).unwrap();
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[cfg(unix)]
fn chmod(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// AC-1、AC-3：三個檔的 `add`／`add-json`／`remove` 都只動指定的那一條。
#[test]
fn add_and_remove_touch_only_the_named_entry() {
    for scope in SCOPES {
        let e = Env::new();
        let path = e.file(scope);
        write(&path, &e.document(scope, foreign()));

        e.mcp(&["add", "-s", scope, "new1", "--", "node", "-v"]).success();
        let one = with(foreign(), "new1", json!({"type": "stdio", "command": "node", "args": ["-v"]}));
        assert_eq!(read(&path), e.document(scope, one.clone()), "add {scope}");

        e.mcp(&["add-json", "-s", scope, "new2", r#"{"command":"true","approved":false,"scope":"user"}"#]).success();
        let two = with(one, "new2", json!({"type": "stdio", "command": "true"}));
        assert_eq!(read(&path), e.document(scope, two), "add-json {scope}");

        e.mcp(&["remove", "-s", scope, "new1"]).success();
        e.mcp(&["remove", "-s", scope, "new2"]).success();
        assert_eq!(read(&path), e.document(scope, foreign()), "remove {scope}");
    }
}

/// 裁決 5：移除最後一條保留 `"mcpServers": {}`；檔案不存在時移除失敗且不建立檔案。
#[test]
fn removing_last_entry_keeps_empty_object() {
    for scope in SCOPES {
        let e = Env::new();
        let path = e.file(scope);
        e.mcp(&["remove", "-s", scope, "only"]).failure();
        assert!(!path.exists(), "{scope}：不得建立空檔");
        write(&path, &e.document(scope, json!({"only": {"command": "true"}})));
        e.mcp(&["remove", "-s", scope, "only"]).success();
        assert_eq!(read(&path), e.document(scope, json!({})), "{scope}");
    }
}

/// AC-2：舊檔移除同名條目時，其他條目與頂層其他鍵不變；只在舊檔的條目也能移除，且不建立新檔。
#[test]
fn remove_from_old_file_preserves_the_rest() {
    let e = Env::new();
    let old = |servers: Value| json!({"keep": 1, "mcpServers": servers});
    write(&e.file("user"), &e.document("user", with(foreign(), "dup", json!({"command": "new"}))));
    write(&e.old_file(), &old(with(foreign(), "dup", json!({"command": "old"}))));
    e.mcp(&["remove", "-s", "user", "dup"]).success();
    assert_eq!(read(&e.old_file()), old(foreign()));
    assert_eq!(read(&e.file("user")), e.document("user", foreign()));

    std::fs::remove_file(e.file("user")).unwrap();
    e.mcp(&["remove", "-s", "user", "web"]).success();
    assert!(read(&e.old_file())["mcpServers"].get("web").is_none());
    assert!(!e.file("user").exists());
}

/// 新增 user server 不把舊檔條目帶進新檔（`add` 與 `add-json`）；舊檔同名條目不擋，只寫新檔（D-158）。
#[test]
fn adding_does_not_migrate_old_entries() {
    let e = Env::new();
    write(&e.old_file(), &json!({"mcpServers": foreign()}));
    let before = std::fs::read_to_string(e.old_file()).unwrap();
    e.mcp(&["add", "-s", "user", "n1", "true"]).success();
    e.mcp(&["add-json", "-s", "user", "n2", r#"{"command":"true"}"#]).success();
    e.mcp(&["add-json", "-s", "user", "web", r#"{"command":"true"}"#]).success();
    e.mcp(&["add-json", "-s", "user", "web", r#"{"command":"true"}"#])
        .failure()
        .stderr(predicate::str::contains("已存在"));
    let entry = json!({"type": "stdio", "command": "true"});
    assert_eq!(
        read(&e.file("user")),
        json!({"mcpServers": {"n1": entry, "n2": entry, "web": entry}})
    );
    assert_eq!(std::fs::read_to_string(e.old_file()).unwrap(), before);
}

/// AC-4：不是合法 JSON、根節點或 `mcpServers` 不是物件 → 非零結束並指出檔案，內容不變。
#[test]
fn malformed_files_are_left_untouched() {
    for scope in SCOPES {
        let e = Env::new();
        let path = e.file(scope);
        let bad_servers = e.document(scope, json!(["x"])).to_string();
        for content in ["{ not json", "[1]", bad_servers.as_str()] {
            std::fs::write(&path, content).unwrap();
            for args in [
                vec!["add", "-s", scope, "n", "true"],
                vec!["add-json", "-s", scope, "n", r#"{"command":"true"}"#],
                vec!["remove", "-s", scope, "n"],
            ] {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                e.mcp(&args).failure().stderr(predicate::str::contains(name));
                assert_eq!(std::fs::read_to_string(&path).unwrap(), content, "{scope} {args:?}");
            }
        }
    }
}

/// AC-4（local）：`projects` 或本專案區段不是物件時拒絕覆寫。
#[test]
fn malformed_local_sections_are_left_untouched() {
    let e = Env::new();
    let path = e.file("local");
    let key = e.project.to_string_lossy().into_owned();
    for content in [json!({"projects": [1]}).to_string(), json!({"projects": {key: 5}}).to_string()] {
        std::fs::write(&path, &content).unwrap();
        e.mcp(&["add", "-s", "local", "n", "true"]).failure();
        e.mcp(&["remove", "-s", "local", "n"]).failure();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), content);
    }
}

/// AC-5：權限。`~/.claude.json`、`.mcp.json` 沿用原檔；`~/.ommd.json` 一律 0600；
/// 新建的 `~/.claude.json` 為 0600，新建的 `.mcp.json` 與一般新檔相同。不留暫存檔。
#[cfg(unix)]
#[test]
fn file_permissions() {
    for (scope, before, after) in [("user", 0o640, 0o640), ("project", 0o664, 0o664), ("local", 0o644, 0o600)] {
        let e = Env::new();
        let path = e.file(scope);
        write(&path, &e.document(scope, foreign()));
        chmod(&path, before);
        e.mcp(&["add", "-s", scope, "n", "true"]).success();
        assert_eq!(mode(&path), after, "add {scope}");
        chmod(&path, before);
        e.mcp(&["remove", "-s", scope, "n"]).success();
        assert_eq!(mode(&path), after, "remove {scope}");
        for entry in std::fs::read_dir(path.parent().unwrap()).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(!name.contains(".tmp"), "殘留暫存檔 {name}");
        }
    }
    let e = Env::new();
    let plain = e.project.join("plain");
    std::fs::write(&plain, "").unwrap();
    for scope in SCOPES {
        e.mcp(&["add", "-s", scope, "n", "true"]).success();
        let want = if scope == "project" { mode(&plain) } else { 0o600 };
        assert_eq!(mode(&e.file(scope)), want, "新建 {scope}");
    }
}

/// AC-5：設定檔是 symlink 時寫到目標檔，symlink 保留（含目標尚未建立的情況）。
#[cfg(unix)]
#[test]
fn symlinked_files_stay_symlinks() {
    for scope in SCOPES {
        let e = Env::new();
        let path = e.file(scope);
        let shared = path.parent().unwrap().join("shared");
        std::fs::create_dir_all(&shared).unwrap();
        let target = shared.join("real.json");
        std::os::unix::fs::symlink("shared/real.json", &path).unwrap();

        e.mcp(&["add", "-s", scope, "first", "true"]).success();
        assert!(target.is_file(), "{scope}：應建立 symlink 的目標檔");

        write(&target, &e.document(scope, foreign()));
        e.mcp(&["add", "-s", scope, "n", "true"]).success();
        let want = with(foreign(), "n", json!({"type": "stdio", "command": "true"}));
        assert_eq!(read(&target), e.document(scope, want), "{scope}");
        e.mcp(&["remove", "-s", scope, "n"]).success();
        assert_eq!(read(&target), e.document(scope, foreign()), "{scope}");
        assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink(), "{scope}");
    }
}

/// AC-6：user、local 條目沒有 `approved`（或留有舊的 `approved:false`）都不顯示待核准並做健康檢查。
#[test]
fn user_and_local_servers_need_no_approval() {
    for scope in ["user", "local"] {
        let e = Env::new();
        let servers = json!({
            "plain": {"type": "stdio", "command": "true"},
            "stale": {"type": "stdio", "command": "true", "approved": false}
        });
        write(&e.file(scope), &e.document(scope, servers));
        e.mcp(&["list"])
            .success()
            .stdout(predicate::str::contains("Pending approval").not())
            .stdout(predicate::str::contains("健康檢查：").count(2));
        for name in ["plain", "stale"] {
            e.mcp(&["get", name])
                .success()
                .stdout(predicate::str::contains("Pending approval").not())
                .stdout(predicate::str::contains("核准：已核准"))
                .stdout(predicate::str::contains("健康檢查：未執行").not())
                .stdout(predicate::str::contains("健康檢查："));
        }
    }
}

/// AC-6：未核准的 project 條目仍顯示待核准，且不啟動命令（即使條目自帶 `approved:true`）。
#[test]
fn unapproved_project_server_is_pending_and_not_started() {
    let e = Env::new();
    let marker = e.project.join("started");
    let entry = json!({"type": "stdio", "command": "touch", "args": [marker], "approved": true});
    write(&e.file("project"), &json!({"mcpServers": {"p": entry}}));
    e.mcp(&["list"]).success().stdout(predicate::str::contains("Pending approval"));
    e.mcp(&["get", "p"]).success().stdout(predicate::str::contains("Pending approval"));
    assert!(!marker.exists(), "未核准的伺服器不得啟動");
}

/// AC-7：`list`／`get` 標示舊檔來源；新位置（含同名）不標示；來源資訊不寫進設定檔。
#[test]
fn old_file_entries_are_labelled() {
    const LABEL: &str = "~/.claude/mcp.json";
    let e = Env::new();
    let server = json!({"type": "stdio", "command": "true"});
    write(&e.file("user"), &json!({"mcpServers": {"both": server}}));
    write(&e.old_file(), &json!({"mcpServers": {"both": {"command": "OLD-CMD"}, "oldonly": server}}));
    let before = (read(&e.file("user")), read(&e.old_file()));

    let out = e.mcp(&["list"]).success().get_output().stdout.clone();
    let out = String::from_utf8(out).unwrap();
    assert_eq!(out.matches(LABEL).count(), 1, "{out}");
    assert!(!out.contains("OLD-CMD"), "{out}");
    let rows: Vec<&str> = out.lines().collect();
    let row = rows.iter().position(|l| l.starts_with("oldonly ")).unwrap();
    assert!(rows[row..].join("\n").contains(LABEL), "標示須在 oldonly 之下：{out}");

    e.mcp(&["get", "oldonly"]).success().stdout(predicate::str::contains(LABEL));
    e.mcp(&["get", "both"]).success().stdout(predicate::str::contains("mcp.json").not());
    assert_eq!((read(&e.file("user")), read(&e.old_file())), before);
}
