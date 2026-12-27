//! D-187：ommd 執行期間登記使用過的目錄，供清理腳本判斷使用中（`/proc/<pid>/cwd` 已不可讀）。
#![cfg(target_os = "linux")]

use crate::d114_support::pty::Pty;
use crate::d114_support::{alive, wait_for, Sandbox, READY};
use crate::d235_support::*;
use crate::d114_support;
use crate::d235_support;

const X: &str = "d1870000-0000-4000-8000-000000000001";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const ACTIVE: &str = "home/.local/state/oh-my-moda/active";

/// 由執行中的會話印出登記檔。
fn show() -> Call {
    bash("cat ~/.local/state/oh-my-moda/active/*")
}

/// 第 `i` 次呼叫印出的登記路徑（去掉啟動時間；不含執行檔）。
#[track_caller]
fn dirs(out: &Out, i: usize) -> Vec<String> {
    let result: serde_json::Value = serde_json::from_str(out.ok(i)).unwrap();
    let rows = result["stdout"].as_str().unwrap().lines().map(|row| row.split_once('\t').unwrap().1.to_string());
    rows.filter(|path| !path.ends_with("/ommd")).collect()
}

#[test]
fn entered_worktrees_stay_registered_until_exit() {
    let r = Repos::new();
    let out = r.session("proj", &["--session-id", X], vec![show(), enter("n1"), show(), keep(), show()]);
    let (main, n1) = (r.str("proj"), r.str(N1));
    assert_eq!(dirs(&out, 0), [main.clone()], "啟動時");
    assert_eq!(dirs(&out, 2), [main.clone(), n1.clone()], "進入後主目錄與 worktree 都在使用中");
    assert_eq!(dirs(&out, 4), [main, n1], "離開後保留到行程結束");
    assert!(!r.path(ACTIVE).exists(), "正常結束時刪除登記檔與本行程建立的空目錄（不留殘留目錄）");
}

/// 在提示列等待輸入時收到 SIGTERM：MCP 伺服器仍會關閉（登記不得佔用訊號處置）；留下的登記由下一次啟動清掉。
#[test]
fn sigterm_at_the_prompt_still_stops_mcp_servers() {
    let sb = Sandbox::new();
    sb.trust(&["proj"]);
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
    // linger：stdin 關閉後不會自行結束。
    let server = serde_json::json!({"command": "python3", "args": ["-I", fake, "linger"], "env": {"FAKE_MCP_PID_FILE": sb.path("pid")}});
    sb.write("mcp.json", &serde_json::json!({"mcpServers": {"t": server}}).to_string());
    let config = sb.path("mcp.json");
    let mut pty = Pty::start(&sb, &["--strict-mcp-config", "--mcp-config", config.to_str().unwrap()]);
    pty.wait_text(READY);
    let server_pid = || std::fs::read_to_string(sb.path("pid")).ok().and_then(|s| s.trim().parse::<i64>().ok());
    wait_for("MCP 伺服器啟動", || server_pid().is_some());
    std::thread::sleep(std::time::Duration::from_millis(500)); // 等工具清單取得、回到提示列

    let entries = || std::fs::read_dir(sb.path(ACTIVE)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
    let pid: i32 = entries().next().expect("登記檔").parse().unwrap();
    // SAFETY: 只對本測試啟動的 ommd 送訊號。
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    pty.exit_code();
    let server = server_pid().unwrap();
    wait_for("MCP 伺服器結束", || !alive(server));

    assert_eq!(sb.run(&["-p", "hi"]).code, Some(0));
    assert_eq!(entries().count(), 0, "殘留的登記由下一次啟動清掉");
}

/// SA-088：`import codex --dry-run` 不得在使用者 HOME 留下任何檔案或目錄（登記目錄在結束時一併刪除）。
#[test]
fn dry_run_leaves_no_registry_directories_in_home() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".codex")).unwrap();
    std::fs::write(home.path().join(".codex/config.toml"), "model = \"gpt-5\"\n").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["import", "codex", "--dry-run"])
        .env("HOME", home.path())
        .env_remove("XDG_STATE_HOME")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!home.path().join(".local").exists(), "dry-run 不得在 HOME 留下 .local 目錄");
}
