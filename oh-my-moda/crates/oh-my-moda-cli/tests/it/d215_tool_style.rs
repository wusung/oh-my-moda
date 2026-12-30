//! D-215（REQ-315 FR-315-08、09）：工具標頭、結果與差異的呈現。
//!
//! 在 PTY 上執行真正的 ommd，把輸出還原成畫面後判定；模型是 127.0.0.1 stub，HOME、cwd 皆隔離。
#![cfg(target_os = "linux")]

use crate::d213_support::screen::{Attr, Screen};
use crate::d213_support::{stub, text, Sandbox, Tui};
use serde_json::{json, Value};
use crate::d213_support;

const TRUECOLOR: (&str, &str) = ("COLORTERM", "truecolor");
const MUTED: &str = "38;2;168;168;168";
const SUCCESS: &str = "38;2;78;186;101";
const ERROR: &str = "38;2;255;107;128";

fn call(name: &str, input: Value) -> Value {
    json!([{"type": "tool_use", "id": format!("t-{name}-{}", input.to_string().len()), "name": name, "input": input}])
}

fn fg(color: &str) -> Option<String> {
    Some(color.to_string())
}

fn run(sandbox: &Sandbox, envs: &[(&str, &str)], calls: Vec<Value>) -> Tui {
    let (_, port) = stub(calls);
    sandbox.ask(port, 100, envs, "● END")
}

/// 第一個標頭起、到最後回覆之前的各列。
fn tools(screen: &Screen) -> Vec<String> {
    let rows = screen.rows();
    let start = rows.iter().position(|r| r.starts_with("● ")).unwrap();
    let end = rows.iter().rposition(|r| r == "● END").unwrap();
    rows[start..end - 1].to_vec()
}

/// AC-315-13：五種呼叫的標頭、結果與標記顏色。
fn five_calls(sandbox: &Sandbox) -> Vec<Value> {
    let path = sandbox.path("proj/a.py");
    vec![
        call("bash", json!({"command": "seq 1 6"})),
        call("bash", json!({"command": "echo oops >&2; exit 3"})),
        call("write", json!({"path": path, "content": "x = 1\ny = 2\nz = 3\nq = 4\n"})),
        call("read", json!({"path": path})),
        call("edit", json!({"path": path, "old_string": "y = 2", "new_string": "y = 20\nw = 4"})),
    ]
}

const FIVE_ROWS: &str = "\
● Bash(seq 1 6)
  ⎿  1
     2
     3
     … +3 lines

● Bash(echo oops >&2; exit 3)
  ⎿  stderr: oops
     exit code: 3

● Write(a.py)
  ⎿  Wrote 4 lines to a.py
      1 x = 1
      2 y = 2
      3 z = 3
     … +1 lines

● Read(a.py)
  ⎿  1  x = 1
     2  y = 2
     3  z = 3
     … +1 lines

● Update(a.py)
  ⎿  Added 2 lines, removed 1 line
      1  x = 1
      2 -y = 2
      2 +y = 20
      3 +w = 4
      4  z = 3
      5  q = 4";

#[test]
fn ac_315_13_headers_and_results() {
    let sandbox = Sandbox::new();
    let tui = run(&sandbox, &[TRUECOLOR], five_calls(&sandbox));
    let screen = tui.screen();
    assert_eq!(tools(&screen).join("\n"), FIVE_ROWS);
    assert!(!tui.raw().contains("success"), "內部 JSON");
    let plain = Attr::default();
    for (header, color) in [("Bash(seq", SUCCESS), ("Bash(echo", ERROR), ("Write(", SUCCESS), ("Read(", SUCCESS), ("Update(", SUCCESS)] {
        let (name, _) = header.split_once('(').unwrap();
        let row = screen.find(&format!("● {header}"));
        assert_eq!(screen.at(row, 0).fg, fg(color), "{header}");
        assert_eq!(screen.at(row, 2), Attr { bold: true, ..plain.clone() }, "{header}");
        assert_eq!(screen.at(row, 2 + name.len()), plain, "{header}");
        assert_eq!(screen.at(row + 1, 2).fg, fg(MUTED), "{header} 的 ⎿");
    }
    let (added, removed) = (screen.find("      2 +y = 20"), screen.find("      2 -y = 2"));
    assert_eq!(screen.at(added, 8).bg, fg("48;2;2;40;0"));
    assert_eq!(screen.at(removed, 8).bg, fg("48;2;61;1;0"));
    assert_eq!(screen.at(added, 2).bg, None, "縮排沒有底色");
}

/// 沒有顏色時文字相同；16 色沒有底色與 24 位元色。
#[test]
fn colors_degrade() {
    let sandbox = Sandbox::new();
    let tui = run(&sandbox, &[TRUECOLOR, ("NO_COLOR", "1")], five_calls(&sandbox));
    assert_eq!(tools(&tui.screen()).join("\n"), FIVE_ROWS);
    let row = tui.screen().find("● Update(");
    assert_eq!((tui.screen().at(row, 0), tui.screen().at(row, 2)), (Attr::default(), Attr::default()));

    let sandbox = Sandbox::new();
    let tui = run(&sandbox, &[("TERM", "xterm")], five_calls(&sandbox));
    let screen = tui.screen();
    assert_eq!(tools(&screen).join("\n"), FIVE_ROWS);
    assert_eq!(screen.at(screen.find("● Update("), 0).fg, fg("32"));
    let added = screen.at(screen.find("      2 +y = 20"), 6);
    assert_eq!((added.fg, added.bg), (fg("32"), None));
}

