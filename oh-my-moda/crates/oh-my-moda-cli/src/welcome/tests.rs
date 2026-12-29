use super::*;

fn widths(s: &str) -> Vec<usize> {
    s.lines().map(console::measure_text_width).collect()
}

#[test]
fn title_uses_product_name_not_claude_code() {
    let b = welcome_box("~/w", "moda", None, false);
    assert!(b.contains("Welcome to oh my jet!"), "{b}");
    assert!(!b.contains("Claude Code"), "{b}");
}

#[test]
fn borders_align_for_short_long_and_wide_values() {
    let long = "x".repeat(200);
    for (dir, model) in [("~/w", "moda"), (long.as_str(), "m"), ("~/專案/中文目錄", "模型")] {
        for ascii in [false, true] {
            let b = welcome_box(dir, model, None, ascii);
            let w = widths(&b);
            assert!(w.iter().all(|&x| x == INNER_WIDTH + 4), "{w:?}\n{b}");
        }
    }
}

#[test]
fn ascii_fallback_has_no_box_glyphs() {
    let b = welcome_box("~/w", "moda", None, true);
    assert!(b.is_ascii(), "{b}");
}

#[test]
fn footer_is_on_its_own_row_below_prompt() {
    let s = prompt_with_footer("> ", "  ⏸ manual mode on (shift+tab to cycle)");
    assert_eq!(s, "\n  ⏸ manual mode on (shift+tab to cycle)\r\x1b[1A> ");
}
