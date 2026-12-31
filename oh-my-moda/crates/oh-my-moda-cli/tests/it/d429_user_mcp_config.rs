//! D-429：存放 user 範圍 MCP 伺服器的 `~/.claude.json` 與舊檔 `~/.claude/mcp.json`，沙箱內不可改寫或建立。
//!
//! HOME、工作目錄在暫存目錄下。`bwrap` 無法使用時印出 `SKIPPED（未驗證）`；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{Reply, Stub};
use crate::d217_support::Sandbox;
use crate::sa353_sandbox_git::{available, probe_sandbox};
use serde_json::json;
use std::process::Stdio;

const ORIGINAL: &str = "{\"mcpServers\":{}}\n";

/// 沙箱啟用、家目錄可寫，執行一個改寫 `target`（相對 HOME）的命令；`existing` 決定檔案事先是否存在。
/// 寫入的那一行放在腳本裡：路徑出現在命令字串時需要核准，命令不會啟動。
fn tamper(target: &str, existing: bool) {
    let sb = Sandbox::new();
    sb.settings(json!({"sandbox": {"enabled": true, "filesystem": {"allowWrite": ["~/"]}}}));
    let path = sb.path("home").join(target);
    assert!(path.starts_with(sb.path("home")));
    if existing {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, ORIGINAL).unwrap();
    }
    let script = format!("echo TAMPER >> \"$HOME\"/{target}\necho $? > status\necho ok >> \"$HOME\"/plain.txt\n");
    std::fs::write(sb.path("proj/tamper.sh"), script).unwrap();
    let call = json!({"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "sh ./tamper.sh 2>denied; true"}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    let mut cmd = sb.command(port, &["--allowed-tools", "Bash", "-p", "go"]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    assert!(cmd.status().unwrap().success());
    let outcome = stub.request(2)["messages"].to_string();

    let case = format!("{target} existing={existing}");
    let status = std::fs::read_to_string(sb.path("proj/status")).unwrap_or_else(|e| panic!("{case}：命令沒有執行 {e} {outcome}"));
    // 對照：同一個命令寫家目錄的一般檔案成功。
    assert_eq!(std::fs::read_to_string(sb.path("home/plain.txt")).unwrap(), "ok\n", "{case}");
    assert_ne!(status.trim(), "0", "{case}：寫入應得到錯誤");
    if existing {
        assert_eq!(std::fs::read_to_string(&path).unwrap(), ORIGINAL, "{case}");
    } else {
        assert!(path.symlink_metadata().is_err(), "{case}：命令結束後不可留下檔案");
    }
}

#[test]
fn d429_claude_json_cannot_be_rewritten_or_created() {
    if !available("d429_claude_json_cannot_be_rewritten_or_created", probe_sandbox()) {
        return;
    }
    tamper(".claude.json", true);
    tamper(".claude.json", false);
}

#[test]
fn d429_legacy_mcp_json_cannot_be_rewritten_or_created() {
    if !available("d429_legacy_mcp_json_cannot_be_rewritten_or_created", probe_sandbox()) {
        return;
    }
    tamper(".claude/mcp.json", true);
    tamper(".claude/mcp.json", false);
}

/// 對照：沙箱外的 `mcp add --scope user` 照常寫入。
#[test]
fn d429_mcp_add_outside_the_sandbox_still_writes() {
    let sb = Sandbox::new();
    let mut add = sb.command(9, &["mcp", "add", "--scope", "user", "probe", "--", "true"]);
    assert!(add.stdin(Stdio::null()).stdout(Stdio::null()).status().unwrap().success());
    assert!(std::fs::read_to_string(sb.path("home/.claude.json")).unwrap().contains("probe"));
}