/// 標記在執行中是次要色；期間有草稿時，草稿不受影響。
#[test]
fn marker_is_muted_while_running() {
    let sandbox = Sandbox::new();
    let (_, port) = stub(vec![call("bash", json!({"command": "sleep 3; echo slow"}))]);
    let mut tui = sandbox.ask(port, 100, &[TRUECOLOR], "● Bash(sleep");
    let screen = tui.screen();
    assert_eq!(screen.at(screen.find("● Bash("), 0).fg, fg(MUTED));
    tui.send("draft");
    tui.wait_for("❯ draft");
    tui.wait_for("● END");
    let screen = tui.screen();
    assert_eq!(screen.at(screen.find("● Bash("), 0).fg, fg(SUCCESS));
    assert_eq!(tools(&screen), ["● Bash(sleep 3; echo slow)", "  ⎿  slow"]);
    tui.wait_for("❯ draft");
}

/// 標頭之後有其他輸出（hook 失敗的提示）時，標記不更新，也不蓋掉文字。
#[test]
fn marker_is_left_alone_after_other_output() {
    let sandbox = Sandbox::new();
    std::fs::create_dir_all(sandbox.path("home/.ommd")).unwrap();
    let hook = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "echo hook-broke >&2; exit 1"}]}]}});
    std::fs::write(sandbox.path("home/.ommd/settings.json"), hook.to_string()).unwrap();
    let tui = run(&sandbox, &[TRUECOLOR], vec![call("bash", json!({"command": "echo out"}))]);
    let screen = tui.screen();
    let rows = tools(&screen);
    assert_eq!(rows[0], "● Bash(echo out)");
    assert!(rows[1].starts_with("  ⎿  ") && rows.join("\n").contains("hook-broke"), "{rows:?}");
    assert_eq!(rows.last().unwrap(), "  ⎿  out");
    assert_eq!(screen.at(screen.find("● Bash("), 0).fg, fg(MUTED));
}

/// 差異用執行前的內容與 hook 改寫後的參數；工具失敗時只顯示錯誤。
#[test]
fn diff_uses_the_executed_arguments() {
    let sandbox = Sandbox::new();
    std::fs::create_dir_all(sandbox.path("home/.ommd")).unwrap();
    let file = sandbox.path("proj/f.txt");
    std::fs::write(&file, "old\n").unwrap();
    let output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "updatedInput": {"file_path": file, "content": "rewritten\n"}}});
    std::fs::write(sandbox.path("hook.json"), output.to_string()).unwrap();
    let command = format!("cat '{}'", sandbox.path("hook.json").display());
    let hook = json!({"hooks": {"PreToolUse": [{"matcher": "Write", "hooks": [{"type": "command", "command": command}]}]}});
    std::fs::write(sandbox.path("home/.ommd/settings.json"), hook.to_string()).unwrap();
    let calls = vec![
        call("write", json!({"path": file, "content": "from model\n"})),
        call("edit", json!({"path": file, "old_string": "absent", "new_string": "x"})),
    ];
    let screen = run(&sandbox, &[], calls).screen();
    let rows = tools(&screen);
    assert_eq!(rows[..4], ["● Write(f.txt)", "  ⎿  Added 1 line, removed 1 line", "      1 -old", "      1 +rewritten"]);
    // 舊單行錯誤變成多行（change cannot be shown as a diff + old_string + new_string）；
    // 完整內容待跑測試看實際輸出後再寫精確斷言。
    assert!(rows[5..].join("\n").contains("change cannot be shown as a diff"), "{rows:?}");
    assert!(rows[5..].join("\n").contains("absent"), "{rows:?}");
}

