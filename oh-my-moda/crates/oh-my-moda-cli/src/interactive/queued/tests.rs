use super::*;

/// D-423：取出佇列時，排在前面的訊息還原出的貼上內容不受單行上限。
#[test]
fn d423_earlier_queued_paste_is_not_truncated() {
    let dir = tempfile::tempdir().expect("cache dir");
    let mut paste = PasteState::new(dir.path().to_path_buf());
    let big = "p".repeat(70_000);
    paste.store(1, &big);
    let raws = vec!["[Pasted text #1 +1 lines]".to_string(), "last".to_string()];
    let (raw, earlier) = split_batch(raws, &paste, &mut PretypeGate::new()).expect("batch");
    assert_eq!(raw, "last");
    assert_eq!(earlier.iter().map(String::len).collect::<Vec<_>>(), [big.len()]);
    assert_eq!(earlier[0], big);
}
