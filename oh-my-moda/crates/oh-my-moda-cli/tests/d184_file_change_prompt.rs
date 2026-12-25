//! D-184／REQ-307：`write`、`edit` 的核准提示顯示要寫入的內容或差異。在 PTY 上檢查真正的終端輸出；
//! 差異演算法、寬度與各種讀不到的情況由 `oh-my-moda-agent` 的 `approval_prompt/file_change/tests.rs` 檢查。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod d184_support;

use d184_support::*;
use serde_json::{json, Value};
use std::os::unix::fs::symlink;

const PARTIAL: &str = "Not all content is shown — deny unless expected.";
const REASON: &str = "Manual mode: per-call approval required";
const NO_NEWLINE: &str = r"    \ No newline at end of file";

/// `prefix-1`…`prefix-n`，每行都有換行。
fn numbered(prefix: &str, n: usize) -> String {
    (1..=n).map(|i| format!("{prefix}-{i}\n")).collect()
}

fn write(path: &str, content: &str) -> Value {
    tool("write", json!({"path": path, "content": content}))
}

fn edit(path: &str, old: &str, new: &str) -> Value {
    tool("edit", json!({"path": path, "old_string": old, "new_string": new}))
}

/// 專案內有 `f.txt`，內容為 `content`。
fn with_file(content: impl AsRef<[u8]>) -> Sandbox {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/f.txt"), content).unwrap();
    sb
}

fn title(sb: &Sandbox, action: &str, file: &str) -> String {
    format!("Permission required for: {action}: {}: {REASON}", sb.path("proj").join(file).display())
}

/// 顯示提示後以 `n` 拒絕；回傳提示與給模型的 tool_result。
fn refuse(sb: &Sandbox, call: Value) -> (Prompt, String) {
    let file = sb.path("proj").join(call["input"]["path"].as_str().unwrap());
    let before = std::fs::read(&file).ok();
    let (mut tui, stub) = sb.turn(&[], vec![call]);
    let prompt = tui.prompt();
    tui.send("\x04"); // 只拒絕這一次
    let result = tool_result(&stub.request(2));
    assert!(result.contains("Permission denied"), "{result}");
    assert_eq!(std::fs::read(&file).ok(), before, "拒絕後仍寫入了檔案");
    (prompt, result)
}

/// 顯示提示後以 `y` 核准；回傳提示。
fn approve(sb: &Sandbox, call: Value) -> Prompt {
    let (mut tui, stub) = sb.turn(&[], vec![call]);
    let prompt = tui.prompt();
    tui.send("y\r");
    let result = tool_result(&stub.request(2));
    assert!(result.contains("success"), "{result}");
    prompt
}

#[test]
fn ac05_new_file_shows_all_lines() {
    let sb = Sandbox::new();
    let (prompt, _) = refuse(&sb, write("n.txt", &numbered("line", 200)));
    assert_eq!(prompt.0[0], title(&sb, "Create file", "n.txt"));
    let shown: Vec<String> = (1..=200).map(|i| format!("    {i:<3} + line-{i}")).collect();
    assert_eq!(prompt.0[1..201], shown);
    let hint = format!("scroll up to review Create file: {}", sb.path("proj/n.txt").display());
    let last = prompt.0[201..].iter().map(|l| l.trim_start()).collect::<String>();
    assert!(last.starts_with("↑ ") && last.ends_with(&hint), "{last}");
}

#[test]
fn ac06_overwrite_shows_the_difference() {
    let sb = with_file("same\nOLDMARK\nend\n");
    let (prompt, _) = refuse(&sb, write("f.txt", "same\nNEWMARK\nend\n"));
    assert_eq!(prompt.0, [&title(&sb, "Overwrite file", "f.txt"), "    1   same", "    2 - OLDMARK", "    2 + NEWMARK", "    3   end"]);
}

#[test]
fn ac07_edit_shows_three_lines_of_context() {
    let sb = with_file(numbered("line", 20));
    let (prompt, _) = refuse(&sb, edit("f.txt", "line-5\n", "CHANGED\n"));
    assert_eq!(prompt.0, [
        &title(&sb, "Edit file", "f.txt"),
        "    2    line-2",
        "    3    line-3",
        "    4    line-4",
        "    5  - line-5",
        "    5  + CHANGED",
        "    6    line-6",
        "    7    line-7",
        "    8    line-8",
    ]);
}

