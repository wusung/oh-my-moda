//! D-216（REQ-315 FR-315-10、11；AC-315-14、15）：模式列的文字與狀態切換、互動模式的 API 錯誤格式。
//!
//! 在 PTY 上執行真正的 ommd；模型是 127.0.0.1 stub，HOME、cwd、暫存目錄皆隔離。
#![cfg(target_os = "linux")]

use crate::d213_support::screen::{Attr, Screen};
use crate::d213_support::{Sandbox, Tui};
use crate::d216_support::{mode_row, wait_mode, wait_mode_by, Reply, Stub};
use serde_json::json;
use crate::d213_support;
use crate::d216_support;

const TRUECOLOR: (&str, &str) = ("COLORTERM", "truecolor");
const MUTED: &str = "38;2;168;168;168";
const ERROR: &str = "38;2;255;107;128";
const IDLE: &str = "  ⏵⏵ bypass permissions on (shift+tab to cycle)";
const WORKING: &str = "  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt";
const FAKE_KEY: &str = "plainfakekey0000";

fn fg(color: &str) -> Attr {
    Attr { fg: Some(color.to_string()), ..Attr::default() }
}

fn start(stub: &Stub, sandbox: &Sandbox, mode: &str) -> Tui {
    sandbox.start(stub.port, 100, &[TRUECOLOR], mode)
}

/// L1（AC-315-14）：閒置、工作中、完成後、中斷後。
#[test]
fn l1_idle_working_done_and_interrupted() {
    let stub = Stub::start(vec![Reply::text("R-one").held(), Reply::text("R-two").held()]);
    let sandbox = Sandbox::new();
    let mut tui = start(&stub, &sandbox, "bypassPermissions");
    wait_mode(&tui, IDLE);
    tui.send("go\r");
    stub.wait_request(1);
    wait_mode(&tui, WORKING);
    stub.release();
    tui.wait_for("● R-one");
    wait_mode(&tui, IDLE);
    tui.send("again\r");
    stub.wait_request(2);
    wait_mode(&tui, WORKING);
    tui.send("\x1b");
    tui.wait_for("Interrupted");
    wait_mode(&tui, IDLE);
    assert!(!tui.screen().rows().iter().any(|r| r.contains("esc to interrupt")), "不得殘留");
}

/// L1：詢問核准時按 Esc 不會中斷，不顯示提示；回答後恢復。API 錯誤結束的回合也不殘留。
#[test]
fn l1_approval_prompt_and_failed_turn() {
    let stub = Stub::start(vec![
        Reply::tool("bash", json!({"command": "touch asked.txt"})).held(),
        Reply::error(400, "stub bad request").held(),
    ]);
    let sandbox = Sandbox::new();
    let mut tui = start(&stub, &sandbox, "default");
    let idle = "  ⏸ manual mode on (shift+tab to cycle)";
    wait_mode(&tui, idle);
    tui.send("go\r");
    stub.wait_request(1);
    wait_mode(&tui, &format!("{idle} · esc to interrupt"));
    stub.release();
    tui.wait_for(" esc to cancel");
    wait_mode(&tui, idle);
    tui.send("1");
    stub.wait_request(2);
    wait_mode(&tui, &format!("{idle} · esc to interrupt"));
    stub.release();
    tui.wait_for("API Error: 400 stub bad request");
    wait_mode(&tui, idle);
}

