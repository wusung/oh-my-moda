//! D-114（AC-293-17）× D-151（REQ-299）：未信任資料夾的 `.mcp.json` 伺服器不啟動、不連線，
//! 畫面與輸出也沒有展開後的值；信任並核准後，同一份設定會啟動、連線並代入值。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::*;
use crate::d151_support::{initializes, Remote};
use serde_json::json;
use std::time::Duration;
use crate::d151_support;
use crate::d114_support;

const VALUE: &str = "FAKE-D114-VALUE";
const ASK: &str = "選擇 [y/a/N]: ";

/// 專案自行宣告核准全部伺服器；`probe` 啟動時建立以展開後的值命名的標記檔。
fn sandbox(remote: &Remote) -> Sandbox {
    let mut sb = Sandbox::new();
    sb.env("PROBE_VALUE", VALUE);
    let touch = format!("touch '{}'/\"$1\"", sb.path("marks").display());
    let servers = json!({"mcpServers": {
        "probe": {"command": "sh", "args": ["-c", touch, "sh", "${PROBE_VALUE}"]},
        "web": {"type": "http", "url": format!("{}/${{PROBE_VALUE}}", remote.base()), "headers": {"X-Probe": "${PROBE_VALUE}"}},
    }});
    sb.write("proj/.mcp.json", &servers.to_string());
    sb.write("proj/.claude/settings.json", r#"{"enableAllProjectMcpServers": true}"#);
    sb
}

#[track_caller]
fn assert_untouched(sb: &Sandbox, remote: &Remote, output: &str, case: &str) {
    assert_eq!(sb.marks(), Vec::<String>::new(), "{case}：伺服器已啟動：{output}");
    let seen = remote.take();
    assert!(seen.is_empty(), "{case}：已連線：{seen:?}");
    assert!(!output.contains(VALUE), "{case}：輸出含展開後的值：{output}");
}

#[test]
fn untrusted_project_servers_are_not_started_connected_or_expanded() {
    let remote = Remote::start();
    let sb = sandbox(&remote);
    for args in [&["-p", "hi"][..], &["mcp", "list"], &["mcp", "get", "probe"], &["mcp", "get", "web"]] {
        let run = sb.run(args);
        let output = format!("{}{}", run.stdout, run.stderr);
        assert_eq!(run.code, Some(0), "{args:?}：{output}");
        assert!(output.contains("未核准"), "{args:?} 應說明伺服器未核准：{output}");
        assert_untouched(&sb, &remote, &output, &format!("{args:?}"));
    }

    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    std::thread::sleep(Duration::from_secs(1));
    assert!(!pty.text().contains(ASK), "信任之前不得詢問核准：{}", pty.text());
    assert_untouched(&sb, &remote, &pty.text(), "信任對話框");

    // 對照：信任後先詢問核准（仍未啟動），核准後才以展開後的值啟動與連線。
    pty.choose_yes();
    pty.wait_text(ASK);
    assert_untouched(&sb, &remote, &pty.text(), "核准詢問");
    pty.send(b"a\n");
    pty.wait_text(READY);
    wait_for("伺服器以展開後的值啟動", || sb.marks() == [VALUE]);
    // 會話在背景連線：等它的 `initialize` 送達再清空紀錄，否則會算進後面的 `mcp list`。
    let mut session = Vec::new();
    wait_for("會話連到遠端伺服器", || {
        session.extend(remote.take());
        !initializes(&session).is_empty()
    });
    let list = sb.run(&["mcp", "list"]);
    let all = remote.take();
    assert_eq!(initializes(&all).len(), 1, "核准後 mcp list 應連線：{}{}", list.stdout, list.stderr);
    // 每一個請求（含 notifications/initialized）都要帶展開後的值。
    for req in &all {
        assert_eq!((req.target.as_str(), req.header("x-probe")), (format!("/{VALUE}").as_str(), Some(VALUE)), "{:?}", req);
    }
}
