//! D-218（REQ-316 A 階段）：核准詢問時按 Esc 等於拒絕並中斷回合。
//!
//! 在 PTY 上執行真正的 ommd；以標記檔判斷命令有沒有執行，以畫面模擬判斷有沒有殘留 `^[`。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};
use crate::d217_support;

/// 文字詢問：大小未知，以及終端放不下固定底部區。選單由 `sa355_approval_menu` 涵蓋。
const SIZES: [Size; 2] = [None, Some((18, 8))];

fn touch(marker: &str) -> Value {
    bash(marker, &format!("touch {marker}"))
}

/// 送出 `go`，停在第一個詢問。
fn asked(sb: &Sandbox, size: Size, calls: Vec<Value>) -> (Tui, Arc<Stub>) {
    let (stub, port) = Stub::start(vec![Reply::Json(calls)]);
    let mut tui = Tui::start(sb, port, size, &[]);
    tui.send("go\r");
    wait_ask(&tui, 1);
    (tui, stub)
}

/// 送出 `go`，停在固定底部區的第一個選單。
fn asked_in_menu(sb: &Sandbox, calls: Vec<Value>) -> (Tui, Arc<Stub>) {
    let (stub, port) = Stub::start(vec![Reply::Json(calls)]);
    let mut tui = Tui::start(sb, port, BAR, &[]);
    tui.send("go\r");
    tui.wait_menu(BASH, 1);
    (tui, stub)
}

const BASH: &str = "Bash command";

/// 窄終端會在詢問中間換行，因此只比對不換行的結尾。
fn wait_ask(tui: &Tui, n: usize) {
    tui.wait_count("[y/n]: ", n);
}

/// AC-316-01 與 08 的共同檢查。
fn escape_interrupts(size: Size) {
    let sb = Sandbox::new();
    let (mut tui, stub) = asked(&sb, size, vec![touch("ran")]);
    let start = Instant::now();
    tui.send(ESC);
    tui.wait_interrupted(1);
    assert!(start.elapsed() < Duration::from_secs(1), "{size:?}：{:?}", start.elapsed());
    std::thread::sleep(Duration::from_secs(3));
    assert!(!sb.ran("ran"), "{size:?}");
    assert_eq!((stub.received(), tui.count("[y/n]: ")), (1, 1), "{size:?}");
    assert!(!tui.screen().contains("^["), "{size:?}：\n{}", tui.screen());
    tui.send("next\r");
    let body = stub.request(2);
    assert_complete(&body);
    assert!(result(&body, "ran").contains("not executed"), "{body:#}");
    assert_eq!((count_text(&body, TOOL_NOTE), count_text(&body, "next")), (1, 1), "{body:#}");
}

/// AC-316-01、08。
#[test]
fn escape_refuses_and_interrupts() {
    SIZES.into_iter().for_each(escape_interrupts);
}

/// AC-316-02：其餘呼叫不詢問也不執行；已核准的保留結果。
#[test]
fn escape_skips_the_remaining_calls() {
    for size in SIZES {
        for approved in [0, 1] {
            let sb = Sandbox::new();
            let (mut tui, stub) = asked(&sb, size, vec![touch("a"), touch("b"), touch("c")]);
            if approved == 1 {
                tui.send("y\r");
                wait_ask(&tui, 2);
            }
            tui.send(ESC);
            tui.wait_interrupted(1);
            std::thread::sleep(Duration::from_millis(500));
            assert_eq!((tui.count("[y/n]: "), stub.received()), (approved + 1, 1), "{size:?}");
            assert_eq!((sb.ran("a"), sb.ran("b"), sb.ran("c")), (approved == 1, false, false), "{size:?}");
        }
    }
}

/// AC-316-03：半個答案丟棄，不當成答案，也不進下一則訊息。
#[test]
fn half_typed_answer_is_discarded() {
    for size in SIZES {
        let sb = Sandbox::new();
        let (mut tui, stub) = asked(&sb, size, vec![touch("ran")]);
        tui.send("y");
        tui.wait("y 回顯", || tui.raw().ends_with("[y/n]: y"));
        tui.send(ESC);
        tui.wait_interrupted(1);
        tui.send("next\r");
        let body = stub.request(2);
        assert!(!sb.ran("ran"), "{size:?}");
        assert_eq!(blocks(&body).last().unwrap().1["text"], "next", "{size:?}：{body:#}");
    }
}

/// AC-316-04：以 ESC 開頭的序列不是 Esc。
#[test]
fn escape_sequences_are_not_escape() {
    for size in SIZES {
        for keys in [&["\x1b[A"][..], &["\x1b[B"], &["\x1bx"], &["\x1b", "[A"], &["\x1b[200~y\x1b[201~"]] {
            let sb = Sandbox::new();
            let (mut tui, stub) = asked(&sb, size, vec![touch("ran")]);
            for (i, part) in keys.iter().enumerate() {
                if i > 0 {
                    std::thread::sleep(Duration::from_millis(10));
                }
                tui.send(part);
            }
            std::thread::sleep(Duration::from_millis(400));
            assert_eq!((tui.count("Interrupted"), stub.received()), (0, 1), "{size:?} {keys:?}");
            tui.send("\r"); // 這一行不是有效答案，重新詢問
            wait_ask(&tui, 2);
            assert!(!sb.ran("ran"), "{size:?} {keys:?}");
            tui.send("\x04");
            assert!(result(&stub.request(2), "ran").contains("denied"), "{size:?} {keys:?}");
            assert!(!sb.ran("ran"), "{size:?} {keys:?}");
        }
    }
}

