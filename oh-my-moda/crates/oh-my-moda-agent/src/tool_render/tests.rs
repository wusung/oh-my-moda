use super::file_preview::MAX_DIFF_ROWS;
use super::header::{first_command_line, header_text, path_from, tool_summary, truncate_chars};
use super::result::{Look, display_text, result_rows};
use super::*;
use oh_my_moda_ui::theme::ColorDepth;
use serde_json::json;
use std::path::Path;

#[test]
fn truncate_ascii_under_limit() {
    assert_eq!(truncate_chars("hello", 80), "hello");
}

#[test]
fn truncate_ascii_over_limit() {
    let s = "a".repeat(100);
    let out = truncate_chars(&s, 80);
    assert_eq!(out.chars().count(), 80);
    assert!(out.ends_with(ellipsis()));
}

#[test]
fn truncate_multibyte_never_splits_char() {
    let s = "好".repeat(100);
    let out = truncate_chars(&s, 10);
    assert_eq!(out.chars().count(), 10);
    assert!(out.ends_with(ellipsis()));
}

#[test]
fn first_command_line_skips_blank_lines() {
    assert_eq!(first_command_line("\n  \necho hi\necho bye"), "echo hi");
    assert_eq!(first_command_line(""), "");
}

#[test]
fn summary_uses_first_command_line_only() {
    let args = serde_json::json!({"command": "cargo test\nrm -rf /"});
    assert_eq!(tool_summary("bash", &args).as_deref(), Some("cargo test"));
}

#[test]
fn summary_write_uses_path() {
    let args = serde_json::json!({"path": "/nonexistent/x.txt", "content": "hi"});
    assert_eq!(tool_summary("write", &args).as_deref(), Some("/nonexistent/x.txt"));
}

#[test]
fn display_text_empty_exec_shape_is_empty_string() {
    let raw = r#"{"stdout":"","stderr":"","status":0}"#;
    assert_eq!(display_text(raw), "");
}

#[test]
fn display_text_unwraps_bash_shape() {
    let raw = r#"{"stdout":"out\n","stderr":"warn\n","status":0}"#;
    assert_eq!(display_text(raw), "out\nstderr: warn");
}

#[test]
fn display_text_surfaces_nonzero_exit() {
    let raw = r#"{"stdout":"","stderr":"","status":3}"#;
    assert_eq!(display_text(raw), "exit code: 3");
}

#[test]
fn display_text_extracts_error_field() {
    let raw = r#"{"error":"File does not exist: /nope"}"#;
    assert_eq!(display_text(raw), "File does not exist: /nope");
}

#[test]
fn elapsed_formats() {
    assert_eq!(format_elapsed(0), "0s");
    assert_eq!(format_elapsed(59), "59s");
    assert_eq!(format_elapsed(60), "1m00s");
    assert_eq!(format_elapsed(65), "1m05s");
    assert_eq!(format_elapsed(600), "10m00s");
}

#[test]
fn display_name_capitalizes() {
    assert_eq!(display_name("bash"), "Bash");
    assert_eq!(display_name("write"), "Write");
    assert_eq!(display_name("edit"), "Update");
    assert_eq!(display_name("webfetch"), "WebFetch");
    assert_eq!(display_name("mcp__x"), "Mcp__x");
}

const PLAIN: Look = Look { width: 100, utf8: true, depth: ColorDepth::None };

fn block(text: &str, is_error: bool, look: Look) -> String {
    look.block(&result_rows(text, is_error, look))
}

fn numbered(prefix: &str, n: usize) -> String {
    (1..=n).map(|i| format!("{prefix}{i}\n")).collect()
}

