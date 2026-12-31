//! SA-346 第 3 批（REQ-309 FR-309-17～21）：互動模式的 `UserPromptSubmit` hook。
//! 在 PTY 上執行真正的 ommd；以輸入列、模型請求與 hook 收到的輸入判定。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::{is_divider, Term};
use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, ESC, STEP};
use crate::sa346_prompt_support::{block, context, hook, hook_on_marker, hook_texts, inputs, install, user_texts};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 含有 `hook_on_marker` 的標記，會被擋下。
const BLOCKED: &str = "BLOCK-ME please";
const CTRL_U: &str = "\x15";

pub fn start(sb: &Sandbox) -> (Arc<Stub>, Term) {
    let (stub, port) = Stub::start(Vec::new()); // 一律回覆 `END`
    let term = Term::start(sb, port, (120, 40), &[]);
    (stub, term)
}

pub fn wait_text(term: &Term, needle: &str) {
    term.wait(needle, |s| s.all().iter().any(|l| l.contains(needle)));
}

/// 輸入列：第一條分隔線的下一列。擋下的說明也含原文，所以不能搜尋整個畫面。
pub fn input_row(s: &Screen) -> String {
    let lines = s.lines();
    let at = lines.iter().position(|l| is_divider(l));
    at.and_then(|i| lines.get(i + 1)).cloned().unwrap_or_default()
}

pub fn wait_input(term: &Term, text: &str) {
    term.wait(&format!("輸入列是 {text}"), |s| input_row(s).trim_end() == format!("❯ {text}"));
}

/// 送出一般訊息，等第 `turn` 個回合完成。
fn say(term: &mut Term, text: &str, turn: usize) {
    term.send(&format!("{text}\r"));
    term.wait_done(turn);
}

fn last_user_text(stub: &Stub, n: usize) -> String {
    user_texts(&stub.request(n)).pop().unwrap()
}

/// 第 17 列：顯示理由，原文放回輸入列，不送給模型。
#[test]
fn a_blocked_message_returns_to_the_input_row() {
    let sb = Sandbox::new();
    install(&sb, &[hook_on_marker(&sb, &block("WHY"))]);
    let (stub, mut term) = start(&sb);
    term.send(&format!("{BLOCKED}\r"));
    wait_text(&term, "UserPromptSubmit operation blocked by hook:");
    wait_text(&term, "WHY");
    wait_input(&term, BLOCKED);
    assert_eq!(stub.received(), 0);
    term.send(CTRL_U);
    say(&mut term, "normal", 1);
    assert_eq!(stub.received(), 1);
    assert!(!stub.request(1).to_string().contains("BLOCK-ME"), "被擋下的原文不進入對話");
}

/// 第 17 列對照：`continue: false` 不放回。原文若還在輸入列，會與下一則連在一起。
#[test]
fn a_stopped_message_is_not_put_back() {
    let sb = Sandbox::new();
    install(&sb, &[hook_on_marker(&sb, &json!({"continue": false, "stopReason": "WHY"}).to_string())]);
    let (stub, mut term) = start(&sb);
    term.send(&format!("{BLOCKED}\r"));
    wait_text(&term, "Operation stopped by hook: WHY");
    say(&mut term, "normal", 1);
    assert_eq!(stub.received(), 1);
    assert_eq!(last_user_text(&stub, 1), "normal");
}

