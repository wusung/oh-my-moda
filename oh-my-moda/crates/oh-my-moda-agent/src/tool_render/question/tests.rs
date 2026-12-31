use super::{summary_lines, Look};
use oh_my_moda_ui::theme::ColorDepth;

fn lines(utf8: bool, rows: &[&str]) -> Vec<String> {
    let look = Look { width: 80, utf8, depth: ColorDepth::None };
    summary_lines(look, &rows.iter().map(|row| row.to_string()).collect::<Vec<_>>())
}

#[test]
fn one_row_per_question_with_line_breaks_joined() {
    assert_eq!(lines(true, &["a\nb → c", "d\r\ne → f"]), ["· a b → c", "· d e → f"]);
    assert_eq!(lines(false, &["a -> b"]), ["- a -> b"]);
}

#[test]
fn control_characters_are_not_written_to_the_terminal() {
    let shown = lines(true, &["x\x1b]0;title\x07y → \u{202e}z"]).join("\n");
    assert!(!shown.contains(['\x1b', '\x07', '\u{202e}']), "{shown:?}");
    assert!(shown.contains('x') && shown.contains('z'), "{shown:?}");
}
