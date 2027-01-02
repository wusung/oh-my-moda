use super::*;
use crate::paste::PASTE_FOLD_CHARS;

fn sent(raw: &str, paste: &PasteState) -> Option<String> {
    submit(&Unit::typed(raw.to_string()), paste, &mut PretypeGate::default())
}

/// FR-201-06：沒有完整內容（`full: None`）且快取遺失時，命令不送出，一般文字去掉佔位符後送出。
/// 單元測試沒有終端，只走整行模式的分支；固定底部區的分支（放回輸入列）需要 `bottom_bar::active()`，
/// 目前也沒有打字可到達的路徑。
#[test]
fn a_lost_paste_never_runs_a_command() {
    let dir = tempfile::tempdir().unwrap();
    let paste = PasteState::new(dir.path().to_path_buf());
    for raw in ["/help [Pasted text #999 +2 lines]\n", "!echo [Pasted text #999 +2 lines]\n"] {
        assert_eq!(sent(raw, &paste), None, "{raw:?}");
    }
    assert_eq!(sent("see [Pasted text #999 +2 lines] ok\n", &paste).as_deref(), Some("see  ok"));
}

/// 對照：快取存在時三者都展開後送出。
#[test]
fn a_cached_paste_is_expanded() {
    let dir = tempfile::tempdir().unwrap();
    let mut paste = PasteState::new(dir.path().to_path_buf());
    let long = "x".repeat(PASTE_FOLD_CHARS + 1);
    let placeholder = fold_paste(&mut paste, 999, &long);
    assert_ne!(placeholder, long);
    for head in ["/help ", "!echo ", "see "] {
        assert_eq!(sent(&format!("{head}{placeholder}\n"), &paste), Some(format!("{head}{long}")));
    }
}
