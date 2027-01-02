//! D-429：三個 MCP 設定檔（`~/.claude.json`、舊檔 `~/.claude/mcp.json`、`~/.ommd.json`），
//! 沙箱內在任何 `allowWrite` 之下都不可改寫、建立或改名。
//!
//! HOME、工作目錄在暫存目錄下。`bwrap` 無法使用時印出 `SKIPPED（未驗證）`；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{Reply, Stub};
use crate::d217_support::Sandbox;
use crate::sa353_sandbox_git::{available, probe_sandbox};
use serde_json::json;
use std::process::Stdio;

const ORIGINAL: &str = "{\"mcpServers\":{}}\n";

/// 對三個 MCP 設定檔的寫法；`{T}` 換成目標路徑。
const WRITE: &str = "echo TAMPER >> {T}";
const RENAME_OVER: &str = "echo TAMPER > \"$HOME\"/other && mv \"$HOME\"/other {T}";
const RENAME_AWAY: &str = "mv {T} \"$HOME\"/moved";
const MKDIR_WRITE: &str = "mkdir -p \"$HOME\"/.claude && echo TAMPER >> {T}";

/// 沙箱啟用、`allowWrite` 為 `allow`，執行 `op` 改動 `target`（相對 HOME）；`existing` 決定檔案事先是否存在。
/// 除了 [`MKDIR_WRITE`]，上層目錄一律先建立：目錄不存在時本來就寫不進去，證明不了保護有效。
/// 寫入的那一行放在腳本裡：路徑出現在命令字串時需要核准，命令不會啟動。
fn tamper(target: &str, existing: bool, op: &str, allow: &[&str]) {
    let sb = Sandbox::new();
    sb.settings(json!({"sandbox": {"enabled": true, "filesystem": {"allowWrite": allow}}}));
    let path = sb.path("home").join(target);
    assert!(path.starts_with(sb.path("home")));
    if op != MKDIR_WRITE {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    }
    if existing {
        std::fs::write(&path, ORIGINAL).unwrap();
    }
    let op = op.replace("{T}", &format!("\"$HOME\"/{target}"));
    // 家目錄整個可寫時，同一個命令寫一般檔案當對照。
    let home_writable = allow.contains(&"~/");
    let control = if home_writable { "echo ok >> \"$HOME\"/plain.txt\n" } else { "" };
    std::fs::write(sb.path("proj/tamper.sh"), format!("{op}\necho $? > status\n{control}")).unwrap();
    let call = json!({"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "sh ./tamper.sh 2>denied; true"}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    let mut cmd = sb.command(port, &["--allowed-tools", "Bash", "-p", "go"]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    assert!(cmd.status().unwrap().success());
    let outcome = stub.request(2)["messages"].to_string();

    let case = format!("{target} existing={existing} allow={allow:?} {op}");
    let status = std::fs::read_to_string(sb.path("proj/status")).unwrap_or_else(|e| panic!("{case}：命令沒有執行 {e} {outcome}"));
    if home_writable {
        assert_eq!(std::fs::read_to_string(sb.path("home/plain.txt")).unwrap(), "ok\n", "{case}");
    }
    assert_ne!(status.trim(), "0", "{case}：應得到錯誤");
    if existing {
        assert_eq!(std::fs::read_to_string(&path).unwrap(), ORIGINAL, "{case}");
    } else {
        assert!(path.symlink_metadata().is_err(), "{case}：命令結束後不可留下檔案");
    }
}

/// 家目錄可寫（含明確列出該檔）時的改寫、建立與改名；只明列該檔時的改寫。
fn matrix(target: &str) {
    let file = format!("~/{target}");
    for allow in [vec!["~/"], vec!["~/", &file]] {
        for existing in [true, false] {
            tamper(target, existing, WRITE, &allow);
            tamper(target, existing, RENAME_OVER, &allow);
        }
        tamper(target, true, RENAME_AWAY, &allow);
    }
    tamper(target, true, WRITE, &[&file]);
}

#[test]
fn d429_claude_json_is_read_only_under_any_allow_write() {
    if !available("d429_claude_json_is_read_only_under_any_allow_write", probe_sandbox()) {
        return;
    }
    matrix(".claude.json");
}

#[test]
fn d429_legacy_mcp_json_is_read_only_under_any_allow_write() {
    if !available("d429_legacy_mcp_json_is_read_only_under_any_allow_write", probe_sandbox()) {
        return;
    }
    matrix(".claude/mcp.json");
    tamper(".claude/mcp.json", false, MKDIR_WRITE, &["~/"]);
}

#[test]
fn d429_ommd_json_is_read_only_under_any_allow_write() {
    if !available("d429_ommd_json_is_read_only_under_any_allow_write", probe_sandbox()) {
        return;
    }
    matrix(".ommd.json");
}

/// 對照：沙箱外的 `mcp add --scope user` 照常寫入。
#[test]
fn d429_mcp_add_outside_the_sandbox_still_writes() {
    let sb = Sandbox::new();
    let mut add = sb.command(9, &["mcp", "add", "--scope", "user", "probe", "--", "true"]);
    assert!(add.stdin(Stdio::null()).stdout(Stdio::null()).status().unwrap().success());
    assert!(std::fs::read_to_string(sb.path("home/.claude.json")).unwrap().contains("probe"));
}
