use super::*;

/// Handle key events in the editor
pub(crate) async fn handle_key_event(event: KeyEvent, state: &mut EditorState) {
    match state.mode {
        EditorMode::Normal => handle_normal_mode(event, state).await,
        EditorMode::Insert => handle_insert_mode(event, state).await,
        EditorMode::Command => handle_command_mode(event, state).await,
    }
}

/// Handle key events in normal mode
pub(crate) async fn handle_normal_mode(event: KeyEvent, state: &mut EditorState) {
    match event.code {
        KeyCode::Char('i') => {
            // Enter insert mode
            state.mode = EditorMode::Insert;
            state.status_message = "VS Code Insiders -- INSERT --".to_string();
        }
        KeyCode::Char(':') => {
            // Enter command mode
            state.mode = EditorMode::Command;
            state.status_message = ":".to_string();
        }
        KeyCode::Char('q') => {
            // Quit (if modified, we'd ask to save - simplified for now)
            state.should_exit = true;
        }
        KeyCode::Char('h') => move_cursor_left(state),
        KeyCode::Char('j') => move_cursor_down(state),
        KeyCode::Char('k') => move_cursor_up(state),
        KeyCode::Char('l') => move_cursor_right(state),
        KeyCode::Left => move_cursor_left(state),
        KeyCode::Down => move_cursor_down(state),
        KeyCode::Up => move_cursor_up(state),
        KeyCode::Right => move_cursor_right(state),
        KeyCode::Char('g') => {
            // Handle g-prefixed commands (go to definition, etc.)
            // We'll need to read another key to determine the full command
            // For simplicity, we'll implement basic versions
            state.status_message = "g".to_string();
            state.mode = EditorMode::Command; // Reuse command mode for g-commands
        }
        KeyCode::Char('[') => {
            // Handle bracket-prefixed commands
            state.status_message = "[".to_string();
            state.mode = EditorMode::Command; // Reuse command mode for [ commands
        }
        KeyCode::Char(']') => {
            // Handle bracket-prefixed commands
            state.status_message = "]".to_string();
            state.mode = EditorMode::Command; // Reuse command mode for ] commands
        }
        _ => {}
    }
}

/// Handle key events in insert mode
pub(crate) async fn handle_insert_mode(event: KeyEvent, state: &mut EditorState) {
    match event.code {
        KeyCode::Esc => {
            // Return to normal mode
            state.mode = EditorMode::Normal;
            state.status_message = "VS Code Insiders -- NORMAL --".to_string();
        }
        KeyCode::Enter => {
            // Insert newline
            let (row, col) = state.cursor_position;
            if row < state.content.len() {
                let line = state.content[row].split_off(col);
                state.content.insert(row + 1, line);
            } else {
                state.content.push(String::new());
            }
            state.cursor_position = (row + 1, 0);
            // Clear completion status when entering new line
            if state.status_message.starts_with("VS Code Insiders -- INSERT --") {
                state.status_message = "VS Code Insiders -- INSERT --".to_string();
            }
        }
        KeyCode::Backspace => {
            if state.cursor_position.1 > 0 {
                // Delete character before cursor
                let (row, col) = state.cursor_position;
                {
                    let line = &mut state.content[row];
                    line.remove(col - 1);
                }
                state.cursor_position = (row, col - 1);
                // Update completion status after backspace
                update_completion_status(state);
            } else if state.cursor_position.0 > 0 {
                // Merge with previous line
                let prev_line_len = state.content[state.cursor_position.0 - 1].len();
                let removed_line = state.content.remove(state.cursor_position.0 - 1);
                state.cursor_position = (state.cursor_position.0 - 1, prev_line_len);
                state.content[state.cursor_position.0].insert_str(0, &removed_line);
                // Update completion status after line merge
                update_completion_status(state);
            }
        }
        KeyCode::Delete => {
            // Delete character at cursor
            let (row, col) = state.cursor_position;
            if col < state.content[row].len() {
                {
                    let line = &mut state.content[row];
                    line.remove(col);
                }
                // Update completion status after delete
                update_completion_status(state);
            } else if row + 1 < state.content.len() {
                // Merge with next line
                let removed_line = state.content.remove(row + 1);
                state.content[row].push_str(&removed_line);
                // Update completion status after line merge
                update_completion_status(state);
            }
        }
        KeyCode::Left => {
            move_cursor_left(state);
            // Update completion status after cursor move
            update_completion_status(state);
        }
        KeyCode::Down => {
            move_cursor_down(state);
            // Clear completion status when moving to different line
            if state.status_message.starts_with("VS Code Insiders -- INSERT --") {
                state.status_message = "VS Code Insiders -- INSERT --".to_string();
            }
        }
        KeyCode::Up => {
            move_cursor_up(state);
            // Clear completion status when moving to different line
            if state.status_message.starts_with("VS Code Insiders -- INSERT --") {
                state.status_message = "VS Code Insiders -- INSERT --".to_string();
            }
        }
        KeyCode::Right => {
            move_cursor_right(state);
            // Update completion status after cursor move
            update_completion_status(state);
        }
        KeyCode::Char(c) => {
            // Insert character
            let (row, col) = state.cursor_position;
            let line = &mut state.content[row];
            line.insert(col, c);
            state.cursor_position = (row, col + 1);
            // Update completion status after typing
            update_completion_status(state);
        }
        KeyCode::Tab => {
            // Insert tab (could be configured for spaces)
            let (row, col) = state.cursor_position;
            let line = &mut state.content[row];
            line.insert(col, '\t');
            state.cursor_position = (row, col + 1);
            // Clear completion status after tab
            if state.status_message.starts_with("VS Code Insiders -- INSERT --") {
                state.status_message = "VS Code Insiders -- INSERT --".to_string();
            }
        }
        _ => {}
    }
}

