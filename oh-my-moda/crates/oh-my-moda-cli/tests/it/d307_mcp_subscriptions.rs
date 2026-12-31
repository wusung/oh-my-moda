//! D-307 AC-9：新版 stdio 伺服器的工具清單在會話中變動時，模型會拿到新的清單。
//!
//! 訂閱請求的內容、次數與失敗處理在 `oh-my-moda-mcp` 的 `d307_subscriptions` 測試。

use crate::d217_support::{stub::Stub, Sandbox, STEP};
use crate::sa305_support::run;
use serde_json::json;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_discover_server.py");

/// 假 server 在第一次呼叫的回覆之後送出變動通知，最晚在第二次呼叫的回覆之前收到。
/// 對照：伺服器宣告 `listChanged: false` 時沒有訂閱，清單不變。
#[test]
fn d307_model_sees_tools_added_during_the_session() {
    for (mode, last) in [("discover_listen", &["mcp__t__echo", "mcp__t__extra"][..]), ("discover_listen_false", &["mcp__t__echo"])] {
        let server = json!({"command": "python3", "args": ["-I", SERVER, mode], "env": {}});
        let call = ("mcp__t__echo", json!({"text": "hi"}));
        let r = run(&[("t", server)], &[call.clone(), call], &["--permission-mode", "bypassPermissions"]);
        assert!(r.ok, "{mode}: {}", r.stderr);
        assert_eq!(r.requests.len(), 3, "{mode}: {}", r.stderr);
        assert!(r.tool_result(2).to_string().contains("hi"), "{mode}: {}", r.tool_result(2));
        // 只看伺服器的工具，不含資源工具。
        let tools = |i: usize| -> Vec<String> { r.mcp_tools(i).into_iter().filter(|name| name.starts_with("mcp__")).collect() };
        assert_eq!(tools(0), ["mcp__t__echo"], "{mode}");
        assert_eq!(tools(2), last, "{mode}");
    }
}

/// ommd 在探測期間收到 SIGTERM：伺服器因此結束，不會被當成自行結束而再啟動一次。
/// 訊號只送給 ommd，或送給整個行程群組（`ommd respawn` 的做法）。重複的那次啟動與行程結束競爭，所以執行多次。
#[cfg(unix)]
#[test]
fn d307_servers_are_not_restarted_while_exiting() {
    for round in 0..20 {
        let group = round % 2 == 1;
        let sandbox = Sandbox::new();
        let log = sandbox.path("starts");
        // 不回應任何請求，stdin 關閉時結束。
        let script = format!("echo start >> '{}'; exec cat > /dev/null", log.display());
        let server = json!({"type": "stdio", "command": "sh", "args": ["-c", script], "approved": true});
        std::fs::write(sandbox.path("home/.claude.json"), json!({"mcpServers": {"t": server}}).to_string()).unwrap();
        let (_stub, port) = Stub::start(vec![]);
        let mut cmd = sandbox.command(port, &["-p", "go"]);
        std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
        let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let deadline = Instant::now() + STEP;
        while std::fs::read_to_string(&log).unwrap_or_default().is_empty() {
            assert!(Instant::now() < deadline, "第 {round} 次：伺服器沒有啟動");
            std::thread::sleep(Duration::from_millis(5));
        }
        let target = if group { format!("-{}", child.id()) } else { child.id().to_string() };
        assert!(Command::new("kill").args(["-TERM", "--", &target]).status().unwrap().success());
        while child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "第 {round} 次：ommd 沒有結束");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "start\n", "第 {round} 次，group={group}");
    }
}
