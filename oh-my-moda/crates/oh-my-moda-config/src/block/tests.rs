use std::path::PathBuf;

use serde_json::json;
use tempfile::TempDir;

use crate::block::{block_decision_with_config, BlockConfig};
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

/// canonicalize 失敗（父目錄不存在）fail-closed 拒絕寫入（FR-172-08 / FR-172-14）。
#[test]
fn canonicalize_fail_closed_denied() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(
        cfg(false, true),
        "write",
        &json_args("/nonexistent-dir-xyz/file.txt"),
        cwd.path(),
        None,
        None,
    );
    let Some(m) = msg else { panic!("expected fail-closed deny"); };
    assert!(m.contains("fail-closed"));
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