/// Update the status line with auto-completion suggestions
pub(crate) fn update_completion_status(state: &mut EditorState) {
    // Only show completions in insert mode
    if state.mode != EditorMode::Insert {
        return;
    }

    let completions = state.get_completions();
    if !completions.is_empty() {
        // Show first few completions in status line
        let completion_text = completions
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        state.status_message = format!(
            "VS Code Insiders -- INSERT -- [{}]",
            completion_text
        );
    } else {
        // No completions available
        state.status_message = "VS Code Insiders -- INSERT --".to_string();
    }
}

/// Handle key events in command mode
pub(crate) async fn handle_command_mode(event: KeyEvent, state: &mut EditorState) {
    match event.code {
        KeyCode::Esc => {
            // Return to normal mode
            state.mode = EditorMode::Normal;
            state.status_message = "VS Code Insiders -- NORMAL --".to_string();
        }
        KeyCode::Enter => {
            // Execute command
            execute_command(state).await;
            state.mode = EditorMode::Normal;
            state.status_message = "VS Code Insiders -- NORMAL --".to_string();
        }
        KeyCode::Backspace => {
            if !state.status_message.is_empty() && state.status_message != "VS Code Insiders -- NORMAL --" {
                state.status_message.pop();
            }
        }
        KeyCode::Char(c) => {
            state.status_message.push(c);
        }
        _ => {}
    }
}

/// Execute a command from command mode
pub(crate) async fn execute_command(state: &mut EditorState) {
    let command = &state.status_message[1..]; // Remove leading ':'

    match command {
        "q" => {
            // Quit
            state.should_exit = true;
        }
        "w" => {
            // Write/save (simplified)
            state.status_message = "File written".to_string();
        }
        "wq" => {
            // Write and quit
            state.status_message = "File written".to_string();
            state.should_exit = true;
        }
        "help" => {
            state.status_message = "Help: :q quit, :w write, :wq write and quit".to_string();
        }
        // g-commands (go to definition, etc.)
        "gd" => {
            // Go to definition (simplified implementation)
            state.status_message = "Go to definition: [Feature not fully implemented]".to_string();
        }
        "gr" => {
            // Find references (simplified implementation)
            state.status_message = "Find references: [Feature not fully implemented]".to_string();
        }
        // [ and ] commands for navigating blocks
        "[j" => {
            // Previous paragraph/jump
            state.status_message = "Previous jump: [Feature not fully implemented]".to_string();
            // Simple implementation: move cursor up by 5 lines or to start of file
            let (row, _) = state.cursor_position;
            let new_row = if row >= 5 { row - 5 } else { 0 };
            state.cursor_position = (new_row, 0);
        }
        "]j" => {
            // Next paragraph/jump
            state.status_message = "Next jump: [Feature not fully implemented]".to_string();
            // Simple implementation: move cursor down by 5 lines
            {
                let (row, _) = state.cursor_position;
                let new_row = row + 5;
                if new_row < state.content.len() {
                    state.cursor_position = (new_row, 0);
                }
            }
        }
        // AI integration commands
        cmd if cmd.starts_with("ai ") => {
            let ai_cmd = cmd[3..].to_string();
            handle_ai_command(&ai_cmd, state).await;
        }
        _ => {
            state.status_message = format!("Unknown command: {}", command);
        }
    }
}

