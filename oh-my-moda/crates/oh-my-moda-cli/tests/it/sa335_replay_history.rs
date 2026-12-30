//! SA-335：恢復會話時在畫面重播先前的對話（REQ-010 FR-010-15～23，AC-010-13～21）。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

const ID: &str = "33500000-0000-4000-8000-000000000001";
const OTHER: &str = "33500000-0000-4000-8000-000000000002";
const TALL: Size = Some((120, 70));
const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];

fn user(text: &str) -> Value {
    json!({"type": "user", "text": text})
}

fn assistant(text: &str) -> Value {
    json!({"type": "assistant", "text": text})
}

fn call(id: &str, command: &str) -> Value {
    json!({"type": "assistant", "text": "", "tool_calls": [{"id": id, "name": "bash", "arguments": {"command": command}}]})
}

fn result(id: &str, content: &str) -> Value {
    json!({"type": "tool_result", "tool_call_id": id, "content": content})
}

fn transcript(sb: &Sandbox, id: &str) -> PathBuf {
    sb.path("sessions").join(format!("{id}.messages.jsonl"))
}

fn read(sb: &Sandbox, id: &str) -> String {
    std::fs::read_to_string(transcript(sb, id)).unwrap_or_default()
}

/// 建立會話 `id`，再把紀錄換成 `lines`。
fn session(sb: &Sandbox, id: &str, lines: &[Value]) {
    let (_, port) = Stub::start(Vec::new());
    assert!(sb.print(port, &["-p", "seed", "--session-id", id], &[]));
    assert!(read(sb, id).contains("seed"));
    write(sb, id, &lines.iter().map(|l| format!("{l}\n")).collect::<String>());
}

fn write(sb: &Sandbox, id: &str, text: &str) {
    std::fs::write(transcript(sb, id), text).unwrap();
}

/// 等輸入區畫好而且沒有進行中的回合。
fn idle(tui: &Tui, shown: &str) {
    tui.wait(&format!("{shown} 與閒置的輸入區"), || {
        let screen = tui.screen();
        screen.contains(shown) && screen.contains("shift+tab") && !screen.contains("esc to interrupt")
    });
}

fn resume(sb: &Sandbox, port: u16, args: &[&str], shown: &str) -> Tui {
    let tui = Tui::start(sb, port, TALL, &[BYPASS, args].concat());
    idle(&tui, shown);
    tui
}

fn quit(mut tui: Tui) {
    tui.send("/exit\r");
    tui.wait_exit();
}

/// 畫面上從 `first` 到 `last` 的各列，不含耗時列。
fn talk(tui: &Tui, first: &str, last: &str) -> Vec<String> {
    let screen = tui.screen();
    let rows: Vec<&str> = screen.lines().collect();
    let from = rows.iter().position(|r| r.contains(first)).unwrap_or_else(|| panic!("沒有 {first}：\n{screen}"));
    let to = rows.iter().rposition(|r| r.contains(last)).unwrap_or_else(|| panic!("沒有 {last}：\n{screen}"));
    rows[from..=to].iter().filter(|r| !r.starts_with('✻')).map(|r| r.to_string()).collect()
}

/// AC-010-13：四種恢復方式都與進行中的畫面逐列相同，之後可以繼續對話。
#[test]
fn replay_looks_like_the_live_conversation() {
    let sb = Sandbox::new();
    let (_, port) = Stub::start(vec![
        Reply::Sse(vec![text("Counting **now**."), bash("t1", "seq 1 12")]),
        Reply::Sse(vec![text("- counted\n- `done`")]),
        Reply::Sse(vec![bash("t2", "echo boom; exit 3")]),
        Reply::Sse(vec![text("it failed")]),
        Reply::Sse(vec![text("third reply")]),
    ]);
    let mut tui = Tui::start(&sb, port, TALL, &[BYPASS, &["--session-id", ID]].concat());
    for (ask, reply) in [("ask one", "counted"), ("ask two", "it failed"), ("ask three", "third reply")] {
        tui.send(&format!("{ask}\r"));
        idle(&tui, reply);
    }
    let live = talk(&tui, "❯ ask one", "third reply");
    quit(tui);
    let shown = live.join("\n");
    for expected in ["Bash(seq 1 12)", "… +9 lines", "Bash(echo boom; exit 3)", "exit code: 3", "❯ ask two", "❯ ask three"] {
        assert!(shown.contains(expected), "{expected}：\n{shown}");
    }

    let ways: [&[&str]; 4] = [&["--resume", ID], &["--continue"], &["--session-id", ID], &["--resume", ID, "--fork-session"]];
    for args in ways {
        let (stub, port) = Stub::start(vec![Reply::Sse(vec![text("fourth reply")])]);
        let before = read(&sb, ID);
        let mut tui = resume(&sb, port, args, "third reply");
        assert_eq!(talk(&tui, "❯ ask one", "third reply"), live, "{args:?}");
        assert!(tui.screen().lines().last().is_some_and(|l| l.contains("shift+tab")), "{}", tui.screen());
        tui.send("ask four\r");
        idle(&tui, "fourth reply");
        assert_eq!(count_text(&stub.request(1), "ask one"), 1, "{args:?}");
        quit(tui);
        assert_eq!(read(&sb, ID) == before, args.contains(&"--fork-session"), "{args:?}");
        write(&sb, ID, &before);
    }
}