/// 送給模型的工具結果不變。
#[test]
fn results_sent_to_the_model_are_unchanged() {
    let sandbox = Sandbox::new();
    let (bodies, port) = stub(five_calls(&sandbox));
    let _tui = sandbox.ask(port, 100, &[], "● END");
    let bodies = bodies.lock().unwrap();
    let messages = bodies.last().unwrap()["messages"].as_array().unwrap().clone();
    let results: Vec<String> = messages
        .iter()
        .filter_map(|m| m["content"].as_array())
        .flatten()
        .filter(|b| b["type"] == "tool_result")
        .map(|b| b["content"].as_str().map_or_else(|| b["content"].to_string(), str::to_string))
        .collect();
    assert_eq!(results.len(), 5);
    assert_eq!((results[2].as_str(), results[4].as_str()), (r#"{"success":true}"#, r#"{"success":true}"#));
    assert!(results[0].contains(r#""stdout":"1\n2\n3\n4\n5\n6\n""#), "{}", results[0]);
}

/// 使用者訊息 `sent` 與其後第一個標頭之間的空白列數。
fn blanks_before_header(screen: &Screen, sent: &str) -> usize {
    let rows = screen.rows();
    let row = rows.iter().position(|r| r == &format!("❯ {sent}")).unwrap_or_else(|| panic!("{sent}：{}", rows.join("\n")));
    rows[row + 1..].iter().position(|r| r.starts_with("● Bash(")).unwrap_or_else(|| panic!("{sent}：{}", rows.join("\n")))
}

/// 每個回合的第一個標頭與使用者訊息之間都空一列（REQ-315 FR-315-02）：前一回合用過工具、正常結束或被中斷都不影響。
#[test]
fn first_header_of_each_turn_has_no_extra_blank() {
    let sandbox = Sandbox::new();
    let bash = |command: &str| call("bash", json!({"command": command}));
    let (_, port) = stub(vec![bash("echo a"), text("DONE-1"), bash("echo b"), text("DONE-2"), bash("sleep 30"), bash("echo c"), text("DONE-4")]);
    let mut tui = sandbox.ask(port, 100, &[], "● DONE-1");
    for (sent, end) in [("two", "● DONE-2"), ("three", "● Bash(sleep 30)")] {
        std::thread::sleep(std::time::Duration::from_millis(300));
        tui.send(&format!("{sent}\r"));
        tui.wait_for(end);
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    tui.send("\x1b");
    tui.wait_for("Interrupted");
    std::thread::sleep(std::time::Duration::from_millis(300));
    tui.send("four\r");
    tui.wait_for("● DONE-4");
    let screen = tui.screen();
    let blanks = ["go", "two", "three", "four"].map(|sent| blanks_before_header(&screen, sent));
    assert_eq!(blanks, [1; 4], "{}", screen.rows().join("\n"));
}

/// 工具在執行中詢問：詢問期間與結束後標記都不重畫，畫面沒有殘留的動畫（D-163）。
#[test]
fn marker_is_left_alone_while_a_prompt_waits() {
    let sandbox = Sandbox::new();
    let (_, port) = stub(vec![call("ExitPlanMode", json!({"plan": "PLAN-BODY"}))]);
    let mut tui = sandbox.ask(port, 100, &[TRUECOLOR], ". keep-planning");
    let frames = |s: &Screen| s.rows().iter().any(|r| r.contains(|c| ('\u{2800}'..='\u{28ff}').contains(&c)));
    let before = tui.screen().rows();
    let asked = tui.raw().len();
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert_eq!(tui.screen().rows(), before);
    assert_eq!(tui.raw().len(), asked, "詢問期間不得輸出");
    let header = |s: &Screen| s.at(s.find("● ExitPlanMode"), 0).fg;
    assert_eq!(header(&tui.screen()), fg(MUTED));
    tui.send("1");
    tui.wait_for("● END");
    let screen = tui.screen();
    assert!(!frames(&screen), "{}", screen.rows().join("\n"));
    assert_eq!(header(&screen), fg(MUTED));
    assert!(screen.rows().iter().any(|r| r.contains("PLAN-BODY")));
}

/// 執行中排入訊息，底部區多出排隊區（D-198）：標記仍改在標頭那一列。畫面未滿與已捲動各一次。
#[test]
fn marker_is_updated_after_the_queue_grows_the_bar() {
    for reply in ["short".to_string(), (0..100).map(|n| format!("- row {n}\n")).collect()] {
        let sandbox = Sandbox::new();
        let (_, port) = stub(vec![text(&format!("{reply}\n\nFIRST")), call("bash", json!({"command": "sleep 3; echo slow"}))]);
        let mut tui = sandbox.ask(port, 100, &[TRUECOLOR], "FIRST");
        std::thread::sleep(std::time::Duration::from_millis(300));
        tui.send("again\r");
        tui.wait_for("● Bash(sleep");
        for message in ["queued-one", "queued-two"] {
            tui.send(&format!("{message}\r"));
            tui.wait_for(message);
        }
        tui.wait_for("Queued");
        let screen = tui.screen();
        assert_eq!(screen.at(screen.find("● Bash("), 0).fg, fg(MUTED));
        tui.wait_for("● END");
        let screen = tui.screen();
        let rows = screen.rows();
        let row = screen.find("● Bash(");
        assert_eq!(rows[row..row + 2], ["● Bash(sleep 3; echo slow)", "  ⎿  slow"], "{}", rows.join("\n"));
        assert_eq!(screen.at(row, 0).fg, fg(SUCCESS));
        // D-199：排隊訊息在工具結束後隨結果送出，與 `● END` 同屬一個回合（`❯` 列只是回顯）；標記只有 Bash 與一個 END。
        let markers = |rows: &[String]| rows.iter().filter(|r| r.starts_with('●')).cloned().collect::<Vec<_>>();
        assert_eq!(markers(&rows[row - 3..]), ["● Bash(sleep 3; echo slow)", "● END"], "多出標記：{}", rows.join("\n"));
    }
}
