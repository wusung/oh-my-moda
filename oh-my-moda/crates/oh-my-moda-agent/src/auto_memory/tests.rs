use super::*;
use std::env;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn render_of(content: &str) -> String {
    render(Path::new("/abs/MEMORY.md"), content)
}

fn expected(path: &str, lines: &[&str]) -> String {
    let mut out = String::new();
    out.push_str("Auto-memory is shown below.\n\n");
    out.push_str(&format!(
        "Contents of {path} (user's auto-memory, persists across conversations):\n\n"
    ));
    out.push_str("Each line's leading \"> \" was added here: leave it out of edits to the file.\n\n");
    for line in lines {
        out.push_str(&format!("> {line}\n"));
    }
    out
}

#[test]
fn basic_prefix_and_header() {
    assert_eq!(
        render_of("- [甲](a.md) — 說明甲\n- [乙](b.md) — 說明乙\n"),
        expected("/abs/MEMORY.md", &["- [甲](a.md) — 說明甲", "- [乙](b.md) — 說明乙"])
    );
}

#[test]
fn blank_lines_rendered_as_prefix_only() {
    assert_eq!(
        render_of("a\n\nb\n"),
        expected("/abs/MEMORY.md", &["a", "", "b"])
    );
}

#[test]
fn trailing_newline_not_an_extra_line() {
    assert_eq!(render_of("a\n"), expected("/abs/MEMORY.md", &["a"]));
    assert_eq!(render_of("a"), expected("/abs/MEMORY.md", &["a"]));
}

#[test]
fn exactly_200_lines_not_truncated() {
    let lines: Vec<String> = (1..=200).map(|i| format!("- L{i}")).collect();
    let content = lines.join("\n") + "\n";
    let out = render_of(&content);
    assert!(!out.contains("WARNING"));
    assert!(out.contains("> - L200\n"));
    assert!(!out.contains("> - L201"));
}

#[test]
fn line_limit_warning() {
    let lines: Vec<String> = (1..=250).map(|i| format!("- L{i:04}")).collect();
    let content = lines.join("\n") + "\n";
    let out = render_of(&content);
    assert!(out.contains("> WARNING: MEMORY.md is 250 lines (limit: 200)."));
    assert!(out.contains(
        "Only part of it was loaded: 50 of 250 lines were cut off, starting at line 201 (\"- L0201\")."
    ));
    assert!(out.contains("> - L0200\n"));
    assert!(!out.contains("> - L0201"));
}

#[test]
fn exactly_25000_chars_not_truncated() {
    // 每列內容 248 字元，加上 "> " 共 250 字元；100 列剛好 25,000。
    let line = "x".repeat(248);
    let content = std::iter::repeat(line).take(100).collect::<Vec<_>>().join("\n") + "\n";
    let out = render_of(&content);
    assert!(!out.contains("WARNING"));
    assert_eq!(out.matches("> ").count(), 100);
}

#[test]
fn char_limit_warning() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("MEMORY.md");
    // 每列 400 字元，99 列，總計 39,699 位元組 = 38.8KB。
    let lines: Vec<String> = (1..=99)
        .map(|i| format!("- K{i:04} {}", "x".repeat(392)))
        .collect();
    let content = lines.join("\n") + "\n";
    fs::write(&path, &content).unwrap();
    let out = render(&path, &content);
    assert!(out.contains("> WARNING: MEMORY.md is 38.8KB (limit: 24.4KB) — index entries are too long."));
    assert!(out.contains(
        "Only part of it was loaded: 37 of 99 lines were cut off, starting at line 63 (\"- K0063"
    ));
    assert!(out.contains("> - K0062"));
    assert!(!out.contains("> - K0063"));
}

#[test]
fn chinese_counted_as_characters() {
    // 每列 200 個中文字（600 位元組），rendered 202 字元；123 列 = 24,846，第 124 列 = 25,048。
    let line = "字".repeat(200);
    let content = std::iter::repeat(line).take(200).collect::<Vec<_>>().join("\n") + "\n";
    let out = render_of(&content);
    assert_eq!(out.matches("> 字").count(), 123);
    assert!(out.contains("WARNING"));
}

#[test]
fn first_line_cut_warning() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("MEMORY.md");
    let content = "z".repeat(30000) + "\n";  // 30,001 位元組 = 29.3KB
    fs::write(&path, &content).unwrap();
    let out = render(&path, &content);
    assert!(out.contains("> WARNING: MEMORY.md is 29.3KB (limit: 24.4KB) — index entries are too long."));
    assert!(out.contains(
        "everything after the first 25000 characters of line 1 was cut off"
    ));
}

fn setup_memory(content: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let mem_dir = dir.path().join("memory");
    fs::create_dir_all(&mem_dir).unwrap();
    fs::write(mem_dir.join("MEMORY.md"), content).unwrap();
    unsafe { env::set_var("OMMD_MEMORY_DIR", &mem_dir) };
    (dir, mem_dir)
}

#[test]
fn load_renders_content() {
    let (_dir, mem_dir) = setup_memory("- [甲](a.md) — 說明甲\n");
    let mut warnings = Vec::new();
    let loaded = load(Path::new("/any/cwd"), Some(Path::new("/home/user")), &mut warnings);
    let loaded = loaded.expect("應載入 MEMORY.md");
    assert_eq!(loaded.path, mem_dir.join("MEMORY.md"));
    assert!(loaded.text.contains("> - [甲](a.md) — 說明甲"));
    assert!(warnings.is_empty());
}

#[test]
fn missing_file_load_none() {
    let mut warnings = Vec::new();
    let loaded = load(Path::new("/any/cwd"), Some(Path::new("/home/user")), &mut warnings);
    assert!(loaded.is_none());
    assert!(warnings.is_empty());
}

#[test]
fn empty_file_load_none() {
    let (_dir, _mem_dir) = setup_memory("");
    let mut warnings = Vec::new();
    let loaded = load(Path::new("/any/cwd"), Some(Path::new("/home/user")), &mut warnings);
    assert!(loaded.is_none());
    assert!(warnings.is_empty());
}

#[test]
fn non_utf8_load_none_with_warning() {
    let dir = TempDir::new().unwrap();
    let mem_dir = dir.path().join("memory");
    fs::create_dir_all(&mem_dir).unwrap();
    fs::write(mem_dir.join("MEMORY.md"), b"fo\x80\x81").unwrap();
    unsafe { env::set_var("OMMD_MEMORY_DIR", &mem_dir) };
    let mut warnings = Vec::new();
    let loaded = load(Path::new("/any/cwd"), Some(Path::new("/home/user")), &mut warnings);
    assert!(loaded.is_none());
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("MEMORY.md"));
    assert!(!warnings[0].contains("fo"));
}