/// 請求本文中最近兩個不同的 agent 識別碼。
fn agent_ids(body: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for part in body.split("subagent_id").skip(1) {
        let id: String = part.trim_start_matches(['\\', '"', ':', ' ']).chars().take(36).collect();
        if id.len() == 36 && id.matches('-').count() == 4 && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// L2：0、1、2 個 agent，回合中即更新；終止後消失。
#[test]
fn l2_agent_counts() {
    let create = || Reply::tool("create_subagent", json!({"agent_type": "general-purpose"}));
    let stub = Stub::start_with(move |n, body| match n {
        0 | 2 => create(),
        1 => Reply::text("R-one").held(),
        3 => Reply::text("R-two").held(),
        4 | 5 => Reply::tool("terminate_subagent", json!({"subagent_id": agent_ids(body)[n - 4]})),
        _ => Reply::text("R-end").held(),
    });
    let sandbox = Sandbox::new();
    let mut tui = start(&stub, &sandbox, "bypassPermissions");
    wait_mode(&tui, IDLE);
    for (requests, count, reply) in [(2, " · 1 agent", "● R-one"), (4, " · 2 agents", "● R-two"), (7, "", "● R-end")] {
        tui.send("go\r");
        stub.wait_request(requests);
        wait_mode(&tui, &format!("{WORKING}{count}"));
        stub.release();
        tui.wait_for(reply);
        wait_mode(&tui, &format!("{IDLE}{count}"));
    }
}

/// L2：Agent 工具執行期間計入，完成後不再計入。
#[test]
fn l2_finished_agent_is_not_counted() {
    let task = json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"});
    let stub = Stub::start(vec![Reply::tool("Agent", task), Reply::text("SUB").held(), Reply::text("R-main").held()]);
    let sandbox = Sandbox::new();
    let mut tui = start(&stub, &sandbox, "bypassPermissions");
    wait_mode(&tui, IDLE);
    tui.send("go\r");
    stub.wait_request(2);
    wait_mode(&tui, &format!("{WORKING} · 1 agent"));
    stub.release();
    stub.wait_request(3);
    wait_mode(&tui, WORKING);
    stub.release();
    tui.wait_for("● R-main");
    wait_mode(&tui, IDLE);
}

/// L3：各模式的符號、文字、縮排與顏色；40 欄時截斷為一列。
#[test]
fn l3_modes_and_narrow_terminal() {
    let stub = Stub::start(vec![Reply::text("R")]);
    for (mode, name, color) in [
        ("bypassPermissions", "⏵⏵ bypass permissions on", "38;2;255;107;128"),
        ("acceptEdits", "⏵⏵ accept edits on", "38;2;175;135;255"),
        ("plan", "⏸ plan mode on", "38;2;72;150;140"),
        ("auto", "⏵⏵ auto mode on", "38;2;255;193;7"),
        ("dontAsk", "⏵⏵ don't ask on", "38;2;255;107;128"),
        ("default", "⏸ manual mode on", MUTED),
    ] {
        let sandbox = Sandbox::new();
        let tui = start(&stub, &sandbox, mode);
        let full = format!("  {name} (shift+tab to cycle)");
        wait_mode(&tui, &full);
        let screen = tui.screen();
        assert_eq!((screen.attr(name), screen.attr("(shift+tab to cycle)")), (fg(color), fg(MUTED)), "{mode}");
        let sandbox = Sandbox::new();
        let tui = sandbox.start(stub.port, 40, &[TRUECOLOR], mode);
        let row = wait_mode_by(&tui, &full, |r| r.contains(name));
        let cut: String = full.chars().take(38).collect();
        assert_eq!(row, if full.chars().count() > 38 { format!("{cut}…") } else { full }, "{mode}");
        assert_eq!(tui.screen().attr(name), fg(color), "{mode}");
    }
}

/// L3：40 欄工作中仍是一列，上面依序為狀態列與分隔線。
#[test]
fn l3_narrow_working_row_does_not_wrap() {
    let stub = Stub::start(vec![Reply::text("R").held()]);
    let sandbox = Sandbox::new();
    let mut tui = sandbox.start(stub.port, 40, &[TRUECOLOR], "plan");
    tui.send("go\r");
    stub.wait_request(1);
    let row = wait_mode_by(&tui, "截斷的工作中模式列", |r| r.ends_with('…'));
    assert_eq!(row, "  ⏸ plan mode on (shift+tab to cycle) …");
    let rows = tui.screen().rows();
    let at = rows.iter().rposition(|r| r.contains("⏸ plan mode on")).unwrap();
    assert!(rows[at - 2].starts_with("────") && rows[at + 1..].iter().all(|r| r.trim().is_empty()), "{}", rows.join("\n"));
}

/// L3：goal 狀態接在最後；切換模式後立即更新。`hook` 讓 goal 暫停而不清除。
#[test]
fn l3_goal_comes_last_and_mode_changes() {
    let stub = Stub::start(vec![Reply::error(400, "stopped by hook"), Reply::text("R").held()]);
    let sandbox = Sandbox::new();
    let mut tui = start(&stub, &sandbox, "default");
    let manual = "  ⏸ manual mode on (shift+tab to cycle)";
    wait_mode(&tui, manual);
    tui.send("/goal finish\r");
    tui.wait_for("Goal paused: API Error: 400 stopped by hook.");
    wait_mode_by(&tui, "閒置與 goal", |r| r.starts_with(&format!("{manual}  ◎ /goal active (")));
    tui.send("/plan\r");
    let plan = "  ⏸ plan mode on (shift+tab to cycle)";
    wait_mode_by(&tui, "plan 與 goal", |r| r.starts_with(&format!("{plan}  ◎ /goal active (")));
    tui.send("go\r");
    stub.wait_request(2);
    wait_mode_by(&tui, "工作中與 goal", |r| r.starts_with(&format!("{plan} · esc to interrupt  ◎ /goal active (")));
}

/// 送出一則訊息，等到回合以錯誤結束。
fn fail(replies: Vec<Reply>, envs: &[(&str, &str)], args: &[&str]) -> (Tui, Screen, Sandbox) {
    let stub = Stub::start(replies);
    let sandbox = Sandbox::new();
    let envs = [&[TRUECOLOR], envs].concat();
    let mut tui = sandbox.start_with(stub.port, 100, &envs, &[&["--permission-mode", "bypassPermissions"], args].concat());
    tui.send("go\r");
    tui.wait_for("Error: ");
    wait_mode(&tui, IDLE);
    assert!(stub.count() > 0);
    let screen = tui.screen();
    (tui, screen, sandbox)
}

/// 錯誤列的文字；折行的續列縮排兩格，接回時去掉縮排。
fn error_text(screen: &Screen) -> String {
    let rows = screen.rows();
    let top = screen.find("API Error: ");
    let rest = rows[top + 1..].iter().take_while(|r| r.starts_with("  ") && !r.trim().is_empty());
    std::iter::once(rows[top].trim_end()).chain(rest.map(|r| r.trim())).collect()
}

/// `❯ go` 之後的列。沒有 bwrap 的環境（例如 CI）啟動時會先印 `ommd: warning: …`，不可當成錯誤列。
fn rows_below_go(screen: &Screen) -> Vec<String> {
    let rows = screen.rows();
    let go = rows.iter().position(|r| r.trim_end() == "❯ go").map_or(rows.len(), |i| i + 1);
    rows[go..].to_vec()
}

/// L4（AC-315-15）：各種 400 回應。
#[test]
fn l4_http_errors() {
    let long = "字".repeat(150) + &"m".repeat(150);
    let html = format!("<html>{}</html>", "h".repeat(300));
    for (reply, want) in [
        (Reply::error(400, "stub bad request"), "stub bad request".to_string()),
        (Reply::error(400, &long), long.clone()),
        (Reply::raw(400, &html), html.chars().take(200).collect()),
        (Reply::raw(400, ""), "status code (no body)".to_string()),
        (Reply::raw(400, r#"{"detail":"nothing"}"#), r#"{"detail":"nothing"}"#.to_string()),
    ] {
        let (tui, screen, _sandbox) = fail(vec![reply], &[], &[]);
        // 長字串在空白處折行時，折行處的空白不會畫出來。
        let compact = |s: &str| s.replace(' ', "");
        assert_eq!(compact(&error_text(&screen)), compact(&format!("API Error: 400 {want}")));
        assert_eq!(screen.attr("API Error: 400"), Attr { italic: true, ..fg(ERROR) });
        let rows = rows_below_go(&screen).join("\n");
        assert!(!rows.contains("model endpoint") && !rows.contains("ommd: "), "{rows}");
        assert!(want.starts_with('{') || !tui.raw().contains(r#"{""#), "不得有 JSON：{rows}");
    }
}

/// L4：串流錯誤沒有狀態碼；重試用盡、備援模型也失敗時格式相同。
#[test]
fn l4_stream_retry_and_fallback_errors() {
    let retry = ("CLAUDE_CODE_MAX_RETRIES", "1");
    for (reply, args, want) in [
        (Reply::stream_error("stream broke"), &[][..], "API Error: stream broke"),
        (Reply::error(529, "Overloaded"), &[], "API Error: 529 Overloaded"),
        (Reply::error(503, "no capacity"), &["--fallback-model", "other"], "API Error: 503 no capacity"),
    ] {
        let (_tui, screen, _sandbox) = fail(vec![reply], &[retry], args);
        assert_eq!(error_text(&screen), want, "{}", screen.rows().join("\n"));
    }
}

/// L4：連線失敗不是 API 錯誤，維持原有文字。
#[test]
fn l4_connection_failure_keeps_its_text() {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let sandbox = Sandbox::new();
    let mut tui = sandbox.start(port, 100, &[TRUECOLOR, ("CLAUDE_CODE_MAX_RETRIES", "1")], "bypassPermissions");
    tui.send("go\r");
    let start = std::time::Instant::now();
    while !rows_below_go(&tui.screen()).iter().any(|r| r.starts_with("ommd: ")) {
        assert!(start.elapsed().as_secs() < 30, "等不到錯誤列：\n{}", tui.screen().rows().join("\n"));
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    wait_mode(&tui, IDLE);
    assert!(!tui.screen().rows().iter().any(|r| r.contains("API Error")));
}

/// L5：不可信內容。畫面與除錯紀錄都沒有控制字元與憑證，換行不產生新的列。
#[test]
fn l5_untrusted_message() {
    let message = format!(
        "bad\x1b[2J\x1b]0;title\x07 key {FAKE_KEY}\r\n❯ fake prompt\n● fake reply \
         https://user:pa55word@host/?api_key=querysecret Authorization: Bearer bearersecret end"
    );
    for reply in [Reply::error(400, &message), Reply::raw(400, &message)] {
        let sandbox = Sandbox::new();
        let log = sandbox.path("tmp/debug.log");
        let stub = Stub::start(vec![reply]);
        let args = ["--permission-mode", "bypassPermissions", "--debug-file", log.to_str().unwrap()];
        let mut tui = sandbox.start_with(stub.port, 100, &[TRUECOLOR, ("OMMD_AUTH_TOKEN", FAKE_KEY)], &args);
        tui.send("go\r");
        tui.wait_for("API Error: 400 bad key [redacted] ❯ fake prompt ● fake reply");
        wait_mode(&tui, IDLE);
        let log = std::fs::read_to_string(&log).unwrap();
        let line = log.lines().find(|l| l.contains("[api]")).unwrap_or_else(|| panic!("沒有除錯紀錄：{log}"));
        assert!(line.contains("HTTP 400") && line.ends_with("end"), "{line}");
        assert!(!log.contains(['\x1b', '\x07', '\r']));
        for secret in [FAKE_KEY, "pa55word", "querysecret", "bearersecret"] {
            assert!(!tui.raw().contains(secret) && !log.contains(secret), "{secret}：{log}");
        }
        assert!(!tui.raw().contains("\x1b]0;title") && !tui.raw().contains("\x1b[2J"));
        assert!(!tui.screen().rows().iter().any(|r| r.starts_with("❯ fake") || r.starts_with("● fake")));
    }
}

/// L6：`-p` 的 stdout、stderr 與結束碼不變。
#[test]
fn l6_print_mode_is_unchanged() {
    let body = json!({"error": {"message": "m".repeat(300)}}).to_string();
    let message = format!("model endpoint 127.0.0.1 returned HTTP 400: {}", &body[..200]);
    for format in ["text", "json", "stream-json"] {
        let stub = Stub::start(vec![Reply::raw(400, &body)]);
        let out = Sandbox::new().piped(stub.port, &["-p", "hi", "--output-format", format]);
        let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(out.status.code(), Some(1), "{format}");
        if format == "text" {
            // 沒有 bwrap 的環境會先印一行沙箱警告。
            let stderr: Vec<&str> = stderr.lines().filter(|l| !l.starts_with("ommd: warning: sandbox")).collect();
            assert_eq!((stdout.as_ref(), stderr), ("", vec![format!("ommd: {message}").as_str()]));
        } else {
            let result: serde_json::Value = serde_json::from_str(stdout.lines().last().unwrap()).unwrap();
            assert_eq!((&result["subtype"], &result["result"]), (&json!("error_during_execution"), &json!(message)), "{stdout}");
        }
        assert!(!stdout.contains("API Error") && !stderr.contains("API Error"), "{format}");
    }
}

/// 模式列以外的列不得出現提示文字。
#[test]
fn mode_text_appears_once() {
    let stub = Stub::start(vec![Reply::text("R").held()]);
    let sandbox = Sandbox::new();
    let mut tui = start(&stub, &sandbox, "bypassPermissions");
    tui.send("go\r");
    stub.wait_request(1);
    wait_mode(&tui, WORKING);
    assert_eq!(mode_row(&tui), WORKING);
    let rows = tui.screen().rows();
    assert_eq!(rows.iter().filter(|r| r.contains("shift+tab")).count(), 1, "{}", rows.join("\n"));
}
