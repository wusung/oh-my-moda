use std::path::{Path, PathBuf};

use serde_json::json;
use tempfile::TempDir;

use crate::block::{glob_root, BlockConfig, BlockContext, Fence};
use crate::permission::path_within;

fn json_args(path: &str) -> serde_json::Value {
    json!({ "path": path })
}

/// 建立一個存在的暫存目錄當作 cwd，避免 canonicalize fail-closed 干擾測試。
/// `TempDir` Drop 時自動 `remove_dir_all`，避免 /tmp 洩漏。
fn tmp_cwd() -> TempDir {
    tempfile::Builder::new()
        .prefix("ommd-block-test-")
        .tempdir()
        .expect("create temp cwd")
}

fn cfg(reads: bool, writes: bool) -> BlockConfig {
    BlockConfig { block_reads: reads, block_writes: writes, managed_fail_closed: false }
}

fn block_decision_with_config(
    config: BlockConfig,
    tool: &str,
    args: &serde_json::Value,
    cwd: &Path,
    home: Option<&Path>,
    memory_dir: Option<&Path>,
) -> Option<String> {
    let ctx = BlockContext { cwd, home, memory_dir, scratchpad: None };
    super::block_decision_with_config(config, tool, args, &ctx)
}

/// 元件邊界：`/work/proj2` 不屬於 `/work/proj`（FR-172-15）。
#[test]
fn path_component_boundary() {
    let root = PathBuf::from("/work/proj");
    assert!(path_within(&PathBuf::from("/work/proj/sub"), &root));
    assert!(!path_within(&PathBuf::from("/work/proj2/secret.txt"), &root));
    assert!(!path_within(&PathBuf::from("/work/proj2"), &root));
    assert!(path_within(&root, &root));
}

/// blockReads 擋 cwd 外讀取（FR-172-03），訊息含鍵名與路徑（FR-172-07）。
#[test]
fn read_outside_denied() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(
        cfg(true, false),
        "read",
        &json_args("/etc/passwd"),
        cwd.path(),
        None,
        None,
    );
    let Some(m) = msg else { panic!("expected deny"); };
    assert!(m.contains("blockReadsOutsideWorkingDirectories"));
    assert!(m.contains("/etc/passwd"));
    assert!(m.contains("add the directory to working directories"));
    assert!(!m.to_ascii_lowercase().contains("sk-"));
    assert!(!m.to_ascii_lowercase().contains("api_key"));
}

/// blockReads 放行 cwd 內讀取（檔案不存在也只看父目錄在不在 cwd 內）。
#[test]
fn read_inside_allowed() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(
        cfg(true, false),
        "read",
        &json_args("main.rs"),
        cwd.path(),
        None,
        None,
    );
    assert_eq!(msg, None);
}

/// blockWrites 擋 cwd 外寫入，bypassPermissions 不生效（block 與 mode 無關）。
#[test]
fn write_outside_denied() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(
        cfg(false, true),
        "write",
        &json_args("/tmp/evil.txt"),
        cwd.path(),
        None,
        None,
    );
    let Some(m) = msg else { panic!("expected deny"); };
    assert!(m.contains("blockWritesOutsideWorkingDirectories"));
    assert!(m.contains("/tmp/evil.txt"));
}

/// blockWrites 放行 cwd 內寫入（非 settings 檔）。
#[test]
fn write_inside_allowed() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(
        cfg(false, true),
        "write",
        &json_args("main.rs"),
        cwd.path(),
        None,
        None,
    );
    assert_eq!(msg, None);
}

/// 任一層 true 即生效（any-true-wins，FR-172-02）。
#[test]
fn any_true_wins() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(cfg(true, false), "read", &json_args("/etc/passwd"), cwd.path(), None, None);
    assert!(msg.is_some());
    let _ = block_decision_with_config(cfg(false, false), "read", &json_args("/etc/passwd"), cwd.path(), None, None);
}

