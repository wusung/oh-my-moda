use super::picker::{parse_choice, PickerAction};
use super::*;
use std::cell::RefCell;
use std::io::Cursor;

const TWO_BLOCKS: &str = "說明\n```python\nprint('hello')\n```\n中段\n```bash\necho hi\n```\n結尾";

fn block_content(item: &CopyItem) -> &str {
    item.text("")
}

/// 以記憶體 stdin／stdout 與假剪貼簿執行 `/copy` 流程；回傳（結果訊息, 畫面輸出, 剪貼簿內容）。
fn run_with(text: &str, n: usize, stdin: &str, clip_ok: bool, cwd: &Path) -> (String, String, Option<String>) {
    let copied: RefCell<Option<String>> = RefCell::new(None);
    let clip = |s: &str| -> Result<String, String> {
        if clip_ok {
            *copied.borrow_mut() = Some(s.to_string());
            Ok("fake-clip".to_string())
        } else {
            Err("無剪貼簿（測試）".to_string())
        }
    };
    let mut input = Cursor::new(stdin.as_bytes().to_vec());
    let mut out: Vec<u8> = Vec::new();
    let mut io = CopyIo { input: &mut input, out: &mut out, clipboard: &clip, cwd: cwd.to_path_buf() };
    let msg = run_copy(text, n, &mut io).unwrap();
    (msg, String::from_utf8(out).unwrap(), copied.into_inner())
}

#[test]
fn extract_items_code_blocks_without_outer_fence() {
    let items = extract_items(TWO_BLOCKS);
    assert_eq!(items.len(), 2);
    assert!(matches!(&items[0], CopyItem::Block { lang: Some(l), quote: false, .. } if l == "python"));
    assert_eq!(block_content(&items[0]), "print('hello')");
    assert_eq!(block_content(&items[1]), "echo hi");
    assert!(!block_content(&items[0]).contains("```"));
}

#[test]
fn extract_items_none_for_plain_text() {
    assert!(extract_items("plain text").is_empty());
    assert!(extract_items("").is_empty());
    assert!(extract_items("a `inline` b\n``not a fence``").is_empty());
}

#[test]
fn extract_items_quotes_and_fences_in_document_order() {
    let text = "> q1\n> q2\n\n~~~\nraw\n~~~\n>q3\n```md\n> not a quote\n````\n";
    let items = extract_items(text);
    assert_eq!(items.len(), 4);
    assert!(matches!(&items[0], CopyItem::Block { quote: true, .. }));
    assert_eq!(block_content(&items[0]), "q1\nq2");
    assert_eq!(block_content(&items[1]), "raw");
    assert_eq!(block_content(&items[2]), "q3");
    assert_eq!(block_content(&items[3]), "> not a quote");
}

#[test]
fn extract_items_unclosed_fence_runs_to_end() {
    let items = extract_items("```rust\nfn main() {}\n");
    assert_eq!(items.len(), 1);
    assert_eq!(block_content(&items[0]), "fn main() {}");
}

#[test]
fn assistant_texts_counts_only_assistant_messages() {
    let entries = vec![
        HistoryEntry::User { text: "u1".into() },
        HistoryEntry::Assistant { thinking: Vec::new(), text: "a1".into(), usage: None, tool_calls: vec![] },
        HistoryEntry::ToolResult { tool_call_id: "t".into(), content: "r".into(), is_error: false },
        HistoryEntry::Assistant { thinking: Vec::new(), text: "".into(), usage: None, tool_calls: vec![] },
        HistoryEntry::Assistant { thinking: Vec::new(), text: "a2".into(), usage: None, tool_calls: vec![] },
    ];
    assert_eq!(assistant_texts(&entries), vec!["a1", "a2"]);
}

#[test]
fn parse_copy_n_validates() {
    assert_eq!(parse_copy_n(&["/copy"]), Ok(1));
    assert_eq!(parse_copy_n(&["/copy", "2"]), Ok(2));
    assert!(parse_copy_n(&["/copy", "0"]).is_err());
    assert!(parse_copy_n(&["/copy", "abc"]).is_err());
    assert!(parse_copy_n(&["/copy", "-1"]).is_err());
}

#[test]
fn select_response_nth_latest_and_out_of_range() {
    let r = vec!["old".to_string(), "mid".to_string(), "new".to_string()];
    assert_eq!(select_response(&r, 1), Ok("new"));
    assert_eq!(select_response(&r, 2), Ok("mid"));
    let err = select_response(&r, 99).unwrap_err();
    assert!(err.contains("只有 3 則") && err.contains("剪貼簿未變更"), "{err}");
    assert!(select_response(&[], 1).is_err());
}

#[test]
fn ac_095_01_copies_raw_markdown_without_picker() {
    let dir = tempfile::tempdir().unwrap();
    let text = "**粗體** 與 `code`\n\n- 清單";
    let (msg, screen, clip) = run_with(text, 1, "", true, dir.path());
    assert_eq!(clip.as_deref(), Some(text));
    assert!(msg.contains("剪貼簿") && msg.contains("fake-clip"), "{msg}");
    assert!(!screen.contains("請選擇"));
}