/// FR-200-02、FR-315-09：前 3 行（錯誤 5 行），第一列 `  ⎿  `，後續列縮排五格。
#[test]
fn result_block_layout() {
    assert_eq!(block(&numbered("l", 10), false, PLAIN), "  ⎿  l1\n     l2\n     l3\n     … +7 lines");
    assert_eq!(block(&numbered("e", 8), true, PLAIN), "  ⎿  e1\n     e2\n     e3\n     e4\n     e5\n     … +3 lines");
    assert_eq!(block("\n a\nb\n\n", false, PLAIN), "  ⎿   a\n     b");
    for empty in ["", "   \n \n"] {
        assert_eq!(block(empty, false, PLAIN), "  ⎿  (no output)");
    }
    let ascii = Look { utf8: false, ..PLAIN };
    assert_eq!(block(&numbered("l", 4), false, ascii), "  |  l1\n     l2\n     l3\n     ... +1 lines");
    let color = Look { depth: ColorDepth::TrueColor, ..PLAIN };
    assert_eq!(block("x", false, color), "\x1b[38;2;168;168;168m  ⎿  \x1b[0mx");
}

/// 控制字元移除；長行折行後仍在縮排之內，不會到行首冒充標頭。
#[test]
fn result_text_cannot_escape_the_block() {
    assert_eq!(block("a\x1b[2Jb\x1b]0;t\x07c\rd\u{202e}", false, PLAIN), "  ⎿  abcd");
    let narrow = Look { width: 15, ..PLAIN };
    assert_eq!(block("0123456789● Bash(x)", false, narrow), "  ⎿  0123456789\n     ● Bash(x)");
    assert_eq!(block("中文中文中文", false, narrow), "  ⎿  中文中文中\n     文");
    let long = result_rows(&"x".repeat(2000), false, PLAIN).concat();
    assert_eq!(long, "x".repeat(500) + "…");
}

/// 畫面不得出現內部 JSON。
#[test]
fn objects_are_not_shown_as_json() {
    for (raw, want) in [
        (json!({"success": true}), "Done"),
        (json!({"success": true, "message": "Message sent"}), "Message sent"),
        (json!({"success": true, "path": "/w", "n": 2}), "n: 2\npath: /w"),
        (json!({"success": false, "reason": "busy"}), "reason: busy\nsuccess: false"),
        (json!({"files": ["a", "b"]}), "a\nb"),
        (json!({"files": []}), ""),
        (json!({"matches": ["m:1"], "notes": ["n"]}), "matches:\nm:1\nnotes:\nn"),
    ] {
        let mut shown: Vec<_> = display_text(&raw.to_string()).lines().map(str::to_string).collect();
        if raw.get("success").is_some() {
            shown.sort(); // 欄位順序依 serde_json 的設定
        }
        assert_eq!(shown.join("\n"), want, "{raw}");
    }
}

/// 標頭不超過一列，標記才能在原位更新。
#[test]
fn header_fits_in_one_row() {
    let args = json!({"command": "x".repeat(200)});
    let (name, summary) = header_text("bash", &args, 120);
    assert_eq!((name.as_str(), summary.chars().count()), ("Bash", 82));
    let wide = json!({"command": "中文".repeat(100)});
    for width in [20, 40, 80, 100] {
        for args in [&args, &wide] {
            let (name, summary) = header_text("bash", args, width);
            assert!(crate::prompt_text::columns(&format!("● {name}{summary}")) <= width, "{width}: {name}{summary}");
            assert!(summary.ends_with("…)"), "{summary}");
        }
    }
    assert_eq!(header_text("ExitWorktreeTool", &json!({}), 80), ("ExitWorktreeTool".into(), String::new()));
    let remove = json!({"action": "remove", "discard_changes": true});
    assert_eq!(header_text("ExitWorktreeTool", &remove, 80), ("ExitWorktreeTool".into(), "(remove)".into()));
}

