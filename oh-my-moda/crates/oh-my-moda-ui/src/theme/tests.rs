use super::*;

#[test]
fn depth_follows_the_environment_values() {
    use ColorDepth::{Ansi16, Ansi256, TrueColor};
    for (terminal, no_color, colorterm, term, want) in [
        (true, None, Some("truecolor"), Some("xterm"), TrueColor),
        (true, None, Some("24bit"), None, TrueColor),
        (true, None, Some("yes"), Some("xterm-256color"), Ansi256),
        (true, None, None, Some("screen-256color"), Ansi256),
        (true, None, None, Some("xterm"), Ansi16),
        (true, None, None, None, Ansi16),
        (true, Some(""), Some("truecolor"), None, TrueColor),
        (true, Some("1"), Some("truecolor"), Some("xterm-256color"), OFF),
        (false, None, Some("truecolor"), Some("xterm-256color"), OFF),
    ] {
        assert_eq!(ColorDepth::detect(terminal, no_color, colorterm, term), want, "{no_color:?} {colorterm:?} {term:?}");
    }
}

const OFF: ColorDepth = ColorDepth::None;

/// 256 色的值：條文指定的照條文，其餘是最接近的顏色。
#[test]
fn indexed_colors_are_the_nearest() {
    let level = |n: usize| [0i32, 95, 135, 175, 215, 255][n];
    let palette = |i: usize| match i {
        16..=231 => (level((i - 16) / 36), level((i - 16) / 6 % 6), level((i - 16) % 6)),
        _ => (8 + 10 * (i as i32 - 232), 8 + 10 * (i as i32 - 232), 8 + 10 * (i as i32 - 232)),
    };
    for color in [Color::Code, Color::Success, Color::ModeAcceptEdits, Color::ModeAuto, Color::ModePlan] {
        let ((r, g, b), indexed, _) = color.values();
        let distance = |i: &usize| {
            let p = palette(*i);
            (p.0 - r as i32).pow(2) + (p.1 - g as i32).pow(2) + (p.2 - b as i32).pow(2)
        };
        assert_eq!((16..256).min_by_key(distance), Some(indexed as usize), "{color:?}");
    }
    let fixed = [Color::Accent, Color::Muted, Color::Divider, Color::MessageBackground, Color::MessageText, Color::Error];
    assert_eq!(fixed.map(|c| c.values().1), [174, 248, 244, 236, 231, 211]);
}

#[test]
fn paint_resets_and_respects_the_depth() {
    let style = Style { bold: true, foreground: Some(Color::Code), background: Some(Color::MessageBackground), ..Style::default() };
    assert_eq!(style.paint("x", ColorDepth::TrueColor), "\x1b[1;38;2;177;185;249;48;2;50;50;50mx\x1b[0m");
    assert_eq!(style.paint("x", ColorDepth::Ansi256), "\x1b[1;38;5;147;48;5;236mx\x1b[0m");
    assert_eq!(style.paint("x", ColorDepth::Ansi16), "\x1b[1;94mx\x1b[0m");
    assert_eq!(style.paint("x", ColorDepth::None), "x");
    assert_eq!(Style::default().paint("x", ColorDepth::TrueColor), "x");
    for color in Color::ALL {
        let background = Style { background: Some(color), ..Style::default() };
        assert_eq!(background.sgr(ColorDepth::Ansi16), "", "16 色不加底色：{color:?}");
    }
}
