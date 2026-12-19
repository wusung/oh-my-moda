use super::*;
use std::path::PathBuf;

fn block_lang(item: &CopyItem) -> Option<&str> {
    match item {
        CopyItem::Block { lang, .. } => lang.as_deref(),
        CopyItem::Full => None,
    }
}

fn block_content(item: &CopyItem) -> &str {
    match item {
        CopyItem::Block { content, .. } => content,
        CopyItem::Full => "",
    }
}

#[test]
fn test_extract_items_code_blocks() {
    let text = "intro\n```python\nprint('hello')\n```\nmore\n```bash\necho hi\n```\noutro";
    let items = extract_items(text);
    assert_eq!(items.len(), 2);
    assert_eq!(block_lang(&items[0]), Some("python"));
    assert_eq!(block_content(&items[0]), "print('hello')");
    assert_eq!(block_lang(&items[1]), Some("bash"));
    assert_eq!(block_content(&items[1]), "echo hi");
    // 區塊內容不含外層圍欄行
    assert!(!block_content(&items[0]).contains("```"));
}

#[test]
fn test_extract_items_no_blocks() {
    assert!(extract_items("plain text").is_empty());
    assert!(extract_items("").is_empty());
    assert!(extract_items("no fences here\njust text").is_empty());
}

#[test]
fn test_extract_items_blockquote_fallback() {
    let text = "intro\n> quoted line 1\n> quoted line 2\noutro";
    let items = extract_items(text);
    assert_eq!(items.len(), 1);
    assert_eq!(block_content(&items[0]), "quoted line 1\nquoted line 2");
    assert!(block_lang(&items[0]).is_none());
}

#[test]
fn test_assistant_texts_filters_only_assistant() {
    let entries = vec![
        HistoryEntry::User { text: "u1".into() },
        HistoryEntry::Assistant { text: "a1".into(), tool_calls: vec![] },
        HistoryEntry::ToolResult {
            tool_call_id: "t".into(),
            content: "r".into(),
        },
        HistoryEntry::Assistant { text: "a2".into(), tool_calls: vec![] },
    ];
    let got = assistant_texts(&entries);
    assert_eq!(got, vec!["a1", "a2"]);
}

#[test]
fn test_parse_copy_n() {
    assert_eq!(parse_copy_n(&[]), Ok(1));
    assert_eq!(parse_copy_n(&["/copy"]), Ok(1));
    assert_eq!(parse_copy_n(&["/copy", "2"]), Ok(2));
    assert!(parse_copy_n(&["/copy", "0"]).is_err());
    assert!(parse_copy_n(&["/copy", "abc"]).is_err());
    assert!(parse_copy_n(&["/copy", "-1"]).is_err());
}

#[test]
fn test_default_copy_path_unique() {
    let p1 = default_copy_path(1);
    let s1 = p1.to_string_lossy().to_string();
    // 不存在時為純名；存在時附上時間戳，避免覆蓋
    assert!(s1 == "ommd-copy-1.md" || s1.starts_with("ommd-copy-1-"));
    assert!(s1.ends_with(".md"));
    // 檔案存在時下一次應產生不同路徑
    std::fs::File::create(&p1).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(1));
    let p2 = default_copy_path(1);
    let s2 = p2.to_string_lossy().to_string();
    assert_ne!(s2, s1);
    assert!(s2.starts_with("ommd-copy-1-"));
    let _ = std::fs::remove_file(&p1);
    let _ = std::fs::remove_file(&p2);
}

#[test]
fn test_run_clipboard_missing_tool() {
    assert!(run_clipboard("no-such-ommd-clipboard-tool", &[], "text").is_err());
}

fn xclip_available() -> bool {
    Command::new("xclip").arg("-version").output().is_ok()
}

#[test]
fn test_write_to_clipboard_round_trip() {
    if !xclip_available() {
        eprintln!("skip: xclip not installed");
        return;
    }
    let text = "print('hello')\n```\n";
    match write_to_clipboard(text) {
        Ok(_tool) => {
            let out = Command::new("xclip")
                .arg("-o")
                .arg("-selection")
                .arg("clipboard")
                .output()
                .expect("xclip -o 執行失敗");
            assert_eq!(String::from_utf8_lossy(&out.stdout), text);
        }
        Err(_why) => {
            // headless/SSH 環境：xclip 已安裝但無 X 顯示器，剪貼簿寫入會失敗，此時 skip
            eprintln!("skip: clipboard write unavailable (headless)");
        }
    }
}

#[test]
fn test_copy_content_clipboard_success() {
    if !xclip_available() {
        eprintln!("skip: xclip not installed");
        return;
    }
    let res = copy_content("clipboard content".to_string(), 1).unwrap().unwrap();
    assert!(res.contains("剪貼簿"));
    assert!(res.contains("xclip"));
}