/// AC-010-14：最後 200 筆；每輪 2 筆與每輪 4 筆。
#[test]
fn only_the_last_two_hundred_records_are_replayed() {
    let sb = Sandbox::new();
    let plain: Vec<Value> = (1..=600).flat_map(|i| [user(&format!("q{i}-end")), assistant(&format!("r{i}-end"))]).collect();
    let tools: Vec<Value> = (1..=300)
        .flat_map(|i| {
            let id = format!("t{i}");
            [user(&format!("q{i}-end")), call(&id, "true"), result(&id, "ok"), assistant(&format!("r{i}-end"))]
        })
        .collect();
    for (lines, first, last) in [(plain, 501, 600), (tools, 251, 300)] {
        session(&sb, ID, &lines);
        let (_, port) = Stub::start(Vec::new());
        let tui = resume(&sb, port, &["--resume", ID], &format!("r{last}-end"));
        let raw = tui.raw();
        let shown = |i: usize| (raw.contains(&format!("q{i}-end")), raw.contains(&format!("r{i}-end")));
        for i in first..=last {
            assert_eq!(shown(i), (true, true), "第 {i} 輪");
        }
        assert_eq!(shown(first - 1), (false, false));
        assert_eq!(shown(1), (false, false));
        quit(tui);
    }
}

/// AC-010-15 前半：範圍的第一筆是工具結果時不顯示；呼叫在範圍內時顯示。
#[test]
fn result_without_its_call_is_skipped() {
    let sb = Sandbox::new();
    for (turns, shown) in [(99, false), (98, true)] {
        let mut lines = vec![user("old"), call("t", "true"), result("t", "ORPHAN"), assistant("after-orphan")];
        lines.extend((1..=turns).flat_map(|i| [user(&format!("q{i}")), assistant(&format!("r{i}-end"))]));
        session(&sb, ID, &lines);
        let (_, port) = Stub::start(Vec::new());
        let tui = resume(&sb, port, &["--resume", ID], &format!("r{turns}-end"));
        assert!(tui.raw().contains("after-orphan"));
        assert_eq!(tui.raw().contains("ORPHAN"), shown, "{turns} 輪");
        quit(tui);
    }
}

/// AC-010-15 後半：從最後一個壓縮點開始，先印一行說明與逐字稿路徑。
#[test]
fn compacted_session_starts_at_the_compaction_point() {
    let sb = Sandbox::new();
    let old = [user("old-question"), assistant("old-answer")];
    let new = [user("new-question"), assistant("new-answer")];
    let compact = [
        json!({"type": "system", "subtype": "compact_boundary", "trigger": "manual"}),
        json!({"type": "compact_summary", "isCompactSummary": true, "text": "SUMMARY-TEXT"}),
    ];
    for compacted in [true, false] {
        let middle = if compacted { &compact[..] } else { &[] };
        session(&sb, ID, &[&old[..], middle, &new[..]].concat());
        let (_, port) = Stub::start(Vec::new());
        let tui = resume(&sb, port, &["--resume", ID], "new-answer");
        let raw = tui.raw();
        assert_eq!(tui.count("Conversation compacted · "), usize::from(compacted));
        assert_eq!(raw.contains(&format!("{ID}.messages.jsonl")), compacted, "{raw}");
        assert_eq!((raw.contains("old-question"), raw.contains("old-answer")), (!compacted, !compacted), "{raw}");
        assert!(raw.contains("new-question") && !raw.contains("SUMMARY-TEXT"), "{raw}");
        quit(tui);
    }
}