#[cfg(unix)]
#[test]
fn paths_are_relative_only_inside_the_working_directory() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path().canonicalize().unwrap();
    let (cwd, out) = (root.join("proj"), root.join("out"));
    std::fs::create_dir_all(cwd.join("sub")).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    std::os::unix::fs::symlink(&out, cwd.join("link")).unwrap();
    std::os::unix::fs::symlink(cwd.join("sub"), cwd.join("inner")).unwrap();
    std::os::unix::fs::symlink(&cwd, root.join("alias")).unwrap();
    let shown = |raw: &str| path_from(raw, &cwd, Some(&root));
    let abs = |path: &Path| path.to_str().unwrap().to_string();
    assert_eq!(shown(&abs(&cwd.join("a.py"))), "a.py");
    assert_eq!(shown("sub/../b.py"), "b.py");
    assert_eq!(shown("inner/c.py"), "inner/c.py");
    assert_eq!(shown(&abs(&root.join("alias/a.py"))), "a.py");
    assert_eq!(shown("~/proj/a.py"), "a.py");
    assert_eq!(shown(&abs(&cwd)), ".");
    assert_eq!(shown("../out/x"), abs(&out.join("x")));
    assert_eq!(shown("link/x"), abs(&out.join("x")));
    assert_eq!(shown(&abs(&root.join("project2/x"))), abs(&root.join("project2/x")));
}

/// 執行前讀取、寫入之後才顯示：回傳結果區塊的各列。
fn change(tool: &str, before: Option<&[u8]>, args: serde_json::Value, look: Look) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("f.txt");
    if let Some(before) = before {
        std::fs::write(&path, before).unwrap();
    }
    let mut args = args;
    args["path"] = json!(path);
    let file = FilePreview::capture(tool, &args).unwrap();
    std::fs::write(&path, "已被工具改寫").unwrap();
    let shown = path.to_str().unwrap();
    file.rows(look).iter().map(|row| row.replace(shown, "F")).collect()
}

fn write(before: Option<&str>, content: &str) -> Vec<String> {
    change("write", before.map(str::as_bytes), json!({"content": content}), PLAIN)
}

fn edit(before: &str, old: &str, new: &str) -> Vec<String> {
    change("edit", Some(before.as_bytes()), json!({"old_string": old, "new_string": new}), PLAIN)
}

const WIDE: Look = Look { width: 400, ..PLAIN };

#[test]
fn new_file_shows_the_first_lines() {
    let rows = |content: &str| change("write", None, json!({"content": content}), WIDE);
    assert_eq!(rows("a\nb\n"), ["Wrote 2 lines to F", " 1 a", " 2 b"]);
    assert_eq!(rows("only"), ["Wrote 1 line to F", " 1 only"]);
    assert_eq!(rows(""), ["Wrote 0 lines to F", "(No content)"]);
    assert_eq!(rows(&numbered("l", 12)), ["Wrote 12 lines to F", "  1 l1", "  2 l2", "  3 l3", "… +9 lines"]);
}

#[test]
fn edit_shows_counts_and_context() {
    let rows = edit("a\nb\nc\nd\ne\nf\n", "b", "B\nB2");
    assert_eq!(rows, ["Added 2 lines, removed 1 line", " 1  a", " 2 -b", " 2 +B", " 3 +B2", " 4  c", " 5  d", " 6  e"]);
    assert_eq!(edit("a\nb\n", "a\n", "")[..2], ["Removed 1 line", " 1 -a"]);
    assert_eq!(edit("a\n", "a\n", "a\nb\nc\n")[0], "Added 2 lines");
    assert_eq!(edit("a", "a", "a\n")[1..], [" 1 -a", NO_NEWLINE, " 1 +a"]);
    assert_eq!(edit("a\r\nb\r\n", "b", "B"), ["Added 1 line, removed 1 line", " 1  a", " 2 -b", " 2 +B"]);
}

const NO_NEWLINE: &str = r"\ No newline at end of file";

#[test]
fn overwrite_shows_the_difference() {
    assert_eq!(write(Some("a\n"), "a\n"), ["No changes"]);
    assert_eq!(write(Some("a\nb\n"), ""), ["Removed 2 lines", " 1 -a", " 2 -b"]);
    assert_eq!(write(Some(""), "a\n"), ["Added 1 line", " 1 +a"]);
    assert_eq!(write(Some("a\r\nb\r\n"), "a\nb\n")[1], "(only line endings changed)");
    let old = numbered("l", 30);
    let rows = write(Some(&old), &old.replace("l2\n", "x\n").replace("l25\n", "y\n"));
    assert_eq!(rows[0], "Added 2 lines, removed 2 lines");
    assert_eq!(rows[6..9], ["  5  l5", "...", " 22  l22"]);
}