/// 第 18 列：Esc 終止執行中的 hook，訊息放回輸入列。
#[test]
fn esc_kills_a_running_hook() {
    let sb = Sandbox::new();
    let pid_file = sb.path("hook-pid");
    let path = pid_file.display();
    install(&sb, &[json!({"type": "command", "command": format!("echo $$ > '{path}.new'; mv '{path}.new' '{path}'; sleep 60")})]);
    let (stub, mut term) = start(&sb);
    term.send("hello\r");
    let until = |what: &str, ok: &dyn Fn() -> bool| {
        let begun = Instant::now();
        while !ok() {
            assert!(begun.elapsed() < STEP, "等不到：{what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    until("hook 開始", &|| pid_file.exists());
    let pid = std::fs::read_to_string(&pid_file).unwrap();
    let process = format!("/proc/{}", pid.trim());
    assert!(Path::new(&process).exists(), "對照：hook 執行中");
    term.send(ESC);
    until("hook 結束", &|| !Path::new(&process).exists());
    wait_input(&term, "hello");
    assert_eq!(stub.received(), 0);
}

/// 第 19 列：hook 收到使用者打的技能命令，不是展開後的內容；被擋下時技能內嵌的命令沒有執行。
#[test]
fn the_hook_sees_the_skill_command_before_expansion() {
    let sb = Sandbox::new();
    let skill = sb.path("proj/.claude/skills/sk");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: sk\ndescription: d\n---\nSKILL-BODY $ARGUMENTS\n!`touch ran`\n").unwrap();
    let hooks = [hook_on_marker(&sb, &block("WHY"))];
    sb.settings(json!({"permissions": {"allow": ["Bash(touch *)"]}, "hooks": {"UserPromptSubmit": [{"hooks": hooks}]}}));
    let (stub, mut term) = start(&sb);
    term.send("/sk BLOCK-ME\r");
    wait_input(&term, "/sk BLOCK-ME");
    assert!(!sb.ran("ran"), "被擋下時不展開技能");
    assert_eq!(stub.received(), 0);
    term.send(CTRL_U);
    say(&mut term, "/sk ARG", 1);
    let prompts: Vec<_> = inputs(&sb).iter().map(|i| i["prompt"].clone()).collect();
    assert_eq!(prompts, ["/sk BLOCK-ME", "/sk ARG"]);
    assert!(stub.request(1).to_string().contains("SKILL-BODY ARG"));
    assert!(sb.ran("ran"), "對照：放行時執行內嵌命令");
}

/// 第 20 列：不送給模型的斜線指令不執行 hook。
#[test]
fn local_slash_commands_do_not_run_the_hook() {
    let sb = Sandbox::new();
    install(&sb, &[hook(&sb, "a", "{}", 0)]);
    let (stub, mut term) = start(&sb);
    for (command, reply) in [("/help", "Available slash commands:"), ("/goal", "No goal set."), ("/permission-mode", "Current permission mode:")] {
        term.send(&format!("{command}\r"));
        wait_text(&term, reply);
    }
    assert_eq!((inputs(&sb).len(), stub.received()), (0, 0));
    say(&mut term, "normal", 1);
    let got = inputs(&sb);
    assert_eq!((got.len(), &got[0]["prompt"]), (1, &json!("normal")));
}

/// 第 21 列：被擋下的 `/goal` 不設定目標。
#[test]
fn a_blocked_goal_is_not_set() {
    let sb = Sandbox::new();
    install(&sb, &[hook_on_marker(&sb, &block("WHY"))]);
    let (stub, mut term) = start(&sb);
    term.send(&format!("/goal {BLOCKED}\r"));
    wait_input(&term, &format!("/goal {BLOCKED}"));
    term.send(CTRL_U);
    term.send("/goal\r");
    wait_text(&term, "No goal set.");
    assert!(!term.screen().all().iter().any(|l| l.contains("Goal set:")));
    assert_eq!(stub.received(), 0);
}

/// 沒有送出的 `/goal` 不留下 hook 內容。
#[test]
fn a_rejected_goal_leaves_no_context_behind() {
    let sb = Sandbox::new();
    install(&sb, &[hook(&sb, "a", &context("CTX"), 0)]);
    let (stub, mut term) = start(&sb);
    term.send(&format!("/goal {}TAIL", "A".repeat(4001)));
    term.wait("輸入完成", |s| s.lines().concat().contains("TAIL"));
    term.send("\r");
    wait_text(&term, "Goal condition too long");
    assert_eq!(stub.received(), 0);
    say(&mut term, "normal", 1);
    let texts = hook_texts(&stub.request(1));
    assert!(texts.len() == 1 && texts[0].matches("CTX").count() == 1, "{texts:?}");
}

#[test]
fn a_system_message_is_shown_and_the_message_is_sent() {
    let sb = Sandbox::new();
    install(&sb, &[hook(&sb, "a", &json!({"systemMessage": "hi from hook"}).to_string(), 0)]);
    let (stub, mut term) = start(&sb);
    say(&mut term, "normal", 1);
    wait_text(&term, "UserPromptSubmit says: hi from hook");
    assert_eq!(last_user_text(&stub, 1), "normal");
}
