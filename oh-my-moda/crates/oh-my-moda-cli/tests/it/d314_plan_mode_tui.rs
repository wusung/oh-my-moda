//! D-314（REQ-203）：plan 模式的互動 session。Write（D-384）與非唯讀 Bash 詢問使用者。
#![cfg(target_os = "linux")]

use crate::d184_support::*;
use serde_json::{json, Value};

const DONE: &str = "main-done";

fn say(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

fn write_to(sb: &Sandbox) -> Value {
    tool("write", json!({"path": sb.path("proj/a.txt").to_str().unwrap(), "content": "x"}))
}

/// D-384：Write 詢問使用者，拒絕後不寫入、模型收到錯誤；對照組 default 模式也會詢問。
#[test]
fn d314_write_asks_and_a_refusal_writes_nothing() {
    let sb = Sandbox::new();
    let (mut tui, stub) = sb.turn(&["--permission-mode", "plan"], vec![write_to(&sb), say(DONE)]);
    assert!(tui.prompt().0.iter().any(|l| l.contains("a.txt")), "應詢問 a.txt");
    tui.send("\x04");
    tui.wait_for(DONE);
    assert!(!sb.path("proj/a.txt").exists(), "檔案不得建立");
    let result = tool_result(&stub.request(2));
    assert!(result.contains("\"is_error\":true"), "{result}");

    let sb = Sandbox::new();
    let (tui, _stub) = sb.turn(&["--permission-mode", "default"], vec![write_to(&sb), say(DONE)]);
    assert!(tui.prompt().0.iter().any(|l| l.contains("a.txt")), "對照組應詢問 a.txt");
}

/// 非唯讀 Bash：回答前不執行；`y` 執行，Ctrl+D 拒絕。`--permission-prompts auto` 也要詢問。
#[test]
fn d314_non_readonly_bash_asks_the_user() {
    let auto: &[&str] = &["--permission-mode", "plan", "--permission-prompts", "auto"];
    for (args, key, runs) in [(&auto[..2], "y\r", true), (&auto[..2], "\x04", false), (auto, "\x04", false)] {
        let sb = Sandbox::new();
        let call = tool("bash", json!({"command": "touch ran"}));
        let (mut tui, stub) = sb.turn(args, vec![call, say(DONE)]);
        let prompt = tui.prompt();
        assert!(prompt.unfolded().contains("touch ran"), "{args:?}：{:?}", prompt.0);
        assert!(!sb.path("proj/ran").exists(), "{args:?}：回答前不得執行");
        tui.send(key);
        tui.wait_for(DONE);
        assert_eq!(sb.path("proj/ran").exists(), runs, "{args:?} {key:?}");
        let result = tool_result(&stub.request(2));
        assert_eq!(result.contains("\"is_error\":true"), !runs, "{args:?} {key:?}：{result}");
    }
}

const PLAN_SESSION: &str = "d2030000-0000-4000-8000-000000000203";

/// SA-203：`ExitPlanMode` 回傳的 `plan_file` 可以用 `write` 修改；`/clear` 換會話後舊檔要詢問。
#[test]
fn d314_the_returned_plan_file_is_writable_until_the_session_changes() {
    let sb = Sandbox::new();
    let plans = sb.path("plans");
    let settings = json!({"permissions": {"plansDirectory": plans.to_str().unwrap()}});
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), settings.to_string()).unwrap();
    let file = plans.join(format!("{PLAN_SESSION}-1.md"));
    let write = |content: &str| tool("write", json!({"path": file.to_str().unwrap(), "content": content}));
    let replies = vec![tool("ExitPlanMode", json!({"plan": "draft"})), write("revised"), say(DONE), write("after-clear"), say("second-done")];
    let (mut tui, stub) = sb.turn(&["--permission-mode", "plan", "--session-id", PLAN_SESSION], replies);
    tui.wait_for("Would you like to proceed?");
    tui.send("\x1b[B\x1b[B\r");
    tui.wait_for("Tell the model what to change");
    tui.send("\r");
    tui.wait_for(DONE);
    let submitted = tool_result(&stub.request(2));
    assert!(submitted.contains(&format!("{PLAN_SESSION}-1.md")), "{submitted}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "revised", "{}", tool_result(&stub.request(3)));

    tui.send("/clear\r");
    std::thread::sleep(std::time::Duration::from_secs(2));
    tui.send("again\r");
    tui.prompt(); // D-384：舊計畫檔不再豁免，改為詢問
    tui.send("\x04");
    tui.wait_for("second-done");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "revised", "換會話後未核准不得再寫舊的計畫檔");
}

/// SA-203：工作目錄內的計畫目錄連到外面時，`ExitPlanMode` 回錯誤且外面不多出檔案。
#[test]
fn d314_exit_plan_mode_refuses_a_directory_linked_outside() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("outside")).unwrap();
    std::os::unix::fs::symlink(sb.path("outside"), sb.path("proj/plans")).unwrap();
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), r#"{"permissions":{"plansDirectory":"plans"}}"#).unwrap();
    let call = tool("ExitPlanMode", json!({"plan": "draft"}));
    let (tui, stub) = sb.turn(&["--permission-mode", "plan"], vec![call, say(DONE)]);
    tui.wait_for(DONE);
    let result = tool_result(&stub.request(2));
    assert!(result.contains("\"is_error\":true") && result.contains("outside the working directory"), "{result}");
    assert_eq!(std::fs::read_dir(sb.path("outside")).unwrap().count(), 0);
}

/// D-135、D-379：預設目錄在受保護的 `.moda` 內。acceptEdits＋allow `Write` 時，只有本會話、單一名稱的
/// 計畫檔不詢問；別的會話的檔與硬連結要詢問。豁免只在互動模式（`-p` 不註冊 `ExitPlanMode`）。
#[test]
fn d314_default_plan_file_is_the_only_one_exempt_in_accept_edits() {
    const OTHER: &str = "d2030000-0000-4000-8000-000000000000";
    for (session, linked, asks) in [(PLAN_SESSION, false, false), (OTHER, false, true), (PLAN_SESSION, true, true)] {
        let sb = Sandbox::new();
        for dir in ["home/.ommd", "home/.moda/plans"] {
            std::fs::create_dir_all(sb.path(dir)).unwrap();
        }
        std::fs::write(sb.path("home/.ommd/settings.json"), r#"{"permissions":{"allow":["Write"]}}"#).unwrap();
        let file = sb.path(&format!("home/.moda/plans/{session}-1.md"));
        if linked {
            std::fs::write(sb.path("proj/victim.txt"), "old").unwrap();
            std::fs::hard_link(sb.path("proj/victim.txt"), &file).unwrap();
        }
        let call = tool("write", json!({"path": file.to_str().unwrap(), "content": "new"}));
        let (tui, _stub) = sb.turn(&["--permission-mode", "acceptEdits", "--session-id", PLAN_SESSION], vec![call, say(DONE)]);
        if asks {
            tui.prompt();
            assert_ne!(std::fs::read_to_string(&file).unwrap_or_default(), "new", "回答前不得寫入 {session} {linked}");
        } else {
            tui.wait_for(DONE);
            assert!(!tui.raw().contains("Permission required for"), "不應詢問：{}", tui.raw());
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "new");
        }
    }
}