/// AC-010-16：只有錯誤標記決定樣式（錯誤顯示 5 行、紅色標記）；沒有結果顯示 `Interrupted`。
#[test]
fn error_style_comes_from_the_recorded_mark_only() {
    let sb = Sandbox::new();
    let content = "Error: exit code 3\nl2\nl3\nl4\nl5\nl6";
    let mut marked = result("t", content);
    marked["is_error"] = json!(true);
    let mut colors = Vec::new();
    for (record, more) in [(Some(marked), "… +1 lines"), (Some(result("t", content)), "… +3 lines"), (None, "Interrupted")] {
        let lines: Vec<Value> = [Some(user("go")), Some(call("t", "false")), record, Some(assistant("the-end"))].into_iter().flatten().collect();
        session(&sb, ID, &lines);
        let (_, port) = Stub::start(Vec::new());
        let tui = resume(&sb, port, &["--resume", ID], "the-end");
        let screen = tui.screen();
        for text in ["… +1 lines", "… +3 lines", "Interrupted"] {
            assert_eq!(screen.contains(text), text == more, "{more}：\n{screen}");
        }
        let raw = tui.raw();
        let header = raw.lines().find(|l| l.contains("Bash") && l.contains("(false)")).unwrap_or_else(|| panic!("{raw}"));
        colors.push(header.split('●').next().unwrap().to_string());
        quit(tui);
    }
    assert!(colors[0] != colors[1] && colors[0] != colors[2] && colors[1] != colors[2], "{colors:?}");
}

/// AC-010-17：重播沒有副作用；之後的回合才送請求、執行工具與 hook。
#[test]
fn replay_has_no_side_effects() {
    let sb = Sandbox::new();
    let marker = |name: &str| format!("touch '{}'", sb.path("proj").join(name).display());
    session(&sb, ID, &[user("go"), call("t", &marker("replayed")), result("t", "ok"), assistant("the-end")]);
    let hook = |name: &str| json!([{"hooks": [{"type": "command", "command": marker(name)}]}]);
    sb.settings(json!({"hooks": {"PreToolUse": hook("pre"), "PostToolUse": hook("post"), "UserPromptSubmit": hook("prompt")}}));
    let before = read(&sb, ID);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("t9", &marker("live"))]), Reply::Json(vec![text("live-end")])]);
    let mut tui = resume(&sb, port, &["--resume", ID], "the-end");
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!(stub.received(), 0);
    for name in ["replayed", "pre", "post", "prompt", "live"] {
        assert!(!sb.ran(name), "{name}");
    }
    assert_eq!(read(&sb, ID), before);
    tui.send("again\r");
    idle(&tui, "live-end");
    assert!(sb.ran("live") && sb.ran("pre") && !sb.ran("replayed"));
    assert!(read(&sb, ID).starts_with(&before) && read(&sb, ID).contains("live-end"));
    quit(tui);
}

/// AC-010-18：紀錄中的控制序列都不會原樣輸出，前後文字仍看得到。
#[test]
fn control_sequences_are_removed() {
    let sb = Sandbox::new();
    let bad = ["\x1b]0;SA335\x07", "\x1b]52;c;UFdO\x07", "\x1b[2J", "\x1b[31m", "\r", "\x08", "\u{9b}31m", "\u{202e}"];
    let all: String = bad.iter().map(|s| format!("AA{s}ZZ ")).collect();
    session(&sb, ID, &[user(&all), call("t", &format!("echo {all}")), result("t", &all), assistant(&all), assistant("the-end")]);
    let (_, port) = Stub::start(Vec::new());
    let tui = resume(&sb, port, &["--resume", ID], "the-end");
    let raw = tui.raw();
    for s in bad {
        assert!(!raw.contains(&format!("AA{s}")), "{s:?}：{raw:?}");
    }
    assert!(!raw.contains("\x1b]0;SA335") && !raw.contains("\x1b]52;"), "{raw:?}");
    let screen = tui.screen();
    assert!(screen.contains("Bash(echo AA"), "{screen}");
    assert!(screen.matches("AAZZ").count() >= 3 * bad.len(), "{screen}");
    quit(tui);
}