#[test]
fn ac_095_03_picker_lists_blocks_and_full() {
    let dir = tempfile::tempdir().unwrap();
    let (_, screen, clip) = run_with(TWO_BLOCKS, 1, "1\n", true, dir.path());
    assert!(screen.contains("[1] 區塊 1（python）"), "{screen}");
    assert!(screen.contains("[2] 區塊 2（bash）"), "{screen}");
    assert!(screen.contains("[3] 整則回應"), "{screen}");
    assert_eq!(clip.as_deref(), Some("print('hello')"));
    let (_, _, clip) = run_with(TWO_BLOCKS, 1, "3\n", true, dir.path());
    assert_eq!(clip.as_deref(), Some(TWO_BLOCKS));
}

#[test]
fn picker_cancel_keeps_clipboard() {
    let dir = tempfile::tempdir().unwrap();
    for input in ["\n", "\x1b\n", "q\n", "9\n", ""] {
        let (msg, _, clip) = run_with(TWO_BLOCKS, 1, input, true, dir.path());
        assert!(clip.is_none(), "input {input:?}");
        assert!(msg.contains("已取消"), "{msg}");
    }
}

#[test]
fn picker_w_writes_selected_block_to_given_path() {
    let dir = tempfile::tempdir().unwrap();
    let (msg, _, clip) = run_with(TWO_BLOCKS, 1, "w 2 out/b.sh\n", true, dir.path());
    let target = dir.path().join("out/b.sh");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "echo hi");
    assert!(msg.contains(&target.display().to_string()), "{msg}");
    assert!(clip.is_none());
}

#[test]
fn picker_w_defaults_to_full_response_in_cwd() {
    let dir = tempfile::tempdir().unwrap();
    let (msg, screen, _) = run_with(TWO_BLOCKS, 1, "w\n\n", true, dir.path());
    let target = dir.path().join("ommd-copy-1.md");
    assert!(screen.contains("寫入檔案路徑"), "{screen}");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), TWO_BLOCKS);
    assert!(msg.contains(&target.display().to_string()), "{msg}");
}

#[test]
fn ac_095_04_no_clipboard_prompts_w_then_writes_file() {
    let dir = tempfile::tempdir().unwrap();
    let text = "SSH 上的回應";
    let (msg, screen, _) = run_with(text, 1, "w\nsaved.md\n", false, dir.path());
    assert!(screen.contains("無法寫入剪貼簿") && screen.contains("w"), "{screen}");
    let target = dir.path().join("saved.md");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), text);
    assert!(msg.contains(&target.display().to_string()), "{msg}");
}

#[test]
fn no_clipboard_and_declined_reports_failure() {
    let dir = tempfile::tempdir().unwrap();
    let (msg, _, _) = run_with("x", 1, "\n", false, dir.path());
    assert!(msg.starts_with("未複製") && msg.contains("剪貼簿未變更"), "{msg}");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn parse_choice_grammar() {
    let items = extract_items(TWO_BLOCKS);
    assert!(matches!(parse_choice("2", &items), PickerAction::Copy(CopyItem::Block { index: 1, .. })));
    assert_eq!(parse_choice("3", &items), PickerAction::Copy(CopyItem::Full));
    assert_eq!(parse_choice("w", &items), PickerAction::Write { item: CopyItem::Full, path: None });
    assert!(matches!(parse_choice("w1", &items), PickerAction::Write { item: CopyItem::Block { index: 0, .. }, path: None }));
    assert_eq!(
        parse_choice("w notes.md", &items),
        PickerAction::Write { item: CopyItem::Full, path: Some(PathBuf::from("notes.md")) }
    );
    assert_eq!(parse_choice("what", &items), PickerAction::Cancel);
    assert_eq!(parse_choice("w 7", &items), PickerAction::Cancel);
}

#[test]
fn default_copy_path_never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    let p1 = default_copy_path(dir.path(), 2);
    assert_eq!(p1, dir.path().join("ommd-copy-2.md"));
    std::fs::write(&p1, "x").unwrap();
    let p2 = default_copy_path(dir.path(), 2);
    assert_eq!(p2, dir.path().join("ommd-copy-2-2.md"));
}

/// D-284：EnterWorktree 後 `/copy` 的相對寫檔路徑以執行單元目錄為基準，不寫進行程（主工作樹）目錄。
#[tokio::test]
async fn copy_relative_write_follows_execution_unit() {
    let unit = tempfile::tempdir().unwrap();
    let unit_dir = unit.path().to_path_buf();
    crate::exec_cwd::scope(async {
        crate::exec_cwd::set(&unit_dir);
        let cwd = copy_cwd().unwrap();
        assert_eq!(cwd, unit_dir);
        let mut input = Cursor::new(Vec::new());
        let mut out: Vec<u8> = Vec::new();
        let clip = |_: &str| -> Result<String, String> { Err("無剪貼簿（測試）".to_string()) };
        let mut io = CopyIo { input: &mut input, out: &mut out, clipboard: &clip, cwd };
        let msg = write_selection(&CopyItem::Full, "body", 1, Some(PathBuf::from("notes.md")), &mut io).unwrap();
        assert!(msg.contains("已將"), "{msg}");
    })
    .await;
    assert_eq!(std::fs::read_to_string(unit_dir.join("notes.md")).unwrap(), "body");
}

#[test]
fn run_clipboard_missing_tool_is_error() {
    assert!(clipboard::run_clipboard("no-such-ommd-clipboard-tool", &[], "text").is_err());
}