/// AC-316-05（D-149）：詢問前打的字留在輸入列。
#[test]
fn text_typed_before_the_prompt_stays_in_the_draft() {
    let sb = Sandbox::new();
    // 第一個命令執行期間先打字，第二個呼叫才詢問。
    sb.settings(json!({"permissions": {"allow": ["Bash(sleep 1)"]}}));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("wait", "sleep 1"), touch("ran")])]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("go\r");
    stub.request(1);
    tui.send("y");
    tui.wait_menu(BASH, 1);
    tui.send(ESC);
    tui.wait_interrupted(1);
    assert!(!sb.ran("ran"));
    tui.send("es please\r");
    assert_eq!(blocks(&stub.request(2)).last().unwrap().1["text"], "yes please");
}

/// AC-316-06：其他答案的結果不變；結束後終端設定與啟動前相同。
#[test]
fn other_answers_and_terminal_modes_are_unchanged() {
    // （按鍵, 是否執行, 詢問次數, 是否中斷）
    let cases = [
        ("y\r", true, 1, false),
        ("n\r", false, 1, true), // FR-316-23
        ("yn\x7f\r", true, 1, false),
        ("what\r", false, 2, false),
        ("\x04", false, 1, false),
        (CTRL_C, false, 1, true),
        (ESC, false, 1, true),
    ];
    for size in SIZES {
        for (keys, runs, asks, interrupts) in cases {
            let sb = Sandbox::new();
            let (stub, port) = Stub::start(vec![Reply::Json(vec![touch("ran")])]);
            let mut tui = Tui::spawn(sb.command(port, &["--interactive"]), size);
            let before = tui.modes();
            tui.wait_count("❯ ", 1);
            tui.send("go\r");
            wait_ask(&tui, 1);
            tui.send(keys);
            if asks == 2 {
                wait_ask(&tui, 2);
                tui.send("\x04");
            }
            if interrupts {
                tui.wait_interrupted(1);
                std::thread::sleep(Duration::from_millis(300));
            } else {
                stub.request(2);
                tui.wait_count("END", 1);
            }
            let case = format!("{size:?} {keys:?}");
            assert_eq!((sb.ran("ran"), tui.count("[y/n]: ")), (runs, asks), "{case}");
            tui.send("/exit\r");
            tui.wait_exit();
            assert_eq!(tui.modes(), before, "{case}");
        }
    }
}

/// AC-316-07：`Interrupt` 執行一次，`reason` 為拒絕權限（REQ-109，D-188）；`Stop` 不執行。
#[test]
fn interrupt_hook_runs_once_and_stop_does_not() {
    let sb = Sandbox::new();
    let (log, stop) = (sb.path("interrupt.log"), sb.path("stop.log"));
    let hook = |command: String| json!([{"matcher": "*", "hooks": [{"type": "command", "command": command}]}]);
    sb.settings(json!({"hooks": {
        "Interrupt": hook(format!("cat >> {0}; echo >> {0}", log.display())),
        "Stop": hook(format!("cat >> {}", stop.display())),
    }}));
    let (mut tui, _stub) = asked_in_menu(&sb, vec![touch("ran")]);
    tui.send(ESC);
    tui.wait_interrupted(1);
    // hook 在背景執行（FR-109-13）：先等它寫完，再多等一下確認只寫一次
    tui.wait("hook 寫出", || std::fs::read_to_string(&log).unwrap_or_default().ends_with('\n'));
    std::thread::sleep(Duration::from_millis(500));
    let lines = std::fs::read_to_string(&log).unwrap();
    let events: Vec<Value> = lines.lines().filter(|l| !l.is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(events.len(), 1, "{lines}");
    let value = |key: &str| events[0][key].as_str().unwrap_or_default();
    assert_eq!((value("source"), value("reason"), value("via")), ("user", "permission_denied", "terminal"), "{lines}");
    assert!(!stop.exists());
}

/// 中斷監看每 50 ms 才檢查一次：這段時間內不得跳出下一個詢問，也不得送出請求。連續 50 次。
#[test]
fn escape_never_races_into_the_next_prompt() {
    const ROUNDS: usize = 50;
    let sb = Sandbox::new();
    let calls = |i: usize| Reply::Json(["a", "b", "c"].iter().map(|m| touch(&format!("{m}{i}"))).collect());
    let (stub, port) = Stub::start((0..ROUNDS).map(calls).collect());
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    for i in 1..=ROUNDS {
        tui.send("go\r");
        tui.wait_menu(BASH, i);
        tui.send(ESC);
        tui.wait_interrupted(i);
        assert_eq!((tui.count(BASH), stub.received()), (i, i), "第 {i} 次");
    }
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!((tui.count(BASH), stub.received()), (ROUNDS, ROUNDS));
    assert_eq!(std::fs::read_dir(sb.path("proj")).unwrap().count(), 0, "沒有命令執行");
}

/// 進入外部 worktree 的詢問在 `--permission-prompts auto` 仍會出現（REQ-189 FR-189-13），同樣適用（FR-316-07）。
#[test]
fn escape_in_a_tool_prompt_interrupts() {
    let sb = Sandbox::new();
    let (proj, outside) = (sb.path("proj"), sb.path("outside"));
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(&proj)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "init.defaultBranch=main"])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "init"]);
    git(&["worktree", "add", "-q", outside.to_str().unwrap()]);
    let enter = json!({"type": "tool_use", "id": "t1", "name": "EnterWorktreeTool", "input": {"path": outside}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![enter, touch("ran")])]);
    let mut tui = Tui::start(&sb, port, BAR, &["--permission-prompts", "auto"]);
    tui.send("go\r");
    tui.wait_menu("Tool use", 1);
    tui.send(ESC);
    tui.wait_interrupted(1);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(stub.received(), 1);
    assert!(!sb.ran("ran"));
    tui.send("next\r");
    assert_complete(&stub.request(2));
}