/// AC-010-19：取消或找不到會話時畫面不變；選定後換成該會話的對話。
#[test]
fn resume_command_replaces_the_conversation_on_screen() {
    let sb = Sandbox::new();
    session(&sb, ID, &[user("s-question"), call("t", "true"), result("t", "s-output"), assistant("s-answer")]);
    let replies = ["a-first", "a-second", "s-next"].map(|t| Reply::Sse(vec![text(t)]));
    let (stub, port) = Stub::start(replies.to_vec());
    let mut tui = Tui::start(&sb, port, TALL, &[BYPASS, &["--session-id", OTHER]].concat());
    tui.send("a-question\r");
    idle(&tui, "a-first");
    tui.send("/resume\r");
    tui.wait_count("Enter number", 1);
    tui.send("\n");
    idle(&tui, "resume cancelled");
    tui.send("/resume 33500000-0000-4000-8000-00000000dead\r");
    idle(&tui, "找不到會話");
    assert!(tui.screen().contains("a-question") && !tui.raw().contains("s-answer"), "{}", tui.screen());
    tui.send("a-more\r");
    idle(&tui, "a-second");
    assert!(read(&sb, OTHER).contains("a-more") && !read(&sb, ID).contains("a-more"));

    tui.send(&format!("/resume {ID}\r"));
    idle(&tui, "s-answer");
    let screen = tui.screen();
    for text in ["(loaded)", "❯ s-question", "Bash(true)", "s-output"] {
        assert!(screen.contains(text), "{text}：\n{screen}");
    }
    for text in ["a-question", "a-first", "a-more", "a-second"] {
        assert!(!screen.contains(text), "{text}：\n{screen}");
    }
    tui.send("to-s\r");
    idle(&tui, "s-next");
    let request = stub.request(3);
    assert_eq!((count_text(&request, "s-question"), count_text(&request, "a-question")), (1, 0), "{request:#}");
    assert!(read(&sb, ID).contains("to-s") && !read(&sb, OTHER).contains("to-s"));
    quit(tui);
}

/// AC-010-20：`-p` 的各種輸出格式與 stdout 不是終端時都不重播。
#[test]
fn nothing_is_replayed_without_a_terminal() {
    let sb = Sandbox::new();
    session(&sb, ID, &[user("old-question"), assistant("old-answer")]);
    let (_, port) = Stub::start(Vec::new());
    let runs: [&[&str]; 4] = [
        &["-p", "x", "--resume", ID, "--output-format", "text"],
        &["-p", "x", "--resume", ID, "--output-format", "json"],
        &["-p", "x", "--resume", ID, "--output-format", "stream-json", "--verbose"],
        &["--interactive", "--resume", ID],
    ];
    for args in runs {
        let out = sb.command(port, args).stdin(Stdio::null()).output().unwrap();
        let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success() && stderr.contains("(loaded)"), "{args:?}：{stdout}{stderr}");
        assert!(args[0] != "-p" || stdout.contains("END"), "{args:?}：{stdout}");
        assert!(!stdout.contains("old-") && !stderr.contains("old-"), "{args:?}：{stdout}{stderr}");
    }
    let tui = resume(&sb, port, &["--resume", ID], "old-answer"); // 對照：終端上會重播
    quit(tui);
}

/// AC-010-21：損壞或不認得的行略過，其餘照常顯示，可以繼續對話。沒有訊息的會話不印任何內容。
#[test]
fn unreadable_lines_are_skipped() {
    let sb = Sandbox::new();
    session(&sb, ID, &[]);
    let unknown = json!({"type": "request_usage", "model": "HIDDEN", "usage": {}});
    let lines = [user("q-one"), assistant("r-one"), user("q-two"), assistant("r-two")].map(|l| l.to_string());
    let text = format!("{}\n{}\n{{bad\n{unknown}\n{}\n{}\n", lines[0], lines[1], lines[2], lines[3]);
    write(&sb, ID, &text);
    let (stub, port) = Stub::start(Vec::new());
    let mut tui = resume(&sb, port, &["--resume", ID], "r-two");
    let raw = tui.raw();
    assert!(["q-one", "r-one", "q-two"].iter().all(|t| raw.contains(t)), "{raw}");
    assert!(!raw.contains("{bad") && !raw.contains("HIDDEN"), "{raw}");
    tui.send("go on\r");
    idle(&tui, "END");
    assert_eq!(count_text(&stub.request(1), "q-two"), 1);
    quit(tui);

    write(&sb, ID, "");
    let tui = resume(&sb, port, &["--resume", ID], "shift+tab");
    assert!(!tui.screen().contains("q-one") && !tui.raw().contains("Conversation compacted"), "{}", tui.screen());
    quit(tui);
}
