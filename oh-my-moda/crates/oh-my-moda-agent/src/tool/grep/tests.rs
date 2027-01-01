use super::escape_literal_braces;
use super::GrepTool;
use crate::tool::Tool;
use serde_json::{json, Value};
use std::fs;
use tempfile::tempdir;

fn matches_of(value: &Value) -> Vec<String> {
    value
        .get("matches")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn escape_literal_braces_unescaped_brace_becomes_literal() {
    assert_eq!(escape_literal_braces("Ultrareview {"), r#"Ultrareview \{"#);
}

#[test]
fn escape_literal_braces_stray_closing_brace_escaped() {
    assert_eq!(escape_literal_braces("end}"), r#"end\}"#);
}

#[test]
fn escape_literal_braces_valid_counted_repetition_unchanged() {
    assert_eq!(escape_literal_braces("a{3}"), "a{3}");
    assert_eq!(escape_literal_braces("a{3,}"), "a{3,}");
    assert_eq!(escape_literal_braces("a{3,5}"), "a{3,5}");
}

#[test]
fn escape_literal_braces_invalid_brace_construct_escaped() {
    assert_eq!(escape_literal_braces("a{3"), r#"a\{3"#);
    assert_eq!(escape_literal_braces("{3, 5}"), r#"\{3, 5\}"#);
    assert_eq!(escape_literal_braces(""), "");
    assert_eq!(escape_literal_braces("no braces"), "no braces");
}

#[test]
fn escape_literal_braces_escaped_pattern_compiles_as_regex() {
    use regex::Regex;

    let escaped = escape_literal_braces("Ultrareview {");
    assert!(Regex::new(&escaped).is_ok(), "逃逸後的 pattern 必須可編譯：{escaped}");
    let re = Regex::new(&escaped).unwrap();
    assert!(re.is_match("Ultrareview {"));
    assert!(!re.is_match("Ultrareview"));
}

#[tokio::test]
async fn grep_matches_multiple_lines_in_text_file() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("a.txt");
    fs::write(&file, "hello world\nfoo bar\nhello again\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "hello", "path": file.to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 2);
    assert!(matches[0].contains("hello world"));
    assert!(matches[1].contains("hello again"));
}

#[tokio::test]
async fn grep_skips_binary_file_without_error() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("bin.dat");
    // 無效 UTF-8 與 NUL 位元組的二進位檔案
    fs::write(&file, b"\x00\x01\x02\xff\xfe valid text \x00more\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "text", "path": file.to_str().unwrap() });
    // 先前會以 "stream did not contain valid UTF-8" 失敗，現在應回傳空比對且不出錯
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert!(matches.is_empty(), "binary file should be skipped, got {:?}", matches);
}

#[tokio::test]
async fn grep_directory_skips_binary_files_and_searches_text_files() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("text.txt"), "target line\nother line\n").unwrap();
    fs::write(dir.path().join("bin.dat"), b"\x00\x01\xff\xfe\n").unwrap();
    fs::create_dir_all(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("sub/deep.txt"), "deep target\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "target", "path": dir.path().to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 2);
    assert!(matches.iter().any(|m| m.contains("text.txt") && m.contains("target line")));
    assert!(matches.iter().any(|m| m.contains("sub/deep.txt") && m.contains("deep target")));
}

#[tokio::test]
async fn grep_missing_path_returns_error() {
    let tool = GrepTool::new();
    let args = json!({ "pattern": "x", "path": "/tmp/ommd-grep-nonexistent-path" });
    let result = tool.invoke(args).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn grep_brace_pattern_still_works() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("braces.txt");
    fs::write(&file, "Ultrareview {foo}\nUltrareview {1,2}\nplain line\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "Ultrareview {", "path": file.to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 2);
}

// ---- OMMD-UTF8-ERROR Redo：lossy 比對非 UTF-8 文字、只略過含 NUL 的二進位檔 ----

#[tokio::test]
async fn grep_latin1_single_file_matches_lossily() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("latin1.txt");
    fs::write(&file, b"caf\xe9 NEEDLE_LATIN1\nplain\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "NEEDLE", "path": file.to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 1, "{matches:?}");
    assert!(matches[0].ends_with(":1:caf\u{FFFD} NEEDLE_LATIN1"), "{matches:?}");
    assert!(result.get("errors").is_none());
}

#[tokio::test]
async fn grep_directory_with_non_utf8_files_matches_text_and_skips_binary() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("good.txt"), "hello NEEDLE_OK\n").unwrap();
    fs::write(dir.path().join("latin1.txt"), b"caf\xe9 NEEDLE_LATIN1\n").unwrap();
    fs::write(dir.path().join("bin.dat"), b"NEEDLE_BIN\n\xff\xfe\x00bin\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "NEEDLE", "path": dir.path().to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 2, "{matches:?}");
    assert!(matches.iter().any(|m| m.contains("good.txt") && m.contains("NEEDLE_OK")));
    assert!(matches.iter().any(|m| m.contains("latin1.txt") && m.contains("NEEDLE_LATIN1")));
    assert!(!matches.iter().any(|m| m.contains("NEEDLE_BIN")), "binary must be skipped: {matches:?}");
    assert!(result.get("errors").is_none(), "{result}");
}

#[tokio::test]
async fn grep_explicit_binary_file_reports_note() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("bin.dat");
    fs::write(&file, b"NEEDLE\n\x00rest\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "NEEDLE", "path": file.to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();

    assert!(matches_of(&result).is_empty());
    let notes = result.get("notes").and_then(|v| v.as_array()).expect("notes");
    assert!(notes[0].as_str().unwrap().contains("binary file skipped"), "{notes:?}");
}

#[cfg(unix)]
#[tokio::test]
async fn grep_directory_unreadable_file_reported_not_fatal() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().unwrap();
    fs::write(dir.path().join("good.txt"), "hello NEEDLE_OK\n").unwrap();
    let locked = dir.path().join("locked.txt");
    fs::write(&locked, "NEEDLE_LOCKED\n").unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&locked).is_ok() {
        return; // 以 root 執行時權限無效，略過
    }

    let tool = GrepTool::new();
    let args = json!({ "pattern": "NEEDLE", "path": dir.path().to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o644)).unwrap();

    let matches = matches_of(&result);
    assert_eq!(matches.len(), 1, "{matches:?}");
    assert!(matches[0].contains("NEEDLE_OK"));
    let errors = result.get("errors").and_then(|v| v.as_array()).expect("errors");
    assert!(errors[0].as_str().unwrap().contains("locked.txt"), "{errors:?}");
}

#[tokio::test]
async fn grep_head_limit_limits_results_with_line_numbers() {
    // AC-250-06-01：head_limit 最多回傳指定筆數，且每筆含行號。
    let dir = tempdir().unwrap();
    for i in 0..50u64 {
        fs::write(dir.path().join(format!("{i:03}.txt")), format!("line {i}\nneedle\nother\n")).unwrap();
    }

    let tool = GrepTool::new();
    let result = tool
        .invoke(json!({
            "pattern": "needle",
            "path": dir.path().to_str().unwrap(),
            "head_limit": 10,
        }))
        .await
        .unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 10, "head_limit=10 應最多回傳 10 筆，得 {matches:?}");
    // 每筆都含行號（格式：path:line:content）
    for m in &matches {
        assert!(
            m.split(':').nth(1).and_then(|s| s.parse::<usize>().ok()).is_some(),
            "每筆比對應含行號：{m}"
        );
    }
    // 截斷提示應出現
    let notes = result.get("notes").and_then(|v| v.as_array()).expect("notes");
    assert!(notes[0].as_str().unwrap().contains("pagination = limit: 10"), "{notes:?}");
}

#[tokio::test]
async fn grep_case_insensitive_matches() {
    // AC-250-06-02：-i / case_insensitive 模式不區分大小寫比對。
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "Hello WORLD\nhello world\nHELLO world\nnope\n").unwrap();

    let tool = GrepTool::new();

    // 不開啟 case_insensitive：只匹配 exact "Hello"
    let result = tool
        .invoke(json!({
            "pattern": "Hello",
            "path": dir.path().to_str().unwrap(),
        }))
        .await
        .unwrap();
    let matches = matches_of(&result);
    assert_eq!(matches.len(), 1, "不區分大小寫關閉時只應匹配 1 筆，得 {matches:?}");
    assert!(matches[0].contains("Hello WORLD"));

    // 開啟 case_insensitive：匹配所有大小寫變體
    let result = tool
        .invoke(json!({
            "pattern": "hello",
            "path": dir.path().to_str().unwrap(),
            "case_insensitive": true,
        }))
        .await
        .unwrap();
    let matches = matches_of(&result);
    assert_eq!(matches.len(), 3, "case_insensitive 開啟時應匹配 3 筆，得 {matches:?}");
}

#[tokio::test]
async fn grep_head_limit_zero_means_no_limit() {
    // head_limit＝0 表示不限制，回傳所有比對。
    let dir = tempdir().unwrap();
    for i in 0..300u64 {
        fs::write(dir.path().join(format!("{i:03}.txt")), format!("line {i}\nneedle\n")).unwrap();
    }

    let tool = GrepTool::new();
    let result = tool
        .invoke(json!({
            "pattern": "needle",
            "path": dir.path().to_str().unwrap(),
            "head_limit": 0,
        }))
        .await
        .unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 300, "head_limit=0 應回傳全部 300 筆，得 {matches:?}");
    assert!(result.get("notes").is_none(), "不截斷時不應有 pagination notes");
}

#[tokio::test]
async fn grep_default_head_limit_is_250() {
    // 預設 head_limit＝250：300 筆比對時只回傳前 250。
    let dir = tempdir().unwrap();
    for i in 0..300u64 {
        fs::write(dir.path().join(format!("{i:03}.txt")), format!("line {i}\nneedle\n")).unwrap();
    }

    let tool = GrepTool::new();
    let result = tool
        .invoke(json!({
            "pattern": "needle",
            "path": dir.path().to_str().unwrap(),
        }))
        .await
        .unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 250, "預設 head_limit=250 應回傳 250 筆，得 {matches:?}");
    let notes = result.get("notes").and_then(|v| v.as_array()).expect("notes");
    assert!(notes[0].as_str().unwrap().contains("pagination = limit: 250"), "{notes:?}");
}
