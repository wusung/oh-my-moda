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