/// 允許規則不穿透（block 優先於 allow）。
#[test]
fn allow_does_not_penetrate() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(cfg(true, false), "read", &json_args("/tmp/x"), cwd.path(), None, None);
    assert!(msg.is_some());
}

/// settings 檔自我保護：blockWrites 下寫 cwd 內的 .claude/settings.json 仍拒絕（FR-172-06）。
#[test]
fn settings_file_write_protected() {
    let cwd = tmp_cwd();
    std::fs::create_dir_all(cwd.path().join(".claude")).expect("create .claude");
    let msg = block_decision_with_config(
        cfg(false, true),
        "write",
        &json_args(".claude/settings.json"),
        cwd.path(),
        None,
        None,
    );
    assert!(msg.is_some());
}

/// 未設任一鍵時行為零差異（FR-172-18）：block_decision 全回 None。
#[test]
fn unset_no_change() {
    let cwd = tmp_cwd();
    for tool in ["read", "write", "edit", "grep", "glob", "bash"] {
        let args = match tool {
            "bash" => json!({ "command": "echo hi" }),
            "glob" => json!({ "pattern": "src/**/*.rs" }),
            _ => json_args("main.rs"),
        };
        let msg = block_decision_with_config(cfg(false, false), tool, &args, cwd.path(), None, None);
        assert_eq!(msg, None, "tool {tool} should not be blocked when unset");
    }
}

/// 目標與上層都不存在時，解析最深的既存上層再接回其餘元件（FR-172-14 (b)）。
#[test]
fn missing_parents_follow_deepest_existing_directory() {
    let cwd = tmp_cwd();
    let run = |p: &str| block_decision_with_config(cfg(false, true), "write", &json_args(p), cwd.path(), None, None);
    assert!(run("/nonexistent-dir-xyz/file.txt").expect("denied").contains("outside the working directories"));
    assert_eq!(run("new/sub/file.txt"), None);
}

/// D-134：懸空連結依實際指向判斷；指向外部或迴圈都擋下，指向工作目錄內放行。
#[cfg(unix)]
#[test]
fn dangling_symlink_follows_target() {
    use std::os::unix::fs::symlink;
    let base = tmp_cwd();
    let cwd = base.path().join("proj");
    std::fs::create_dir_all(&cwd).unwrap();
    std::fs::create_dir_all(base.path().join("outside")).unwrap();
    symlink("../outside/new", cwd.join("out")).unwrap();
    symlink("new", cwd.join("in")).unwrap();
    symlink("loop", cwd.join("loop")).unwrap();
    let run = |p: &str| block_decision_with_config(cfg(true, true), "write", &json_args(p), &cwd, None, None);
    assert!(run("out").expect("denied").contains("outside the working directories"));
    assert!(run("loop").expect("denied").contains("fail-closed"));
    assert_eq!(run("in"), None);
    assert!(block_decision_with_config(cfg(true, false), "read", &json_args("out"), &cwd, None, None).is_some());
}

/// D-066 Redo：`collect_extra_dirs` 讀 `permissions.additionalDirectories`（CC 格式），
/// 不再讀設定檔頂層 `additionalDirectories`；project 層不匯入（FR-172-05 / OQ-2）。
fn settings_file(tag: &str, content: &str, tmp: &TempDir) -> (String, PathBuf) {
    let p = tmp.path().join(format!("{tag}.json"));
    std::fs::write(&p, content).expect("write settings file");
    (tag.to_string(), p)
}

#[test]
fn extra_dirs_reads_permissions_additional_directories() {
    let tmp = TempDir::new().expect("tmp dir");
    let layers = vec![settings_file(
        "user",
        r#"{"permissions":{"additionalDirectories":["/run/extra","rel/extra"]}}"#,
        &tmp,
    )];
    let dirs = crate::block::collect_extra_dirs(&layers);
    assert_eq!(
        dirs,
        vec![PathBuf::from("/run/extra"), PathBuf::from("rel/extra")]
    );
}

