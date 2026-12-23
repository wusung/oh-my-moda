use super::*;
use console::measure_text_width;

const FLAG: &str = "\u{1f1f9}\u{1f1fc}";
const CODER: &str = "👩\u{200d}💻";
const THUMB: &str = "👍\u{1f3fd}";

#[test]
fn wraps_at_spaces_and_between_wide_characters() {
    assert_eq!(user_rows("hello", 100), ["❯ hello"]);
    assert_eq!(user_rows("a\n\n  b", 100), ["❯ a", "  ", "    b"]);
    assert_eq!(user_rows("one two three", 11), ["❯ one two ", "  three"]);
    assert_eq!(user_rows("one two", 6), ["❯ one", "  two"], "放不下的空白不顯示");
    assert_eq!(user_rows("0123456789", 10), ["❯ 0123456", "  789"]);
    assert_eq!(user_rows("中文字中文", 9), ["❯ 中文字", "  中文"]);
}

/// 任何寬度都不超出（右側留一欄）、不遺失內容，也不切開 emoji。
#[test]
fn every_width_keeps_the_content() {
    let text = format!("ab 中文{FLAG}{FLAG}{CODER}{THUMB}⚠\u{fe0f}é {}", "長".repeat(30));
    let bare = |s: &str| s.replace(' ', "");
    for cols in 0..60 {
        let rows = user_rows(&text, cols);
        assert_eq!(bare(&rows.concat()), bare(&format!("❯{text}")), "{cols}");
        for whole in [FLAG, CODER, THUMB] {
            assert!(rows.iter().any(|r| r.contains(whole)), "{cols} 欄切開了 {whole}：{rows:?}");
        }
        if cols >= 12 {
            assert!(rows.iter().all(|r| measure_text_width(r) < cols), "{cols}：{rows:?}");
        }
    }
}

#[test]
fn control_sequences_are_removed() {
    assert_eq!(user_rows("a\x1b[2Jb\r\n\x1b]0;t\x07● c\td", 40), ["❯ ab", "  ● c    d"]);
}

#[test]
fn background_reaches_the_edge_without_padding() {
    let bg = "48;2;50;50;50";
    assert_eq!(
        user_message("hi", 100, ColorDepth::TrueColor),
        format!("\x1b[{bg}m\x1b[K\x1b[0m\x1b[38;2;168;168;168;{bg}m❯ \x1b[0m\x1b[38;2;255;255;255;{bg}mhi\x1b[0m")
    );
    assert_eq!(user_message("a\nb", 100, ColorDepth::Ansi16), "\x1b[90m❯ \x1b[0ma\n\x1b[90m  \x1b[0mb");
    assert_eq!(user_message("a\nb", 100, ColorDepth::None), "❯ a\n  b");
}

#[test]
fn progress_and_mode_rows_keep_their_text() {
    let depth = ColorDepth::Ansi16;
    assert_eq!(progress("✶ Cruising… (1s)", depth), "\x1b[33m✶ Cruising… \x1b[0m\x1b[90m(1s)\x1b[0m");
    assert_eq!(progress("✶ Cruising…", depth), "\x1b[33m✶ Cruising…\x1b[0m");
    assert_eq!(progress("", depth), "");
    for mode in [PermissionMode::Manual, PermissionMode::Plan, PermissionMode::DontAsk] {
        let row = render::fixed_bottom_status(mode, 2, true);
        assert_eq!(mode_row(mode, &row, ColorDepth::None), row);
        assert_eq!(console::strip_ansi_codes(&mode_row(mode, &row, depth)), row);
    }
    let row = render::fixed_bottom_status(PermissionMode::Plan, 0, false);
    let want = "  \x1b[36m⏸ plan mode on\x1b[0m\x1b[90m (shift+tab to cycle)\x1b[0m";
    assert_eq!(mode_row(PermissionMode::Plan, &row, depth), want);
}

#[test]
fn error_message_wraps_with_an_indent() {
    let depth = ColorDepth::Ansi16;
    assert_eq!(error_message("API Error: x", 80, depth), "\x1b[3;91mAPI Error: x\x1b[0m");
    assert_eq!(error_message("API Error: 400 bad", 16, depth), "\x1b[3;91mAPI Error:\x1b[0m\n  \x1b[3;91m400 bad\x1b[0m");
    assert_eq!(error_message("中文字中文", 9, ColorDepth::None), "中文字\n  中文");
}