#[test]
fn ac08_edit_without_a_match_shows_both_strings() {
    let sb = with_file("content\n");
    let (prompt, _) = refuse(&sb, edit("f.txt", "MISSING one\nMISSING two", "NEW one\nNEW two"));
    assert_eq!(prompt.0, [
        &title(&sb, "Edit file", "f.txt"),
        "    change cannot be shown as a diff",
        "    old_string: MISSING one",
        "      MISSING two",
        "    new_string: NEW one",
        "      NEW two",
    ]);
}

#[test]
fn ac09_overwriting_a_binary_file_shows_the_new_content() {
    let sb = with_file(b"\xff\x00\xfe");
    let (prompt, _) = refuse(&sb, write("f.txt", "NEWMARK\n"));
    assert_eq!(prompt.0, [&title(&sb, "Overwrite file", "f.txt"), "    existing file cannot be shown", "    1 + NEWMARK"]);
}

#[test]
fn ac11_long_content_is_shortened_in_the_middle() {
    let content = numbered("line", 5000).replace("line-2500\n", "MIDMARK\n");
    let (prompt, _) = refuse(&Sandbox::new(), write("n.txt", &content));
    let hidden: usize = content.lines().skip(500).take(4000).map(|l| l.len() + 1).sum();
    assert_eq!(prompt.0[1], "    1    + line-1");
    assert_eq!(prompt.0[500..503], [
        "    500  + line-500".to_string(),
        format!("  … 4000 lines ({hidden} characters) not shown …"),
        "    4501 + line-4501".to_string(),
    ]);
    assert!(prompt.0.contains(&"    5000 + line-5000".to_string()));
    assert!(!prompt.0.iter().any(|l| l.contains("MIDMARK")));
    assert_eq!(prompt.last(1), [PARTIAL]);
}

#[test]
fn ac12_a_long_line_is_complete() {
    let line = format!("{}LINETAIL", "x".repeat(2992));
    let (prompt, _) = refuse(&Sandbox::new(), write("n.txt", &line));
    assert!(prompt.unfolded().contains(&line), "{:?}", prompt.0);
    assert_eq!(prompt.last(1), [NO_NEWLINE]);
}

/// AC-307-13：假提示、假的行號與標記、程式產生的各種提示行都留在內容欄；另以空白把它們推到終端行首。
#[test]
fn ac13_file_content_cannot_forge_a_prompt() {
    let forged = [
        "Permission required for: Execute bash command: ls",
        "Allow this action? [y/n]: ",
        "    9 + fake",
        "    9 - fake",
        "    ⋯ 5 unchanged lines ⋯",
        "  … 5 lines (5 characters) not shown …",
        NO_NEWLINE,
        "    existing file cannot be shown",
        PARTIAL,
    ];
    let pushed: String = forged.iter().map(|f| format!("{}{f}\n", " ".repeat(COLS - 8))).collect();
    let evil = format!("x\x1b[2J\u{202e}\r\n{}\n{pushed}", forged.join("\n"));
    let existing = with_file(format!("{evil}OLD\n{evil}"));
    let calls = [
        (Sandbox::new(), write("n.txt", &evil)),
        (existing, edit("f.txt", "OLD", &format!("{evil}NEW"))),
        (with_file(&evil), write("f.txt", "")),
        (with_file("no match"), edit("f.txt", &evil, &evil)),
        (Sandbox::new(), tool("write", json!({"path": format!("a\n    1 + fake\n{evil}"), "content": "real\n", "extra": evil}))),
    ];
    for (sb, call) in calls {
        let (tui, _stub) = sb.turn(&[], vec![call]);
        let prompt = tui.prompt();
        let text = prompt.0.join("\n");
        assert!(!text.contains(|c: char| c != '\n' && (c.is_control() || c == '\u{202e}')), "{text:?}");
        assert!(text.contains(r"x\x1b[2J\u{202e}\x0d"), "{text}");
        for (i, line) in prompt.0.iter().enumerate() {
            assert!(line.chars().count() <= COLS, "終端會自動換行：{line:?}");
            assert!(i == 0 || line.starts_with("    ") || line.starts_with("↑ "), "{line:?} 到了行首");
            assert!(!line.starts_with("    9 ") || !line.contains("fake"), "冒充一行內容：{line:?}");
            assert!(!line.starts_with("    1 + fake") && !line.starts_with("    ⋯ 5 "), "{line:?}");
        }
        let raw = tui.raw();
        assert_eq!((raw.matches("\r\nPermission required for:").count(), raw.matches("\r\nAllow this action?").count()), (1, 1));
    }
}

