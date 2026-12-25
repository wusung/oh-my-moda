use super::*;

/// pending 為全域狀態：本檔所有斷言集中在單一測試，避免並行測試互相干擾。
#[test]
fn pending_and_prompt_flag() {
    let _ = take_pending_line();
    let _ = take_pending_line();

    // 未完成的一行全部取出，標記為不完整。
    push_pending(b"ab");
    assert_eq!(take_pending_line(), (b"ab".to_vec(), false));
    assert_eq!(take_pending_line(), (Vec::new(), false));

    // 含換行時只取到第一個 `\n`，其餘保留且順序不變。
    push_pending(b"yes\nno");
    push_pending(b"\n");
    assert_eq!(take_pending_line(), (b"yes\n".to_vec(), true));
    assert_eq!(take_pending_line(), (b"no\n".to_vec(), true));

    // has_pending 反映是否仍有位元組。
    assert!(!has_pending());
    push_pending(b"x");
    assert!(has_pending());
    let _ = take_pending_line();
    assert!(!has_pending());

    // 保留區排在 pending 之前，兩者都算尚未取用。
    push_pending(b"a");
    hold(b"b\n");
    push_pending(b"c\nd");
    assert_eq!(peek_pending(), b"ab\nc\nd");
    assert_eq!(take_pending_line(), (b"ab\n".to_vec(), true));
    assert_eq!(take_pending_bytes(), b"c\nd");
    assert!(!has_pending());

    // 提示等待標記隨 guard 生滅。
    assert!(!prompt_waiting());
    let guard = PromptGuard::new(PromptPhase::Line);
    assert!(prompt_waiting());
    // 詢問期間不重畫既有內容（D-215）。
    crate::progress_line::unless_prompting(|| panic!("詢問期間不得重畫"));
    drop(guard);
    assert!(!prompt_waiting());

    // 重畫期間詢問不會開始。
    let mut asking = None;
    crate::progress_line::unless_prompting(|| {
        asking = Some(std::thread::spawn(|| drop(PromptGuard::new(PromptPhase::Line))));
        std::thread::sleep(Duration::from_millis(100));
        assert!(!prompt_waiting());
    });
    asking.expect("沒有詢問時要重畫").join().unwrap();
}

#[cfg(unix)]
mod terminal;
