use super::*;

/// Render the editor interface with syntax highlighting
pub(crate) fn render_editor(state: &EditorState) {
    // Clear screen
    let _ = execute!(stdout(), crossterm::terminal::Clear(crossterm::terminal::ClearType::All));

    // Get terminal size
    let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
    let height = height as usize;
    let width = width as usize;

    // Render content lines with syntax highlighting
    for row in 0..height.saturating_sub(1) { // Leave one line for status
        if let Some(line) = state.content.get(row) {
            // Apply syntax highlighting to the line
            let highlighted_line = apply_syntax_highlighting(line, &state.syntax_themes);

            // Truncate or pad line to fit width
            let display_line = if highlighted_line.len() > width {
                &highlighted_line[..width]
            } else {
                &highlighted_line
            };
            let _ = execute!(stdout(), MoveTo(0, row as u16), Print(display_line));

            // Clear rest of line
            if display_line.len() < width {
                let _ = execute!(stdout(), Print(" ".repeat(width - display_line.len())));
            }
        } else {
            // Empty line beyond content
            let _ = execute!(stdout(), MoveTo(0, row as u16), Print(" ".repeat(width)));
        }
    }

    // Render status line
    let status_line = format!(
        "{:<width$} | Line {} Col {} | {}",
        state.status_message,
        state.cursor_position.0 + 1,
        state.cursor_position.1 + 1,
        match state.mode {
            EditorMode::Normal => "NORMAL",
            EditorMode::Insert => "INSERT",
            EditorMode::Command => "COMMAND",
        },
        width = width.saturating_sub(30)
    );

    // Truncate or pad status line
    let status_display = if status_line.len() > width {
        &status_line[..width]
    } else {
        &status_line
    };

    let _ = execute!(stdout(), MoveTo(0, height as u16 - 1), Print(status_display));

    if status_display.len() < width {
        let _ = execute!(stdout(), Print(" ".repeat(width - status_display.len())));
    }

    // Position cursor
    let cursor_x = state.cursor_position.1.min(width.saturating_sub(1)) as u16;
    let cursor_y = state.cursor_position.0.min(height.saturating_sub(2)) as u16;
    let _ = execute!(stdout(), MoveTo(cursor_x, cursor_y));

    let _ = stdout().flush();
}

/// Apply syntax highlighting to a line of text
pub(crate) fn apply_syntax_highlighting(line: &str, themes: &SyntaxThemes) -> String {
    // Simple syntax highlighting - in a real implementation, we'd use a proper parser
    // For now, we'll just highlight keywords using crossterm colors

    // We'll build the line with colored segments
    let mut colored_parts = Vec::new();
    let mut current_word = String::new();

    for ch in line.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            current_word.push(ch);
        } else {
            // Process the accumulated word
            if !current_word.is_empty() {
                let colored_word = if themes.is_rust_keyword(&current_word) {
                    // Rust keyword - blue
                    format!(
                        "{}{}{}",
                        SetForegroundColor(Color::Blue),
                        current_word,
                        SetForegroundColor(Color::Reset)
                    )
                } else if themes.is_common_keyword(&current_word) {
                    // Common keyword - purple/magenta
                    format!(
                        "{}{}{}",
                        SetForegroundColor(Color::Magenta),
                        current_word,
                        SetForegroundColor(Color::Reset)
                    )
                } else {
                    // Regular identifier
                    current_word.clone()
                };
                colored_parts.push(("word", colored_word));
                current_word.clear();
            }
            // Add the non-word character
            if ch.is_whitespace() {
                colored_parts.push(("whitespace", ch.to_string()));
            } else {
                colored_parts.push(("punctuation", ch.to_string()));
            }
        }
    }

    // Process any remaining word
    if !current_word.is_empty() {
        let colored_word = if themes.is_rust_keyword(&current_word) {
            // Rust keyword - blue
            format!(
                "{}{}{}",
                SetForegroundColor(Color::Blue),
                current_word,
                SetForegroundColor(Color::Reset)
            )
        } else if themes.is_common_keyword(&current_word) {
            // Common keyword - purple/magenta
            format!(
                "{}{}{}",
                SetForegroundColor(Color::Magenta),
                current_word,
                SetForegroundColor(Color::Reset)
            )
        } else {
            // Regular identifier
            current_word.clone()
        };
        colored_parts.push(("word", colored_word));
    }

    // Combine all parts
    let mut result = String::new();
    for (_, part) in colored_parts {
        result.push_str(&part);
    }

    result
}