/// 列數上限；省略的行數加上已顯示的行數等於全部。
#[test]
fn long_diffs_are_limited() {
    let rows = write(Some(&numbered("old", 200)), &numbered("new", 200));
    assert_eq!(rows.len(), 1 + MAX_DIFF_ROWS + 1);
    assert_eq!(rows.last().unwrap(), &format!("… +{} lines", 400 - MAX_DIFF_ROWS));
}

/// 內容折行後行號欄留白，不能冒充其他列；控制字元移除。
#[test]
fn file_content_cannot_look_like_another_row() {
    let narrow = Look { width: 19, ..PLAIN };
    let rows = change("edit", Some(b"a\n"), json!({"old_string": "a", "new_string": "0123456789 9 +fake\x1b[2J"}), narrow);
    assert_eq!(rows[rows.len() - 2..], [" 1 +0123456789", "     9 +fake"].map(String::from));
}

#[test]
fn unreadable_files_only_get_a_note() {
    let rows = change("write", Some(b"\xff\xfe\xfa"), json!({"content": "a\n"}), WIDE);
    assert_eq!(rows[0], "Wrote 1 line to F");
    assert!(rows[1].starts_with("(diff not shown"), "{rows:?}");
    let big = "line\n".repeat(2_200_000);
    let rows = change("edit", Some(format!("{big}end").as_bytes()), json!({"old_string": "end", "new_string": "END"}), WIDE);
    assert_eq!(rows[0], "Updated F");
    assert!(rows[1].starts_with("(diff not shown"), "{rows:?}");
}

#[test]
fn diff_colors_follow_the_depth() {
    let rows = |depth| change("edit", Some(b"a\n"), json!({"old_string": "a", "new_string": "b"}), Look { depth, ..PLAIN });
    assert_eq!(rows(ColorDepth::TrueColor)[2], "\x1b[48;2;2;40;0m\x1b[K\x1b[38;2;120;225;120;48;2;2;40;0m 1 +\x1b[0m\x1b[38;2;255;255;255;48;2;2;40;0mb\x1b[0m");
    assert_eq!(rows(ColorDepth::Ansi16)[1..], ["\x1b[31m 1 -\x1b[0ma", "\x1b[32m 1 +\x1b[0mb"]);
    assert_eq!(rows(ColorDepth::None)[1..], [" 1 -a", " 1 +b"]);
}

/// D-090：`line_counts` 與 `summary` 共用同一段 diff 計算（不送模型）。
#[test]
fn line_counts_created_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new.txt");
    let args = json!({"path": path.to_str().unwrap(), "content": "a\nb\nc\n"});
    let fp = FilePreview::capture("write", &args).unwrap();
    assert_eq!(fp.line_counts(), Some((3, 0)));
}

#[test]
fn line_counts_overwrite_write_one_line_changed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("exist.txt");
    std::fs::write(&path, "line1\nline2\n").unwrap();
    let args = json!({"path": path.to_str().unwrap(), "content": "line1\nx\n"});
    let fp = FilePreview::capture("write", &args).unwrap();
    assert_eq!(fp.line_counts(), Some((1, 1)));
}

#[test]
fn line_counts_edit_replace_all_two_lines() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("edit.txt");
    std::fs::write(&path, "foo\nfoo\n").unwrap();
    let args = json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar", "replace_all": true});
    let fp = FilePreview::capture("edit", &args).unwrap();
    assert_eq!(fp.line_counts(), Some((2, 2)));
}

#[test]
fn line_counts_overwrite_non_utf8_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad.txt");
    std::fs::write(&path, b"\xff\xfe\xfa").unwrap();
    let args = json!({"path": path.to_str().unwrap(), "content": "a\n"});
    let fp = FilePreview::capture("write", &args).unwrap();
    assert_eq!(fp.line_counts(), None);
}