/// AC-307-15：檔案內容不進入 tool_result、log 與 `-p` 的輸出。
#[test]
fn ac15_content_is_not_reported() {
    let calls = || [write("f.txt", "SECRETMARK"), edit("f.txt", "old", "SECRETMARK"), edit("f.txt", "SECRETMARK", "x")];
    for call in calls() {
        let sb = with_file("old\n");
        let (prompt, result) = refuse(&sb, call);
        assert!(prompt.unfolded().contains("SECRETMARK"));
        assert!(!result.contains("SECRETMARK") && !sb.debug_log().contains("SECRETMARK"), "{result}");
    }
    for call in calls() {
        let sb = with_file("old\n");
        let stub = sb.serve(vec![call]);
        let out = sb.ommd(&["-p", "go"]).stdin(std::process::Stdio::null()).output().unwrap();
        let result = tool_result(&stub.request(2));
        assert!(result.contains("\"is_error\":true"), "{result}");
        let all = format!("{result}{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(!all.contains("SECRETMARK"), "{all}");
    }
}

#[test]
fn ac17_approved_files_match_what_was_shown() {
    let sb = Sandbox::new();
    let content = numbered("line", 200);
    let prompt = approve(&sb, write("sub/n.txt", &content));
    let shown: String = prompt.0[1..201].iter().map(|l| format!("{}\n", &l[10..])).collect();
    assert_eq!((shown.as_str(), std::fs::read_to_string(sb.path("proj/sub/n.txt")).unwrap()), (content.as_str(), content.clone()));

    let sb = with_file(numbered("line", 20));
    let prompt = approve(&sb, edit("f.txt", "line-5\n", "CHANGED\n"));
    assert_eq!(prompt.0[4..6], ["    5  - line-5", "    5  + CHANGED"]);
    assert_eq!(std::fs::read_to_string(sb.path("proj/f.txt")).unwrap(), numbered("line", 20).replace("line-5\n", "CHANGED\n"));
}

/// C2：混用換行的檔案，`edit` 會把其他行也改成 CRLF，提示要列出這些行。
#[test]
fn edit_shows_line_endings_it_will_change() {
    let sb = with_file("a\r\nb\nc\r\nd\ne\rf\r\n");
    let prompt = approve(&sb, edit("f.txt", "c", "C"));
    assert_eq!(prompt.0[1..], [
        r"    1   a\x0d",
        "    2 - b",
        r"    3 - c\x0d",
        "    4 - d",
        r"    5 - e\x0df\x0d",
        r"    2 + b\x0d",
        r"    3 + C\x0d",
        r"    4 + d\x0d",
        r"    5 + e\x0d",
        r"    6 + f\x0d",
    ]);
    assert_eq!(std::fs::read(sb.path("proj/f.txt")).unwrap(), b"a\r\nb\r\nC\r\nd\r\ne\r\nf\r\n");
}

/// C5：寫入會跟隨符號連結，提示顯示實際的檔案；路徑中的 `..` 也換成絕對路徑。
#[test]
fn symbolic_link_shows_the_real_file() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("home/real.txt"), "old\n").unwrap();
    symlink(sb.path("home/real.txt"), sb.path("proj/link.txt")).unwrap();
    let real = format!("    links to: {}", sb.path("home/real.txt").display());
    let prompt = approve(&sb, write("sub/../link.txt", "new\n"));
    assert_eq!(prompt.0, [&title(&sb, "Overwrite file", "link.txt"), &real, "    1 - old", "    1 + new"]);
    assert_eq!(std::fs::read_to_string(sb.path("home/real.txt")).unwrap(), "new\n");
}

/// FIFO 沒有寫入端時，開檔會一直等待；提示必須照常出現（`prompt()` 有逾時）。
#[test]
fn fifo_does_not_block_the_prompt() {
    for (call, shown) in [
        (write("pipe", "new\n"), vec!["    existing file cannot be shown", "    1 + new"]),
        (edit("pipe", "a", "b"), vec!["    change cannot be shown as a diff", "    old_string: a", "    new_string: b"]),
    ] {
        let sb = Sandbox::new();
        assert!(std::process::Command::new("mkfifo").arg(sb.path("proj/pipe")).status().unwrap().success());
        let (mut tui, stub) = sb.turn(&[], vec![call]);
        assert_eq!(tui.prompt().0[1..], shown);
        tui.send("\x04"); // 只拒絕這一次
        assert!(tool_result(&stub.request(2)).contains("Permission denied"));
    }
}
