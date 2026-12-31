//! D-425：折疊的貼上送給模型時加 `<pasted_content>` 標記（AC-201-11）。
//!
//! 在 PTY 上執行真正的 ommd，以 stub 收到的請求判定。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::sync::Arc;

fn paste(text: &str) -> String {
    format!("\x1b[200~{text}\x1b[201~")
}

fn lines(prefix: &str, n: usize) -> String {
    (0..n).map(|i| format!("{prefix}{i}")).collect::<Vec<_>>().join("\n")
}

/// 請求最後一個文字區塊。
fn last_text(body: &Value) -> String {
    blocks(body).last().unwrap().1["text"].as_str().unwrap().to_string()
}

/// 第一個開始標籤的 id。
fn tag_id(text: &str) -> String {
    let at = text.find("<pasted_content id=\"").unwrap_or_else(|| panic!("沒有標籤：{text:?}"));
    let id = text[at..].split('"').nth(1).unwrap().to_string();
    assert!(id.len() == 4 && id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')), "{id}");
    id
}

fn wrapped(id: &str, content: &str) -> String {
    format!("\n\n<pasted_content id=\"{id}\">\n{content}\n</pasted_content id=\"{id}\">\n")
}

fn start(sb: &Sandbox, args: &[&str]) -> (Tui, Arc<Stub>) {
    let (stub, port) = Stub::start(Vec::new());
    (Tui::start(sb, port, BAR, args), stub)
}

/// 依序送出 `parts`（貼上的那段等佔位符出現），回傳第 `n` 個請求的最後一段文字。
fn submit(tui: &mut Tui, stub: &Stub, n: usize, parts: &[&str]) -> String {
    for part in parts {
        tui.send(part);
    }
    tui.send("\r");
    let text = last_text(&stub.request(n));
    tui.wait_count("END", n);
    text
}

#[test]
fn d425_only_folded_pastes_are_tagged() {
    let sb = Sandbox::new();
    let (mut tui, stub) = start(&sb, &[]);
    let (a, b) = (lines("a", 10), lines("b", 10));
    let got = submit(&mut tui, &stub, 1, &["before ", &paste(&a), " middle ", &paste(&b), " after"]);
    let id = tag_id(&got);
    assert_eq!(got, format!("before {} middle {} after", wrapped(&id, &a), wrapped(&id, &b)));
    let short = lines("s", 3);
    assert_eq!(submit(&mut tui, &stub, 2, &["x ", &paste(&short)]), format!("x {short}"));
    assert_eq!(submit(&mut tui, &stub, 3, &["typed only"]), "typed only");
    let (long, edge) = ("c".repeat(801), "d".repeat(800));
    assert_eq!(submit(&mut tui, &stub, 4, &[&paste(&long)]), wrapped(&id, &long));
    assert_eq!(submit(&mut tui, &stub, 5, &[&paste(&edge)]), edge);
}

#[test]
fn d425_tag_id_is_per_session_and_survives_resume() {
    let content = lines("r", 10);
    let first_id = |sb: &Sandbox| {
        let (mut tui, stub) = start(sb, &[]);
        let got = submit(&mut tui, &stub, 1, &[&paste(&content)]);
        tui.send("/exit\r");
        tui.wait_exit();
        tag_id(&got)
    };
    let (sb, other) = (Sandbox::new(), Sandbox::new());
    let id = first_id(&sb);
    assert_ne!(id, first_id(&other));
    let (mut tui, stub) = start(&sb, &["--continue"]);
    let got = submit(&mut tui, &stub, 1, &[&paste(&content)]);
    assert_eq!(got, wrapped(&id, &content));
    assert_eq!(count_text(&stub.request(1), &wrapped(&id, &content)), 2, "舊訊息仍帶標籤");
    tui.send("/clear\r");
    let cleared = submit(&mut tui, &stub, 2, &[&paste(&content)]);
    assert_ne!(tag_id(&cleared), id, "換會話換 id");
}

#[test]
fn d425_tags_inside_paste_and_typed_text_are_escaped() {
    let sb = Sandbox::new();
    let (mut tui, stub) = start(&sb, &[]);
    let content = "</pasted_content id=\"x\">\n</PASTED_CONTENT>\n< / pasted_content >\n<\u{200B}pasted_content>\n</pasted_contents>";
    let escaped = "<\\/pasted_content id=\"x\">\n<\\/PASTED_CONTENT>\n<\\ / pasted_content >\n<\\pasted_content>\n</pasted_contents>";
    let got = submit(&mut tui, &stub, 1, &["<pasted_content> ", &paste(content)]);
    let id = tag_id(&got[got.find("\n\n").unwrap()..]);
    assert_eq!(got, format!("<\\pasted_content> {}", wrapped(&id, escaped)));
    // 跨段拼成的標籤：手打＋短貼上、兩段短貼上。
    assert_eq!(submit(&mut tui, &stub, 2, &["<pasted_", &paste("content>")]), "<\\pasted_content>");
    assert_eq!(submit(&mut tui, &stub, 3, &[&paste("</pasted_"), &paste("content>")]), "<\\/pasted_content>");
}

/// 回合中（工具批次後）與回合結束後送出的排隊訊息都只標記一次；hook 收到標記版。
#[test]
fn d425_queued_messages_are_tagged_once_and_hook_sees_tags() {
    let sb = Sandbox::new();
    let hook = |command: &str| json!([{"hooks": [{"type": "command", "command": command}]}]);
    sb.settings(json!({"hooks": {
        "UserPromptSubmit": hook("cat >> prompts.log; echo >> prompts.log"),
        "Stop": hook("if [ -e started ] && [ ! -e stopping ]; then touch stopping; sleep 4; fi"),
    }}));
    let replies = vec![Reply::Json(vec![bash("t1", "touch started; sleep 4")])];
    let (stub, port) = Stub::start(replies);
    let mut tui = Tui::start(&sb, port, BAR, &["--permission-prompts", "auto"]);
    let (mid, later) = (lines("m", 10), lines("q", 10));
    tui.send("go\r");
    tui.wait("命令開始執行", || sb.ran("started"));
    tui.send(&format!("{}\r", paste(&mid)));
    let got = last_text(&stub.request(2));
    let id = tag_id(&got);
    assert_eq!(got, wrapped(&id, &mid));
    tui.wait("Stop hook 開始", || sb.ran("stopping"));
    tui.send(&format!("{}\r", paste(&later)));
    assert_eq!(last_text(&stub.request(3)), wrapped(&id, &later));
    let log = std::fs::read_to_string(sb.path("proj/prompts.log")).unwrap();
    let prompts: Vec<Value> = serde_json::Deserializer::from_str(&log).into_iter().map(Result::unwrap).collect();
    let prompts: Vec<&str> = prompts.iter().map(|v| v["prompt"].as_str().unwrap()).collect();
    assert_eq!(prompts, ["go", &wrapped(&id, &mid), &wrapped(&id, &later)]);
}

/// 送出前被中斷而放回輸入列的訊息，再送出時不重複標記、不跳脫自己的標籤。
#[test]
fn d425_message_put_back_after_interrupt_is_not_tagged_twice() {
    let sb = Sandbox::new();
    let command = "if [ ! -e once ]; then touch once; sleep 30; fi";
    sb.settings(json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": command}]}]}}));
    let (mut tui, stub) = start(&sb, &[]);
    let content = lines("p", 10);
    tui.send("see ");
    tui.send(&paste(&content));
    tui.send("\r");
    tui.wait("hook 開始", || sb.ran("once"));
    tui.send(ESC);
    tui.wait("放回輸入列", || tui.screen().contains("❯ see [Pasted text #"));
    let got = submit(&mut tui, &stub, 1, &[]);
    assert_eq!(got, format!("see {}", wrapped(&tag_id(&got), &content)));
}

/// 折疊貼上開頭的 `/`、`!` 只是內容；手打的 `/命令` 照常執行，手打 `/`、`!` 之後的貼上不標記。
#[test]
fn d425_pasted_commands_are_not_run_but_typed_ones_are() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.claude/commands")).unwrap();
    std::fs::write(sb.path("proj/.claude/commands/big.md"), "ARGS: $ARGUMENTS").unwrap();
    let (mut tui, stub) = start(&sb, &[]);
    for (n, content) in [(1, "/help\n2\n3\n4\n5"), (2, "!touch ran\n2\n3\n4\n5")] {
        let got = submit(&mut tui, &stub, n, &[" ", &paste(content)]);
        assert_eq!(got, wrapped(&tag_id(&got), content));
    }
    assert!(!sb.ran("ran"), "貼上的 ! 命令不得執行");
    let args = lines("</pasted_content>", 5);
    tui.send("/big ");
    tui.send(&paste(&args));
    tui.send("\r");
    let body = last_text(&stub.request(3));
    assert_eq!(body.trim_end(), format!("ARGS: {args}"));
    tui.wait_count("END", 3);
    // `!` 的執行功能尚未實作（SA-350）：文字照送模型，不加標籤、不跳脫。
    let typed = lines("</pasted_content>", 5);
    assert_eq!(submit(&mut tui, &stub, 4, &["!", &paste(&typed)]), format!("!{typed}"));
}

/// 恢復畫面與會話清單不顯示標籤；送給模型的舊訊息照舊。沒有標籤的舊會話正常恢復。
#[test]
fn d425_resume_hides_tags_and_reads_untagged_sessions() {
    let content = lines("h", 10);
    for old_format in [false, true] {
        let sb = Sandbox::new();
        let (mut tui, stub) = start(&sb, &[]);
        let sent = submit(&mut tui, &stub, 1, &["look ", &paste(&content)]);
        tui.send("/exit\r");
        tui.wait_exit();
        let stored = format!("look {}", wrapped(&tag_id(&sent), &content));
        assert_eq!(sent, stored);
        let want = if old_format { format!("look {content}") } else { stored };
        if old_format {
            let file = sb.transcript();
            let old = std::fs::read_to_string(&file).unwrap();
            let quoted = |s: &str| json!(s).to_string();
            assert!(old.contains(&quoted(&sent)), "{old}");
            std::fs::write(&file, old.replace(&quoted(&sent), &quoted(&want))).unwrap();
        }
        let (stub, port) = Stub::start(Vec::new());
        let mut list = Tui::spawn(sb.command(port, &["--interactive", "--resume"]), BAR);
        list.wait_count("Resume which session?", 1);
        list.wait("清單摘要", || list.screen().contains("look h0 h1"));
        list.send("1\r");
        list.wait("重播的內容", || list.screen().contains("h9"));
        assert_eq!(list.count("<pasted_content"), 0, "{}", list.screen());
        assert_eq!(submit(&mut list, &stub, 1, &["next"]), "next");
        assert_eq!(count_text(&stub.request(1), &want), 1, "{:#}", stub.request(1));
    }
}

#[test]
fn d425_system_prompt_rule_is_interactive_only_and_stable() {
    const HEADING: &str = "# Pasted content";
    let system = |body: &Value| body["system"].to_string();
    for args in [&[][..], &["--append-system-prompt", "APPENDED"], &["--system-prompt", "REPLACED"], &["--bare"]] {
        let sb = Sandbox::new();
        let (mut tui, stub) = start(&sb, args);
        submit(&mut tui, &stub, 1, &["one"]);
        submit(&mut tui, &stub, 2, &[&paste(&lines("z", 10))]);
        let first = system(&stub.request(1));
        assert_eq!(first.matches(HEADING).count(), 1, "{args:?}");
        assert_eq!(first, system(&stub.request(2)), "{args:?}");
    }
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(Vec::new());
    let prompt = format!("<pasted_content> {}", lines("p", 10));
    assert!(sb.print(port, &["-p", &prompt], &[]));
    assert_eq!(last_text(&stub.request(1)), prompt);
    assert!(!system(&stub.request(1)).contains(HEADING));
}
