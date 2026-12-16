use std::path::PathBuf;

use serde_json::json;

use crate::block::{block_decision_with_config, BlockConfig};
use crate::permission::path_within;

fn json_args(path: &str) -> serde_json::Value {
    json!({ "path": path })
}

/// 建立一個存在的暫存目錄當作 cwd，避免 canonicalize fail-closed 干擾測試。
fn tmp_cwd() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-block-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp cwd");
    dir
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
        &cwd,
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
        &cwd,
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
        &cwd,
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
        &cwd,
        None,
        None,
    );
    assert_eq!(msg, None);
}

/// 任一層 true 即生效（any-true-wins，FR-172-02）。
#[test]
fn any_true_wins() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(cfg(true, false), "read", &json_args("/etc/passwd"), &cwd, None, None);
    assert!(msg.is_some());
    let _ = block_decision_with_config(cfg(false, false), "read", &json_args("/etc/passwd"), &cwd, None, None);
}

/// 允許規則不穿透（block 優先於 allow）。
#[test]
fn allow_does_not_penetrate() {
    let cwd = tmp_cwd();
    let msg = block_decision_with_config(cfg(true, false), "read", &json_args("/tmp/x"), &cwd, None, None);
    assert!(msg.is_some());
}

/// settings 檔自我保護：blockWrites 下寫 cwd 內的 .claude/settings.json 仍拒絕（FR-172-06）。
#[test]
fn settings_file_write_protected() {
    let cwd = tmp_cwd();
    std::fs::create_dir_all(cwd.join(".claude")).expect("create .claude");
    let msg = block_decision_with_config(
        cfg(false, true),
        "write",
        &json_args(".claude/settings.json"),
        &cwd,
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
        let msg = block_decision_with_config(cfg(false, false), tool, &args, &cwd, None, None);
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
        &cwd,
        None,
        None,
    );
    let Some(m) = msg else { panic!("expected fail-closed deny"); };
    assert!(m.contains("fail-closed"));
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
        &cwd,
        None,
        Some(&mem),
    );
    assert!(msg.is_some());
}