#[test]
fn extra_dirs_ignores_top_level_additional_directories() {
    let tmp = TempDir::new().expect("tmp dir");
    let layers = vec![settings_file("user", r#"{"additionalDirectories":["/run/extra"]}"#, &tmp)];
    assert!(crate::block::collect_extra_dirs(&layers).is_empty());
}

#[test]
fn extra_dirs_skips_project_layer() {
    let tmp = TempDir::new().expect("tmp dir");
    let layers = vec![settings_file(
        "project",
        r#"{"permissions":{"additionalDirectories":["/run/extra"]}}"#,
        &tmp,
    )];
    assert!(crate::block::collect_extra_dirs(&layers).is_empty());
}

#[test]
fn extra_dirs_ignores_malformed_and_wrong_types() {
    let tmp = TempDir::new().expect("tmp dir");
    let layers = vec![
        settings_file("user", "not json", &tmp),
        settings_file("user2", r#"{"permissions":{}}"#, &tmp),
        settings_file(
            "user3",
            r#"{"permissions":{"additionalDirectories":["/run/ok", 123, true]}}"#,
            &tmp,
        ),
    ];
    assert_eq!(crate::block::collect_extra_dirs(&layers), vec![PathBuf::from("/run/ok")]);
}

/// memory 讀取納入 blockReads（OQ-8）。
#[test]
fn memory_read_blocked() {
    let cwd = tmp_cwd();
    let mem = PathBuf::from("/home/user/.claude/projects/xyz/memory");
    let msg = block_decision_with_config(
        cfg(true, false),
        "memory",
        &json!({ "conversation": "{}" }),
        cwd.path(),
        None,
        Some(&mem),
    );
    assert!(msg.is_some());
}

#[test]
fn glob_root_stops_at_first_wildcard() {
    for (pattern, root) in [("link/*", "link"), ("/o/a?/b", "/o"), ("**/*", ""), ("a/[x]/../b", "a"), ("a/b.txt", "a/b.txt")] {
        assert_eq!(glob_root(pattern), PathBuf::from(root), "{pattern}");
    }
}

/// `<tmp>/proj` 為 cwd，`<tmp>/home` 為 HOME，`<tmp>/s1/scratchpad` 為本會話 scratchpad，`<tmp>/out` 在外部。
#[cfg(unix)]
struct Tree(TempDir);

#[cfg(unix)]
impl Tree {
    fn new() -> Self {
        let tmp = tmp_cwd();
        for dir in ["proj/.claude", "home/.claude/skills/s", "home/.ommd/plugins", "s1/scratchpad", "s2/scratchpad", "out"] {
            std::fs::create_dir_all(tmp.path().join(dir)).unwrap();
        }
        std::fs::write(tmp.path().join("out/g.txt"), "G").unwrap();
        Self(tmp)
    }
    fn at(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }
    fn link(&self, target: &str, name: &str) {
        std::os::unix::fs::symlink(self.at(target), self.at(name)).unwrap();
    }
    fn with<T>(&self, f: impl FnOnce(&BlockContext) -> T) -> T {
        let (cwd, home, pad) = (self.at("proj"), self.at("home"), self.at("s1/scratchpad"));
        f(&BlockContext { cwd: &cwd, home: Some(&home), memory_dir: None, scratchpad: Some(&pad) })
    }
    fn run(&self, tool: &str, args: serde_json::Value) -> Option<String> {
        self.with(|ctx| super::block_decision_with_config(cfg(true, true), tool, &args, ctx))
    }
    fn fs(&self, op: &str, rel: &str) -> Option<String> {
        self.run("fs", json!({ "operation": op, "path": self.at(rel) }))
    }
}

/// FR-172-21：`fs` 與專用工具受同樣限制。
#[cfg(unix)]
#[test]
fn fs_tool_is_fenced() {
    let t = Tree::new();
    t.link("out", "proj/link");
    for (op, path) in [("read", "out/g.txt"), ("read", "proj/link/g.txt"), ("list", "out"), ("list", "proj/link")] {
        assert!(t.fs(op, path).expect(path).contains("blockReadsOutsideWorkingDirectories"));
    }
    for path in ["out/n", "proj/link/n", "proj/.claude/settings.json"] {
        assert!(t.fs("write", path).expect(path).contains("blockWritesOutsideWorkingDirectories"));
    }
    for (op, path) in [("read", "proj/a"), ("list", "proj"), ("write", "proj/a")] {
        assert_eq!(t.fs(op, path), None, "{op} {path}");
    }
    assert_eq!(t.run("fs", json!({ "operation": "list" })), None);
}

/// FR-172-22：glob 以萬用字元之前的實際目錄判斷，列舉結果逐筆比對。
#[cfg(unix)]
#[test]
fn glob_follows_links() {
    let t = Tree::new();
    t.link("out", "proj/link");
    t.link("proj/loop", "proj/loop");
    for pattern in ["link/*", "link/g.txt", "../out/*", "loop/*"] {
        let msg = t.run("glob", json!({ "pattern": pattern })).expect(pattern);
        assert!(msg.contains("blockReadsOutsideWorkingDirectories") && msg.contains(pattern), "{msg}");
    }
    assert_eq!(t.run("glob", json!({ "pattern": "*/*" })), None);
    let fence = t.with(Fence::for_reads);
    assert!(fence.allows(Path::new("a.txt")));
    for path in ["link", "link/g.txt", "loop", "../out/g.txt"] {
        assert!(!fence.allows(Path::new(path)), "{path}");
    }
}

/// FR-172-09：自用檔可讀不可寫；settings 不在例外內；經連結離開不豁免。
#[cfg(unix)]
#[test]
fn own_files_are_readable_only() {
    let t = Tree::new();
    t.link("out", "home/.claude/skills/evil");
    let read = |p: &str| t.run("read", json!({ "path": t.at(p) }));
    for path in ["home/.claude/skills/s/SKILL.md", "home/.claude/CLAUDE.md", "home/.ommd/plugins/registry.json"] {
        assert_eq!(read(path), None, "{path}");
        assert!(t.run("write", json!({ "path": t.at(path) })).is_some(), "{path}");
    }
    for path in ["home/.claude/settings.json", "home/.ommd/token.json", "home/.claude/skills/evil/g.txt", "home/.claude/skills-x/a"] {
        assert!(read(path).is_some(), "{path}");
    }
}

/// OQ-9：只豁免本會話 scratchpad，以實際位置判斷。
#[cfg(unix)]
#[test]
fn session_scratchpad_is_exempt() {
    let t = Tree::new();
    t.link("out", "s1/scratchpad/dir");
    t.link("out/new", "s1/scratchpad/dangling");
    let both = |p: &str| ["read", "write", "edit"].map(|tool| t.run(tool, json!({ "path": t.at(p) })).is_some());
    assert_eq!(both("s1/scratchpad/a/b.txt"), [false; 3]);
    for path in ["s1/scratchpad/../../out/x", "s1/scratchpad/dir/x", "s1/scratchpad/dangling", "s2/scratchpad/x"] {
        assert_eq!(both(path), [true; 3], "{path}");
    }
    std::fs::remove_dir_all(t.at("s1/scratchpad")).unwrap();
    t.link("out", "s1/scratchpad");
    assert_eq!(both("s1/scratchpad/g.txt"), [true; 3], "scratchpad 被換成連結");
}

/// FR-172-06：`.claude` 本身是連結、settings 檔尚不存在時仍受保護。
#[cfg(unix)]
#[test]
fn settings_protected_through_linked_directory() {
    let t = Tree::new();
    std::fs::remove_dir(t.at("proj/.claude")).unwrap();
    std::fs::create_dir(t.at("proj/conf")).unwrap();
    t.link("proj/conf", "proj/.claude");
    let msg = t.run("write", json!({ "path": "conf/settings.json" }));
    assert!(msg.expect("denied").contains("settings file"));
}