/// Handle AI-specific commands
pub(crate) async fn handle_ai_command(command: &str, state: &mut EditorState) {
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.is_empty() {
        state.status_message = "AI command required".to_string();
        return;
    }

    match parts[0] {
        "get-content" => {
            // Return the current content
            let content = state.content.join("\n");
            state.status_message = format!("Content ({} lines):\n{}", state.content.len(), content);
        }
        "get-line" => {
            if parts.len() < 2 {
                state.status_message = "Usage: ai get-line <line_number>".to_string();
                return;
            }
            if let Ok(line_num) = parts[1].parse::<usize>() {
                if line_num > 0 && line_num <= state.content.len() {
                    let line = &state.content[line_num - 1];
                    state.status_message = format!("Line {}: {}", line_num, line);
                } else {
                    state.status_message = format!("Line number out of range (1-{})", state.content.len());
                }
            } else {
                state.status_message = "Invalid line number".to_string();
            }
        }
        "set-content" => {
            if parts.len() < 2 {
                state.status_message = "Usage: ai set-content <content>".to_string();
                return;
            }
            // Join remaining parts as the new content
            let new_content = parts[1..].join(" ");
            state.content = vec![new_content];
            state.cursor_position = (0, 0);
            state.status_message = "Content set".to_string();
        }
        "insert-line" => {
            if parts.len() < 3 {
                state.status_message = "Usage: ai insert-line <line_number> <text>".to_string();
                return;
            }
            if let Ok(line_num) = parts[1].parse::<usize>() {
                let text = parts[2..].join(" ");
                if line_num >= 1 && line_num <= state.content.len() + 1 {
                    let idx = line_num - 1;
                    if idx == state.content.len() {
                        // Append at end
                        state.content.push(text);
                    } else {
                        // Insert at position
                        state.content.insert(idx, text);
                    }
                    // Move cursor to the inserted line
                    state.cursor_position = (idx, 0);
                    state.status_message = format!("Inserted line at {}", line_num);
                } else {
                    state.status_message = format!(
                        "Line number out of range (1-{})",
                        state.content.len() + 1
                    );
                }
            } else {
                state.status_message = "Invalid line number".to_string();
            }
        }
        "replace-line" => {
            if parts.len() < 3 {
                state.status_message = "Usage: ai replace-line <line_number> <text>".to_string();
                return;
            }
            if let Ok(line_num) = parts[1].parse::<usize>() {
                let text = parts[2..].join(" ");
                if line_num >= 1 && line_num <= state.content.len() {
                    let idx = line_num - 1;
                    state.content[idx] = text;
                    // Move cursor to the replaced line
                    state.cursor_position = (idx, 0);
                    state.status_message = format!("Replaced line {}", line_num);
                } else {
                    state.status_message = format!("Line number out of range (1-{})", state.content.len());
                }
            } else {
                state.status_message = "Invalid line number".to_string();
            }
        }
        "get-state" => {
            // Return current editor state
            state.status_message = format!(
                "Editor State:\n\
                 Mode: {:?}\n\
                 Cursor: ({}, {})\n\
                 Lines: {}\n\
                 Should exit: {}",
                state.mode,
                state.cursor_position.0,
                state.cursor_position.1,
                state.content.len(),
                state.should_exit
            );
        }
        _ => {
            state.status_message = format!("Unknown AI command: {}", parts[0]);
        }
    }
}


/// Move cursor left
pub(crate) fn move_cursor_left(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if col > 0 {
        state.cursor_position = (row, col - 1);
    } else if row > 0 {
        // Move to end of previous line
        state.cursor_position = (row - 1, state.content[row - 1].len());
    }
}

/// Move cursor right
pub(crate) fn move_cursor_right(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if col < state.content[row].len() {
        state.cursor_position = (row, col + 1);
    } else if row + 1 < state.content.len() {
        // Move to start of next line
        state.cursor_position = (row + 1, 0);
    }
}

/// Move cursor up
pub(crate) fn move_cursor_up(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if row > 0 {
        let new_row = row - 1;
        let new_col = col.min(state.content[new_row].len());
        state.cursor_position = (new_row, new_col);
    }
}

/// Move cursor down
pub(crate) fn move_cursor_down(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if row + 1 < state.content.len() {
        let new_row = row + 1;
        let new_col = col.min(state.content[new_row].len());
        state.cursor_position = (new_row, new_col);
    }
}
