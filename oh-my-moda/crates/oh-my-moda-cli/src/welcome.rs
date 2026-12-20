//! SA-255 / REQ-249: interactive start-up welcome screen.
//!
//! - FR-249-02: the box title uses the product name ([`PRODUCT_NAME`]),
//!   never "Claude Code" (OQ-1 ruled by REBRAND-oh-my-jet: "oh my jet").
//! - FR-249-03: every row is padded/truncated to the same display width
//!   (measured with `console::measure_text_width`, so wide CJK glyphs count
//!   as two columns), so the right border lines up with the left one.
//! - FR-249-04: suggestions render as their own block *below* the box,
//!   optionally numbered, printed once at start-up.
//! - FR-249-05: in a TTY the prompt and the status line (footer) are on
//!   separate rows; see [`prompt_with_footer`].

/// User-visible product name shown in the welcome box title.
pub const PRODUCT_NAME: &str = "oh my jet";

/// Display columns between the left `│ ` and the right ` │`.
pub const INNER_WIDTH: usize = 58;

/// Box-drawing glyphs; ASCII fallback without a UTF-8 locale (REQ-200 OQ-1).
struct Glyphs {
    tl: &'static str,
    tr: &'static str,
    bl: &'static str,
    br: &'static str,
    h: &'static str,
    v: &'static str,
}

const UTF8: Glyphs = Glyphs { tl: "╭", tr: "╮", bl: "╰", br: "╯", h: "─", v: "│" };
const ASCII: Glyphs = Glyphs { tl: "+", tr: "+", bl: "+", br: "+", h: "-", v: "|" };

/// Pad or truncate `s` to exactly `width` display columns.
fn fit(s: &str, width: usize) -> String {
    let cut = if console::measure_text_width(s) > width {
        console::truncate_str(s, width, "…").into_owned()
    } else {
        s.to_string()
    };
    let pad = width.saturating_sub(console::measure_text_width(&cut));
    format!("{cut}{}", " ".repeat(pad))
}

/// Render the welcome box (no trailing newline).
pub fn welcome_box(current_dir: &str, model_name: &str, ascii: bool) -> String {
    let g = if ascii { &ASCII } else { &UTF8 };
    let rule = g.h.repeat(INNER_WIDTH + 2);
    let rows = [
        format!("Welcome to {PRODUCT_NAME}!"),
        String::new(),
        format!("Current directory: {current_dir}"),
        format!("Model: {}", if model_name.is_empty() { "(not set)" } else { model_name }), // D-064
    ];
    let mut out = format!("{}{rule}{}", g.tl, g.tr);
    for row in rows {
        out.push_str(&format!("\n{} {} {}", g.v, fit(&row, INNER_WIDTH), g.v));
    }
    out.push_str(&format!("\n{}{rule}{}", g.bl, g.br));
    out
}

/// Render the suggestions block shown below the welcome box (FR-249-04).
/// Empty input yields an empty string.
pub fn suggestions_block(suggestions: &[String], numbered: bool) -> String {
    if suggestions.is_empty() {
        return String::new();
    }
    let mut out = String::from("Suggestions:");
    for (i, s) in suggestions.iter().enumerate() {
        if numbered {
            out.push_str(&format!("\n  {}. {}", i + 1, s));
        } else {
            out.push_str(&format!("\n  {s}"));
        }
    }
    out
}

/// TTY layout for FR-249-05: footer on the row *below* the prompt, cursor
/// left after the prompt. Sequence: newline, footer, carriage return,
/// cursor-up one row, prompt. Relative cursor movement keeps it correct when
/// the newline scrolls the screen.
pub fn prompt_with_footer(prompt: &str, footer: &str) -> String {
    format!("\n{footer}\r\x1b[1A{prompt}")
}

/// Erase the footer row after Enter: the kernel echo of the newline leaves
/// the cursor at column 0 of the footer row.
pub const CLEAR_FOOTER_ROW: &str = "\x1b[2K";

#[cfg(test)]
mod tests;
