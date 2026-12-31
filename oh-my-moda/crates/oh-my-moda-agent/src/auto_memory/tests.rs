use super::*;
use std::fs;

const KEEP: &str = "Keep index entries to one line under ~200 chars; move detail into topic files.";

fn shown(content: &str) -> String {
    render(Path::new("/abs/MEMORY.md"), content, content.len() as u64)
}

/// `rows` 是 `> ` 之後的文字。
fn expected(rows: &[String]) -> String {
    let rows: Vec<String> = rows.iter().map(|row| format!("> {row}")).collect();
    format!(
        "Auto-memory is shown below.\n\nContents of /abs/MEMORY.md (user's auto-memory, persists across conversations):\n\n\
         Each line's leading \"> \" was added here: leave it out of edits to the file.\n\n{}",
        rows.join("\n")
    )
}

fn with_warning(rows: &[String], warning: &str) -> String {
    expected(&[rows, &[String::new(), format!("WARNING: {warning} {KEEP}")]].concat())
}

fn strings(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|r| r.to_string()).collect()
}

fn load_from(path: &Path) -> (Option<String>, Vec<String>) {
    let mut warnings = Vec::new();
    (load_file(path.to_path_buf(), &mut warnings).map(|l| l.text), warnings)
}

#[test]
fn every_line_is_quoted() {
    let rows = strings(&["- [甲](a.md) — 說明甲", "", "- [乙](b.md) — 說明乙"]);
    assert_eq!(shown("- [甲](a.md) — 說明甲\n\n- [乙](b.md) — 說明乙\n"), expected(&rows));
    assert_eq!(shown("- [甲](a.md) — 說明甲\r\n\r\n- [乙](b.md) — 說明乙"), expected(&rows));
}

#[test]
fn only_the_first_200_lines_are_kept() {
    let lines: Vec<String> = (1..=250).map(|i| format!("- L{i:04}")).collect();
    assert_eq!(
        shown(&(lines.join("\n") + "\n")),
        with_warning(
            &lines[..200],
            "MEMORY.md is 250 lines (limit: 200). Only part of it was loaded: 50 of 250 lines were cut off, starting at line 201 (\"- L0201\")."
        )
    );
    assert_eq!(shown(&(lines[..200].join("\n") + "\n")), expected(&lines[..200]));
}

#[test]
fn only_whole_lines_within_25000_characters_are_kept() {
    let lines: Vec<String> = (1..=99).map(|i| format!("- K{i:04} {}", "x".repeat(392))).collect();
    let warning = format!(
        "MEMORY.md is 38.8KB (limit: 24.4KB) — index entries are too long. Only part of it was loaded: 37 of 99 lines were cut off, starting at line 63 (\"- K0063 {}…\").",
        "x".repeat(52)
    );
    assert_eq!(shown(&(lines.join("\n") + "\n")), with_warning(&lines[..62], &warning));
}

/// 兩行共 25,000 個字元（含中間的換行）時不截斷，多一個字元就截掉第二行。中文以字元計算。
#[test]
fn the_character_limit_is_exact() {
    let rows = |second: usize| vec!["字".repeat(12_000), "x".repeat(second)];
    assert_eq!(shown(&rows(12_999).join("\n")), expected(&rows(12_999)));
    let over = shown(&rows(13_000).join("\n"));
    let warning = format!(
        "MEMORY.md is 47.9KB (limit: 24.4KB) — index entries are too long. Only part of it was loaded: 1 of 2 lines were cut off, starting at line 2 (\"{}…\").",
        "x".repeat(60)
    );
    assert_eq!(over, with_warning(&rows(0)[..1], &warning));
}

#[test]
fn a_first_line_over_the_limit_is_cut_in_the_middle() {
    let first = ["z".repeat(MAX_CHARS)];
    assert_eq!(
        shown(&("z".repeat(30_000) + "\n")),
        with_warning(
            &first,
            "MEMORY.md is 29.3KB (limit: 24.4KB) — index entries are too long. Only part of it was loaded: everything after the first 25000 characters of line 1 was cut off."
        )
    );
    assert_eq!(shown(&first[0]), expected(&first));
}

#[test]
fn over_both_limits_reports_the_characters() {
    let lines: Vec<String> = (1..=250).map(|i| format!("{i:0200}")).collect();
    let text = shown(&lines.join("\n"));
    assert!(text.contains("KB (limit: 24.4KB)") && text.contains("126 of 250 lines were cut off, starting at line 125"), "{text}");
}

#[test]
fn missing_blank_or_special_files_are_skipped_silently() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("MEMORY.md");
    assert_eq!(load_from(&path), (None, vec![]));
    fs::write(&path, " \n\n").unwrap();
    assert_eq!(load_from(&path), (None, vec![]));
    assert_eq!(load_from(dir.path()), (None, vec![]));
    fs::write(&path, "- a\n").unwrap();
    assert!(load_from(&path).0.unwrap().ends_with("\n\n> - a"));
}

#[test]
fn invalid_utf8_is_reported_without_the_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("MEMORY.md");
    fs::write(&path, b"secret\x80").unwrap();
    assert_eq!(load_from(&path), (None, vec![format!("ommd: warning: cannot read {}: not valid UTF-8", path.display())]));
}

/// 1 MiB 的讀取上限落在字元中間時，捨棄那個字元；警告仍寫實際的檔案大小。
#[test]
fn huge_files_are_read_partially() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("MEMORY.md");
    fs::write(&path, "- 甲\n".repeat(400_000)).unwrap();
    let (text, warnings) = load_from(&path);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(text.unwrap().contains(" lines (limit: 200)."));
    fs::write(&path, "字".repeat(700_000)).unwrap();
    let (text, warnings) = load_from(&path);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(text.unwrap().contains("MEMORY.md is 2050.8KB (limit: 24.4KB)"));
}
