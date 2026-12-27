//! SA-313：Read 分頁、行號與輸出上限（REQ-250 FR-250-01-01～03、REQ-294 FR-294-06）。
//! 全部經由 `ReadTool::invoke`，也就是互動、`-p`、subagent 共用的入口。

use oh_my_moda_agent::history::estimate_tokens;
use oh_my_moda_agent::tool::{ReadTool, Tool};
use serde_json::{json, Value};
use tempfile::TempDir;
use crate::tool;

const MAX_TOKENS: u64 = 25_000;

struct Fixture {
    _dir: TempDir,
    path: String,
}

fn fixture(content: impl AsRef<[u8]>) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f.txt");
    std::fs::write(&path, content).unwrap();
    Fixture { path: path.to_str().unwrap().to_string(), _dir: dir }
}

async fn read(f: &Fixture, extra: Value) -> Result<Value, String> {
    let mut args = json!({ "path": f.path });
    args.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    ReadTool::new().invoke(args).await.map_err(|e| format!("{e:#}"))
}

fn content(v: &Value) -> &str {
    v["content"].as_str().expect("content string")
}

/// 拆成（行號, 內容）。
fn numbered(text: &str) -> Vec<(u64, String)> {
    text.split('\n')
        .map(|l| {
            let (n, body) = l.split_once('\t').unwrap_or_else(|| panic!("缺少行號：{l:?}"));
            (n.parse().unwrap(), body.to_string())
        })
        .collect()
}

