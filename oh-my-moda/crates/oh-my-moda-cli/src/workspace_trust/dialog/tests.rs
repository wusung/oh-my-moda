use super::*;

fn dialog(parent_only: bool, session_only: bool) -> Dialog<'static> {
    Dialog { folder: Path::new("/w/repo"), parent_only, session_only }
}

#[test]
fn full_dialog_text() {
    assert_eq!(
        dialog(false, false).lines(false),
        [
            "Trust this folder?",
            "/w/repo",
            &format!("Files here can run code without asking. Learn more: {LEARN_MORE}"),
            "❯ No, exit",
            "  Yes, I trust this folder",
            "enter to confirm · esc to cancel",
        ]
    );
    assert!(dialog(false, true).lines(true).contains(&"❯ Yes, I trust this folder".to_string()));
}

#[test]
fn wrapped_lines_count_toward_the_height() {
    let lines = dialog(false, false).lines(false);
    assert_eq!(height(&lines, 200), 6);
    assert!(height(&lines, 40) > 6);
    assert!(fits(&lines, Some((6, 200))) && !fits(&lines, Some((5, 200))) && !fits(&lines, Some((6, 40))));
    assert!(fits(&lines, None));
}

/// 全形字佔兩欄；行尾只剩一欄時移到下一列。
#[test]
fn wide_characters_count_by_display_width() {
    let line = |text: &str| [text.to_string()];
    assert_eq!(height(&line("/w/專案資料夾"), 13), 1);
    assert_eq!(height(&line("/w/專案資料夾"), 12), 2);
    assert_eq!(height(&line(&"專".repeat(9)), 9), 3);
    assert_eq!(height(&line(""), 9), 1);
    let folder = Path::new("/w/專案資料夾專案資料夾");
    let lines = Dialog { folder, parent_only: true, session_only: false }.lines(false);
    assert!(fits(&lines, Some((lines.len(), 80))));
    assert!(!fits(&[lines[1].clone()], Some((1, 20))));
}