/// 取提示中 `key=<數字>` 的數字。
fn hint(text: &str, key: &str) -> Option<u64> {
    let rest = &text[text.find(&format!("{key}="))? + key.len() + 1..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn lines_file(count: usize, width: usize) -> (String, Vec<String>) {
    let lines: Vec<String> = (1..=count).map(|i| format!("{i:06}-{}", "x".repeat(width))).collect();
    (lines.join("\n") + "\n", lines)
}

#[tokio::test]
async fn ac_250_01_01_offset_and_limit_return_numbered_lines() {
    let (text, lines) = lines_file(30, 3);
    let f = fixture(text);
    let v = read(&f, json!({"offset": 5, "limit": 10})).await.unwrap();
    let got = numbered(content(&v));
    let want: Vec<(u64, String)> = (5..=14).map(|n| (n as u64, lines[n - 1].clone())).collect();
    assert_eq!(got, want);
}

#[tokio::test]
async fn offset_defaults_to_one_and_zero_means_one() {
    let f = fixture("a\nb\nc\n");
    for args in [json!({}), json!({"offset": 0}), json!({"offset": 1}), json!({"offset": null, "limit": null})] {
        assert_eq!(content(&read(&f, args).await.unwrap()), "1\ta\n2\tb\n3\tc");
    }
    assert_eq!(content(&read(&f, json!({"limit": 2})).await.unwrap()), "1\ta\n2\tb");
    assert_eq!(content(&read(&f, json!({"offset": 3})).await.unwrap()), "3\tc");
}

#[tokio::test]
async fn invalid_offset_and_limit_are_errors() {
    let f = fixture("a\nb\n");
    for bad in [json!(-1), json!(1.5), json!("2")] {
        let err = read(&f, json!({ "offset": bad })).await.unwrap_err();
        assert!(err.contains("offset"), "{err}");
    }
    for bad in [json!(0), json!(-1), json!(1.5), json!("2")] {
        let err = read(&f, json!({ "limit": bad })).await.unwrap_err();
        assert!(err.contains("limit"), "{err}");
    }
}

#[tokio::test]
async fn ac_250_01_02_missing_file_and_directory_are_errors() {
    let f = fixture("a\n");
    let gone = Fixture { path: format!("{}.missing", f.path), _dir: tempfile::tempdir().unwrap() };
    assert!(read(&gone, json!({})).await.unwrap_err().contains("does not exist"));
    let dir = Fixture { path: f._dir.path().to_str().unwrap().to_string(), _dir: tempfile::tempdir().unwrap() };
    assert!(read(&dir, json!({})).await.unwrap_err().contains("directory"));
}

#[tokio::test]
async fn empty_file_and_offset_past_end_report_total_lines() {
    let empty = fixture("");
    for args in [json!({}), json!({"offset": 1, "limit": 5})] {
        let v = read(&empty, args).await.unwrap();
        assert!(content(&v).contains("0 lines"), "{v}");
    }
    let f = fixture("a\nb\nc");
    let v = read(&f, json!({"offset": 4})).await.unwrap();
    assert!(content(&v).contains("3 lines"), "{v}");
}

#[tokio::test]
async fn ac_294_08_first_page_then_follow_hints_to_the_end() {
    let (text, lines) = lines_file(2_500, 73); // 約 200 KB
    assert!(text.len() > 200_000 && text.len() < 256 * 1024);
    let f = fixture(text);
    let first = read(&f, json!({})).await.unwrap();
    let notice = first["notice"].as_str().expect("PARTIAL 提示");
    assert!(notice.contains("PARTIAL view"), "{notice}");
    assert!(notice.contains("2500"), "須含總行數：{notice}");
    assert!(estimate_tokens(content(&first)) <= MAX_TOKENS);

    let mut got = numbered(content(&first));
    assert!(notice.contains(&got.len().to_string()), "須含已回傳行數：{notice}");
    assert_eq!(hint(notice, "offset"), Some(got.len() as u64 + 1));
    let (mut offset, mut limit) = (hint(notice, "offset").unwrap(), hint(notice, "limit").unwrap());
    let mut pages = 1;
    while got.len() < lines.len() {
        match read(&f, json!({"offset": offset, "limit": limit})).await {
            Ok(v) => {
                got.extend(numbered(content(&v)));
                offset = got.len() as u64 + 1;
                pages += 1;
            }
            // 後面的行較長時，錯誤訊息會給放得下的 limit。
            Err(e) => limit = hint(&e, "limit").expect("錯誤須附可用的 limit"),
        }
    }
    assert!(pages >= 2);
    let want: Vec<(u64, String)> = lines.iter().enumerate().map(|(i, l)| (i as u64 + 1, l.clone())).collect();
    assert_eq!(got, want, "內容不漏、不重複");
}

#[tokio::test]
async fn small_file_has_no_partial_notice() {
    let v = read(&fixture("a\nb\n"), json!({})).await.unwrap();
    assert!(v.get("notice").is_none(), "{v}");
}

#[tokio::test]
async fn file_over_256_kb_needs_a_range() {
    let (text, lines) = lines_file(3_800, 73);
    assert!(text.len() > 300_000);
    let f = fixture(text);
    let err = read(&f, json!({})).await.unwrap_err();
    for word in ["256 KB", "offset", "limit", "grep"] {
        assert!(err.contains(word), "缺 {word}：{err}");
    }
    let v = read(&f, json!({"offset": 3_800, "limit": 1})).await.unwrap();
    assert_eq!(content(&v), format!("3800\t{}", lines[3_799]));
}

#[tokio::test]
async fn size_limit_boundary_is_256_kib() {
    let line = "y".repeat(1023) + "\n";
    let exact = fixture(line.repeat(256));
    assert!(read(&exact, json!({})).await.unwrap()["notice"].is_string());
    let over = fixture(line.repeat(256) + "z");
    assert!(read(&over, json!({})).await.unwrap_err().contains("256 KB"));
}

#[tokio::test]
async fn range_over_token_limit_is_an_error_with_a_usable_limit() {
    let (text, _) = lines_file(2_500, 73);
    let f = fixture(text);
    let err = read(&f, json!({"offset": 1, "limit": 2_000})).await.unwrap_err();
    assert!(err.contains("25000 tokens"), "{err}");
    let limit = hint(&err, "limit").unwrap();
    let v = read(&f, json!({"offset": 1, "limit": limit})).await.unwrap();
    assert_eq!(numbered(content(&v)).len() as u64, limit);
    assert!(read(&f, json!({"offset": 1, "limit": limit + 1})).await.is_err());
}

#[tokio::test]
async fn single_line_over_the_limit_is_an_error_not_truncated() {
    let f = fixture(format!("ok\n{}\nend\n", "z".repeat(120_000)));
    // 不給範圍：先回傳放得下的部分，提示指向過長的那一行。
    let first = read(&f, json!({})).await.unwrap();
    assert_eq!(content(&first), "1\tok");
    assert_eq!(hint(first["notice"].as_str().unwrap(), "offset"), Some(2));
    let err = read(&f, json!({"offset": 2, "limit": 1})).await.unwrap_err();
    assert!(err.contains("Line 2"), "{err}");
    assert_eq!(content(&read(&f, json!({"offset": 3})).await.unwrap()), "3\tend");

    let only = fixture("z".repeat(120_000));
    assert!(read(&only, json!({})).await.unwrap_err().contains("Line 1"));
    // 超過讀取緩衝的單行也只報錯。
    let huge = fixture(format!("{}\nend", "z".repeat(3_000_000)));
    assert!(read(&huge, json!({"offset": 1})).await.unwrap_err().contains("Line 1"));
    assert_eq!(content(&read(&huge, json!({"offset": 2})).await.unwrap()), "2\tend");
}

#[tokio::test]
async fn cjk_and_emoji_survive_paging() {
    let lines: Vec<String> = (0..1_500).map(|i| format!("{i} 中文內容🙂👨‍👩‍👧{}", "漢字".repeat(12))).collect();
    let text = lines.join("\n");
    assert!(text.len() < 256 * 1024);
    let f = fixture(&text);
    let mut got = Vec::new();
    for offset in (1..=1_500).step_by(100) {
        let v = read(&f, json!({"offset": offset, "limit": 100})).await.unwrap();
        got.extend(numbered(content(&v)).into_iter().map(|(_, l)| l));
    }
    assert_eq!(got, lines);
}

#[tokio::test]
async fn crlf_and_missing_final_newline_count_lines_correctly() {
    for text in ["a\r\nb\r\n\r\nd", "a\r\nb\r\n\r\nd\r\n", "a\nb\n\nd", "a\nb\n\nd\n"] {
        let v = read(&fixture(text), json!({})).await.unwrap();
        assert_eq!(content(&v), "1\ta\n2\tb\n3\t\n4\td", "{text:?}");
    }
}

#[tokio::test]
async fn invalid_utf8_is_an_error() {
    let f = fixture(b"ok\n\xff\xfe\n");
    assert!(read(&f, json!({})).await.unwrap_err().contains("UTF-8"));
    assert!(read(&f, json!({"offset": 2})).await.unwrap_err().contains("UTF-8"));
}

#[test]
fn description_and_schema_explain_line_numbers_and_ranges() {
    let tool = ReadTool::new();
    let d = tool.description();
    assert!(d.contains("line number") && d.contains("not part of the file") && d.contains("old_string"), "{d}");
    let schema = tool.input_schema();
    assert_eq!(schema["properties"]["offset"]["type"], "integer");
    assert_eq!(schema["properties"]["limit"]["type"], "integer");
    assert_eq!(schema["required"], json!(["path"]));
}
