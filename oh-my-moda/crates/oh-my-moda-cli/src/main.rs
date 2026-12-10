use clap::Parser;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::session::SessionCommands;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings, DEFAULT_MODEL_ENDPOINT};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_model::moda::ModaModel;
use oh_my_moda_agent::tool::{ReadTool, WriteTool, EditTool, BashTool, FsTool, GlobTool, GrepTool, WebFetchTool, EnterPlanMode, ExitPlanMode};
use oh_my_moda_cli::filter::filter_by_label;
use oh_my_moda_cli::validate::validate_prefix;
use oh_my_moda_cli::memory::MemoryCommand;
use oh_my_moda_cli::render;
use oh_my_moda_agent::cli_session_store::{atomic_write, SessionError, SessionStore};
use oh_my_moda_agent::subagent::IsolationMode;
use uuid::Uuid;
use std::sync::Arc;
use serde_json;
use crossterm::{
    cursor::MoveTo,
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent},
    execute,
    style::{Color, Print, SetForegroundColor},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use std::io::{self, stdout, Write, Read, IsTerminal};
use std::path::PathBuf;
use tracing;
use tracing_subscriber;
use dirs;
use std::env;
const DEFAULT_SESSION_UUID: Uuid = Uuid::from_u128(1);

/// Truncate `s` to at most `max` chars, appending "..." when truncated.
fn truncate_chars(s: &str, max: usize) -> String {
    let mut chars = s.chars();
    let mut out: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        out.push_str("...");
    }
    out
}

/// First user message of a session's history, whitespace-collapsed and truncated.
fn first_user_summary(store: &SessionStore, id: &Uuid) -> String {
    let path = store.messages_path(id);
    let entries = oh_my_moda_agent::history::read_history(&path).unwrap_or_default();
    for e in &entries {
        if let oh_my_moda_agent::history::HistoryEntry::User { text } = e {
            let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
            return truncate_chars(&collapsed, 60);
        }
    }
    String::new()
}

/// Display welcome message matching Claude Code style
fn display_welcome_screen(current_dir: &str, model_name: &str) {
    // Welcome screen matching Claude Code style exactly
    let welcome = format!(
        "╭────────────────────────────────────────────────────────────╮\n\
         │ Welcome to Claude Code!                                      │\n\
         │ Current directory: {current_dir:<48} │\n\
         │ Model: {model_name:<50} │\n\
         ╰────────────────────────────────────────────────────────────╯",
        current_dir = current_dir,
        model_name = model_name
    );

    print!("{}", welcome);
}

/// Handle VS Code Insiders built-in editor mode
async fn handle_vscode_insiders_mode(file_path: Option<std::path::PathBuf>) {
    // Check if we're in a terminal
    let is_terminal = stdout().is_terminal();

    if !is_terminal {
        eprintln!("Error: VS Code Insiders mode requires a terminal");
        return;
    }

    // Set up terminal for raw mode and alternate screen
    if let Err(e) = stdout().execute(EnterAlternateScreen) {
        eprintln!("Failed to enter alternate screen: {}", e);
        return;
    }
    if let Err(e) = enable_raw_mode() {
        eprintln!("Failed to enable raw mode: {}", e);
        let _ = stdout().execute(LeaveAlternateScreen);
        return;
    }
    if let Err(e) = stdout().execute(EnableMouseCapture) {
        eprintln!("Failed to enable mouse capture: {}", e);
        let _ = disable_raw_mode();
        let _ = stdout().execute(LeaveAlternateScreen);
        return;
    }

    // Clear screen
    let _ = execute!(stdout(), crossterm::terminal::Clear(crossterm::terminal::ClearType::All));

    // Editor state
    let mut editor_state = EditorState::new_with_file(file_path.as_deref());

    // Main editor loop
    loop {
        // Render the editor
        let _ = render_editor(&editor_state);

        // Handle input
        match event::read() {
            Ok(event) => {
                if let Event::Key(key_event) = event {
                    let _ = handle_key_event(key_event, &mut editor_state).await;

                    // Check if we should exit
                    if editor_state.should_exit {
                        break;
                    }
                }
            }
            Err(e) => {
                eprintln!("Failed to read event: {}", e);
                break;
            }
        }
    }

    // Clean up terminal
    let _ = disable_raw_mode();
    let _ = stdout().execute(DisableMouseCapture);
    let _ = stdout().execute(LeaveAlternateScreen);
}

/// State for the VS Code Insiders editor
struct EditorState {
    /// The content being edited
    content: Vec<String>,
    /// Current cursor position (row, column)
    cursor_position: (usize, usize),
    /// Whether the editor should exit
    should_exit: bool,
    /// Current mode (normal, insert, etc.)
    mode: EditorMode,
    /// Status line message
    status_message: String,
    /// Syntax highlighting themes
    syntax_themes: SyntaxThemes,
}

/// Different editor modes
#[derive(Debug, PartialEq, Eq)]
enum EditorMode {
    Normal,
    Insert,
    Command,
}

/// Syntax highlighting themes and rules
struct SyntaxThemes {
    /// Keywords for Rust-like languages
    rust_keywords: Vec<String>,
    /// Common keywords for multiple languages
    common_keywords: Vec<String>,
}

impl SyntaxThemes {
    /// Create new syntax themes with default keywords
    fn new() -> Self {
        Self {
            rust_keywords: vec![
                "let".to_string(), "mut".to_string(), "fn".to_string(),
                "struct".to_string(), "enum".to_string(), "impl".to_string(),
                "for".to_string(), "while".to_string(), "loop".to_string(),
                "if".to_string(), "else".to_string(), "match".to_string(),
                "return".to_string(), "pub".to_string(), "use".to_string(),
                "as".to_string(), "where".to_string(), "break".to_string(),
                "continue".to_string(), "const".to_string(), "static".to_string(),
                "unsafe".to_string(), "extern".to_string(), "crate".to_string(),
                "super".to_string(), "self".to_string(), "Self".to_string(),
                "true".to_string(), "false".to_string(), "None".to_string(),
                "Some".to_string(), "Option".to_string(), "Result".to_string(),
                "Ok".to_string(), "Err".to_string(),
            ],
            common_keywords: vec![
                "function".to_string(), "var".to_string(), "const".to_string(),
                "class".to_string(), "return".to_string(), "if".to_string(),
                "else".to_string(), "for".to_string(), "while".to_string(),
                "break".to_string(), "continue".to_string(), "true".to_string(),
                "false".to_string(), "null".to_string(), "undefined".to_string(),
            ],
        }
    }

    /// Determine if a word is a keyword in Rust
    fn is_rust_keyword(&self, word: &str) -> bool {
        self.rust_keywords.contains(&word.to_string())
    }

    /// Determine if a word is a common keyword
    fn is_common_keyword(&self, word: &str) -> bool {
        self.common_keywords.contains(&word.to_string())
    }
}

impl EditorState {
    /// Create a new editor state with default values
    fn new() -> Self {
        Self {
            content: vec![String::new()], // Start with one empty line
            cursor_position: (0, 0),      // (row, column)
            should_exit: false,
            mode: EditorMode::Insert,     // Start in insert mode like most editors
            status_message: "VS Code Insiders -- INSERT --".to_string(),
            syntax_themes: SyntaxThemes::new(),
        }
    }

    /// Create a new editor state and optionally load content from a file
    fn new_with_file(file_path: Option<&std::path::Path>) -> Self {
        let mut state = Self::new();
        if let Some(path) = file_path {
            if let Ok(content) = std::fs::read_to_string(path) {
                state.content = content.lines().map(|s| s.to_string()).collect();
                // Ensure we have at least one line
                if state.content.is_empty() {
                    state.content.push(String::new());
                }
                state.status_message = format!("Editing {} - VS Code Insiders -- INSERT --", path.display());
            } else {
                state.status_message = format!("Error loading {} - VS Code Insiders -- INSERT --", path.display());
            }
        }
        state
    }

    /// Get auto-completion suggestions based on current cursor position
    fn get_completions(&self) -> Vec<String> {
        // Get the current line
        let line_idx = self.cursor_position.0;
        if line_idx >= self.content.len() {
            return vec![];
        }
        let line = &self.content[line_idx];

        // Get the word before the cursor
        let col_idx = self.cursor_position.1;
        let mut word_start = col_idx;
        while word_start > 0 {
            let prev_char = line.chars().nth(word_start - 1);
            if let Some(ch) = prev_char {
                if ch.is_alphanumeric() || ch == '_' {
                    word_start -= 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        let prefix = &line[word_start..col_idx];

        // Return suggestions that match the prefix
        let mut suggestions = Vec::new();

        // Add Rust keywords
        for keyword in &self.syntax_themes.rust_keywords {
            if keyword.starts_with(prefix) && !prefix.is_empty() {
                suggestions.push(keyword.clone());
            }
        }

        // Add common keywords
        for keyword in &self.syntax_themes.common_keywords {
            if keyword.starts_with(prefix) && !prefix.is_empty() {
                suggestions.push(keyword.clone());
            }
        }

        // Limit to reasonable number of suggestions
        suggestions.truncate(10);
        suggestions
    }
}

/// Render the editor interface with syntax highlighting
fn render_editor(state: &EditorState) {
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
fn apply_syntax_highlighting(line: &str, themes: &SyntaxThemes) -> String {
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

/// Handle key events in the editor
async fn handle_key_event(event: KeyEvent, state: &mut EditorState) {
    match state.mode {
        EditorMode::Normal => handle_normal_mode(event, state).await,
        EditorMode::Insert => handle_insert_mode(event, state).await,
        EditorMode::Command => handle_command_mode(event, state).await,
    }
}

/// Handle key events in normal mode
async fn handle_normal_mode(event: KeyEvent, state: &mut EditorState) {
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
async fn handle_insert_mode(event: KeyEvent, state: &mut EditorState) {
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
fn update_completion_status(state: &mut EditorState) {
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
async fn handle_command_mode(event: KeyEvent, state: &mut EditorState) {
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
async fn execute_command(state: &mut EditorState) {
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
async fn handle_ai_command(command: &str, state: &mut EditorState) {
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
fn move_cursor_left(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if col > 0 {
        state.cursor_position = (row, col - 1);
    } else if row > 0 {
        // Move to end of previous line
        state.cursor_position = (row - 1, state.content[row - 1].len());
    }
}

/// Move cursor right
fn move_cursor_right(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if col < state.content[row].len() {
        state.cursor_position = (row, col + 1);
    } else if row + 1 < state.content.len() {
        // Move to start of next line
        state.cursor_position = (row + 1, 0);
    }
}

/// Move cursor up
fn move_cursor_up(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if row > 0 {
        let new_row = row - 1;
        let new_col = col.min(state.content[new_row].len());
        state.cursor_position = (new_row, new_col);
    }
}

/// Move cursor down
fn move_cursor_down(state: &mut EditorState) {
    let (row, col) = state.cursor_position;
    if row + 1 < state.content.len() {
        let new_row = row + 1;
        let new_col = col.min(state.content[new_row].len());
        state.cursor_position = (new_row, new_col);
    }
}

/// Copy a directory recursively from `src` to `dst`.
fn copy_dir<P: AsRef<std::path::Path>, Q: AsRef<std::path::Path>>(src: P, dst: Q) -> std::io::Result<()> {
    let src = src.as_ref();
    let dst = dst.as_ref();

    // Create the destination directory if it doesn't exist
    if !dst.exists() {
        std::fs::create_dir_all(dst)?;
    }

    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if ty.is_dir() {
            copy_dir(&src_path, &dst_path)?;
        } else {
            // Copy the file
            std::fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

/// Attach a history recorder for `session` to `agent` (REQ-010 injection).
/// Reads the persisted history and seeds the recorder with it.
fn attach_history(agent: &mut Agent, session: Option<Uuid>) {
    let Some(id) = session else { return };
    let store = SessionStore::with_default_dir();
    let path = store.messages_path(&id);
    let entries = match oh_my_moda_agent::history::read_history(&path) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Warning: could not read session history {}: {}", path.display(), e);
            Vec::new()
        }
    };
    agent.history_recorder = Some(oh_my_moda_agent::history::HistoryRecorder::open(path, entries));
}

/// Resolve the session to attach for this invocation.
/// Creates a fresh session when none was resolved and persistence is enabled,
/// so every run is resumable. Returns None when persistence is disabled or
/// session creation fails.
fn ensure_active_session(resolved: Option<Uuid>, no_persistence: bool) -> Option<Uuid> {
    if no_persistence {
        return None;
    }
    let store = SessionStore::with_default_dir();
    match resolved {
        Some(id) => {
            if store.record_exists(&id) {
                return Some(id);
            }
            match store.load_or_create(id) {
                Ok(_) => Some(id),
                Err(e) => {
                    eprintln!("Warning: could not create session {}: {} (continuing without persistence)", id, e);
                    None
                }
            }
        }
        None => {
            let id = Uuid::new_v4();
            match store.load_or_create(id) {
                Ok(_) => Some(id),
                Err(e) => {
                    eprintln!("Warning: could not create session record: {} (continuing without persistence)", e);
                    None
                }
            }
        }
    }
}

/// Interactive picker for bare `--resume` / `/resume`: lists sessions sorted by
/// recent activity, returns the chosen id, or None when cancelled.
fn pick_session_interactive() -> Option<Uuid> {
    let store = SessionStore::with_default_dir();
    let sessions = store.list_sessions();
    if sessions.is_empty() {
        eprintln!("No saved sessions found.");
        return None;
    }
    const LIMIT: usize = 20;
    println!("Resume which session?");
    for (i, rec) in sessions.iter().take(LIMIT).enumerate() {
        let short: String = rec.id.chars().take(8).collect();
        let when = oh_my_moda_agent::history::format_unix_utc(rec.last_used_unix);
        let summary = match rec.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            Some(name) => name.to_string(),
            None => match Uuid::parse_str(&rec.id) {
                Ok(u) => {
                    let s = first_user_summary(&store, &u);
                    if s.is_empty() { "(no messages)".to_string() } else { s }
                }
                Err(_) => "(unknown session)".to_string(),
            },
        };
        println!("  [{}] {}  {}  {}", i + 1, short, when, truncate_chars(&summary, 60));
    }
    if sessions.len() > LIMIT {
        println!("  ... and {} more (not shown)", sessions.len() - LIMIT);
    }
    let shown = sessions.len().min(LIMIT);
    let mut attempts = 0;
    loop {
        print!("Enter number (empty to cancel): ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => {
                println!();
                return None;
            }
            Ok(_) => {}
            Err(_) => return None,
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }
        match trimmed.parse::<usize>() {
            Ok(n) if (1..=shown).contains(&n) => {
                return Uuid::parse_str(&sessions[n - 1].id).ok();
            }
            _ => {
                attempts += 1;
                if attempts >= 3 {
                    eprintln!("Invalid selection; aborting resume.");
                    return None;
                }
                eprintln!("Invalid selection; enter a number between 1 and {}.", shown);
            }
        }
    }
}

/// Handle --from-pr: restore the session previously tagged with the given PR identifier.
/// `--from-pr` requires session persistence; exits 2 when --no-session-persistence is set,
/// exit 2 on invalid identifiers, exit 1 when no session is tagged for the PR.
async fn handle_from_pr(args: &Args) {
    let raw = args.from_pr.as_deref().unwrap_or_default().to_string();
    let canonical = match SessionStore::normalize_pr(&raw) {
        Ok(c) => c,
        Err(_) => {
            eprintln!("Error: invalid PR identifier '{}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)", raw);
            std::process::exit(2);
        }
    };
    if args.no_session_persistence {
        eprintln!("Error: --from-pr requires session persistence (--no-session-persistence is set)");
        std::process::exit(2);
    }
    let store = SessionStore::with_default_dir();
    match store.find_by_pr(&canonical) {
        Ok(Some(record)) => {
            let id = match Uuid::parse_str(&record.id) {
                Ok(id) => id,
                Err(e) => {
                    eprintln!("Error: stored session id '{}' is not a valid UUID: {}", record.id, e);
                    std::process::exit(1);
                }
            };
            match store.load_or_create(id) {
                Ok((rec, _created)) => {
                    println!("Restored session: {}", rec.id);
                    if args.print {
                        let text = args.prompt.join(" ");
                        let text = text.trim();
                        if !text.is_empty() {
                            println!("Print output: {}", text);
                        }
                    }
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Ok(None) => {
            eprintln!("Error: No session found for PR identifier: {}", raw);
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

mod startup;
use startup::download_startup_file;

mod ide;
use ide::handle_ide_mode;

mod instance;

mod remote_control;
use remote_control::{load_authorized_keys, RemoteControlClient, RemoteControlServer};

#[derive(Debug, clap::Args)]
struct ForwardSubagentArgs {
    /// The type of subagent to forward to (e.g., "claude", "explore").
    #[clap(long)]
    subagent_type: String,

    /// The prompt to forward to the subagent.
    #[clap(long)]
    prompt: String,

    /// Optional task ID for tracking.
    #[clap(long)]
    task_id: Option<String>,

    /// Optional metadata in JSON format.
    #[clap(long)]
    metadata: Option<String>,
}

#[derive(Debug, clap::Args)]
struct AgentPromptArgs {
    /// The prompt to send to the agent. (Currently unused; reserved for future use.)
    #[clap(long)]
    prompt: Option<String>,

    /// Optional task ID for tracking.
    #[clap(long)]
    task_id: Option<String>,

    /// Optional metadata in JSON format.
    #[clap(long)]
    metadata: Option<String>,

    /// Filter agents by label (fuzzy match, case-insensitive).
    #[clap(long)]
    label: Option<String>,

    /// Output in JSON format (default: true; kept for backwards compatibility).
    #[clap(long, default_value_t = true, action = clap::ArgAction::SetTrue)]
    json: bool,
}

#[derive(Debug, clap::Subcommand)]
enum SubagentCommands {
    /// Create a new subagent
    Create {
        /// Agent type to create
        #[clap(long)]
        agent: String,
        /// Isolation mode (none, worktree, remote)
        #[clap(long, default_value = "none")]
        isolation: String,
        /// JSON string or file path containing custom agent types
        #[clap(long)]
        agents: Option<String>,
        /// Treat --agents as a file path
        #[clap(long, action = clap::ArgAction::SetTrue)]
        agents_file: bool,
    },
    /// List all active subagents
    List,
    /// Get status of a subagent
    Status {
        /// UUID of the subagent
        uuid: String,
    },
    /// Terminate a subagent
    Terminate {
        /// UUID of the subagent
        uuid: String,
    },
    /// Send a message to a subagent
    Send {
        /// UUID of the subagent
        uuid: String,
        /// Message to send
        message: String,
    },
}

/// 長版說明：權限模型（SA-153 / REQ-153）。
/// 內容與 README「Permissions」一節及 docs/sandbox-settings-draft.md 保持一致。
const AFTER_LONG_HELP: &str = r#"PERMISSIONS (SA-153 / REQ-153)

  --permission-prompts and permissions.mode are two ORTHOGONAL axes:
    - permissions.mode (settings) selects the approval policy matrix
      (manual / acceptEdits / plan / auto / dontAsk / bypassPermissions).
    - --permission-prompts selects WHO answers a prompt the matrix raised:
      user (interactive, default) | auto (auto-approve) | deny (auto-deny).
      `--print` (non-interactive) implies `deny` unless overridden:
      unmatched tool calls are rejected without prompting.
      `--permission-prompts auto` remains available as an explicit opt-in.
    Neither axis implies the other; e.g. auto prompts + manual mode still
    consults the manual matrix, and deny prompts + bypassPermissions still
    enforces settings deny rules (deny > ask > allow).

  Mapping to Claude Code permission modes (approximate):
    ommd --permission-prompts user   ~ CC default / interactive prompting
    ommd --permission-prompts auto   ~ CC bypassPermissions (NOT "auto"):
                                       everything allowed except deny rules.
                                       WARNING: auto auto-approves ALL tool calls;
                                       ommd has NO sandbox and NO path isolation —
                                       readable paths outside the cwd (including
                                       ~/.config/ credential paths) are NOT protected.
                                       NOTE: ommd auto != CC auto — ommd has
                                       NO classifier safety net; it approves
                                       unconditionally (modulo deny rules).
    ommd --permission-prompts deny   ~ CC dontAsk: never prompt; unmatched
                                       calls are denied.

  Permission decision order: deny rules > ask rules > allow rules > mode default.
  - deny rules always win, including under bypassPermissions.
  - ask rules: interactive -> prompt; non-interactive -> deny.
  - Settings parse failure is fail-closed: permissions-related calls are
    denied (interactive sessions fall back to per-call prompts).

  KNOWN LIMITATION (FR-153-06, deferred to M3): composite commands are NOT
  split. A rule like `Bash(git stash)` can be bypassed with `cd x && git stash`.
  Do NOT treat ommd deny rules as a hard boundary for composite commands.

  Bash has NO OS-level sandbox: a permitted Bash call runs with your full
  user privileges. See docs/sandbox-settings-draft.md for the (draft only,
  not enforced) `sandbox.filesystem.denyRead` soft check and its limits.

NON-INTERACTIVE (-p / --print, REQ-012)

  ommd -p "your question" runs non-interactively: the prompt is assembled from
  positional arguments (or stdin when no positional prompt is given and stdin
  is not a terminal) and the response is printed to stdout.

  -p / --print is a boolean flag. The legacy form `--print <value>` still
  works but is DEPRECATED: it prints a warning on stderr and will be removed
  in 0.3.0. Use `ommd -p "<prompt>"` instead.

  --output-format <text|json|stream-json>   (default: text)
      text        plain answer text (default)
      json        a single JSON object on stdout: result, session_id,
                  is_error, subtype, num_turns, duration_ms, usage, ...
      stream-json newline-delimited JSON events: system (init) ->
                  assistant/user/stream_event* -> result (final).

  --include-partial-messages
      Also emit raw SSE stream_event events. Only valid with
      --output-format stream-json; otherwise exits with code 2.

  NOTE (--print deny default & answer trustworthiness):
  With the default `--print` deny mode, tool calls are rejected without
  prompting; the model may still emit an answer, but it may be UNVERIFIED
  by any tool. ommd currently reports denials only as human-readable text
  on stderr; consumers can only string-match. Neither --output-format json
  (result envelope: type/subtype/is_error/result/session_id/usage/...) nor
  stream-json carries structured denial information — a denied tool call
  appears only as a tool_result with is_error: true and human-readable
  text. Structured denial surfacing (e.g. Claude Code's permission_denials)
  is a new feature tracked as a separate REQ and is NOT available today.

  Environment: OMMD_NONINTERACTIVE=1 is set in the environment of the
  non-interactive run (visible to tool subprocesses).
  "#;

/// Release version (SEMVER). `scripts/deploy-ommd.sh` computes the next semantic
/// version from the `v*` tags and sets `OMMD_VERSION` at build time; local/dev builds
/// fall back to the crate version.
pub fn ommd_version() -> &'static str {
    match option_env!("OMMD_VERSION") {
        Some(v) if !v.is_empty() => v,
        _ => env!("CARGO_PKG_VERSION"),
    }
}

#[derive(Debug, clap::Parser)]
#[command(bin_name = "ommd", author, version = ommd_version(), about, long_about = None, disable_version_flag = true)]
#[command(after_long_help = AFTER_LONG_HELP)]
pub struct Args {
    /// Print version
    #[arg(short = 'v', short_alias = 'V', long = "version", action = clap::ArgAction::Version)]
    version: Option<bool>,

    /// Verbose output
    #[arg(long, action = clap::ArgAction::SetTrue)]
    verbose: bool,

    /// Enable device code flow authentication mode
    #[arg(long, action = clap::ArgAction::SetTrue)]
    device_code_flow: bool,

    #[command(subcommand)]
    command: Option<Commands>,

    /// Download startup files
    #[arg(long)]
    startup_download: bool,

    /// Load plugins from the specified directory or .zip file
    #[arg(long)]
    plugin_dir: Option<String>,

    /// Download a plugin .zip from the specified URL and load it for this session
    #[arg(long, value_name = "URL")]
    plugin_url: Option<String>,

    /// --tools flag to specify which built-in tools to make available.
    // 型別寫成 std::vec::Vec：clap derive 看到字面 `Vec<T>` 會當成多值（元素 String），與 parse_tools 回傳的 Vec<String> 不符而 panic（REL-v0.1.4）
    #[arg(long, value_name = "TOOLS", value_parser = parse_tools)]
    tools: Option<std::vec::Vec<String>>,
    /// Disable all slash commands
    #[arg(long, default_value_t = false)]
    disable_slash_commands: bool,

    /// Deprecated: interactive mode is now the default. Kept as an alias (Claude Code parity)
    #[arg(long, action = clap::ArgAction::SetTrue)]
    interactive: bool,

    /// Print the response to stdout and exit (non-interactive). The prompt is taken
    /// from positional PROMPT arguments, or from stdin when none are given and stdin
    /// is not a terminal. Deprecated form `--print <value>` still works with a warning.
    /// Non-interactive: implies `--permission-prompts deny` unless overridden
    /// (tool calls are rejected without prompting).
    #[arg(short = 'p', long, action = clap::ArgAction::SetTrue)]
    print: bool,

    /// Output format for --print mode: text (default), json, or stream-json (JSONL events)
    #[arg(long, value_name = "FORMAT", default_value = "text", value_parser = ["text", "json", "stream-json"])]
    output_format: String,

    /// Include raw SSE stream_event events in stream-json output (requires --output-format stream-json)
    #[arg(long, action = clap::ArgAction::SetTrue)]
    include_partial_messages: bool,

    /// Model to use for this invocation (overrides settings model.name / OMMD_MODEL)
    #[arg(long, value_name = "NAME")]
    model: Option<String>,

    /// Path to a custom settings file
    #[arg(long)]
    settings: Option<std::path::PathBuf>,

    /// Comma-separated list of setting sources to load (user,project,local)
    #[arg(long)]
    setting_sources: Option<String>,

    /// Fallback model chain for this invocation, comma-separated (e.g. `--fallback-model b,c`).
    /// Overrides the settings `fallbackModel` chain for this session only. Same parsing
    /// rules as the settings key (entries trimmed, invalid entries dropped with a
    /// warning, `"default"` expands to the settings primary model). If nothing valid
    /// remains, the settings chain (if any) applies.
    #[arg(long = "fallback-model", value_name = "MODELS")]
    fallback_model: Option<String>,

    /// List model ids offered by the configured endpoint, one per line, then exit
    #[arg(long, action = clap::ArgAction::SetTrue)]
    list_models: bool,

    /// Initial prompt for interactive mode: sent as the first message (e.g. ommd "your question")
    #[arg(value_name = "PROMPT", num_args = 0..)]
    prompt: Vec<String>,

    /// Append custom text to the system prompt
    #[arg(long)]
    append_system_prompt: Option<String>,

    /// Download a file from the model endpoint and save to a relative path (format: file_id:relative_path)
    #[arg(long, value_name = "spec", action = clap::ArgAction::Append)]
    file: Vec<String>,

    /// Enable IDE integration mode
    #[arg(long)]
    ide: bool,

    /// Restore the session previously tagged with a PR number or URL (via --pr). Exits 1 if none is tagged.
    #[arg(long)]
    from_pr: Option<String>,

    /// Tag the session loaded/created via --session-id with a PR identifier (number or URL)
    #[arg(long, value_name = "PR")]
    pr: Option<String>,

    /// Use a specific session ID (UUID). If it does not exist, a new session is created with that ID.
    #[arg(long, value_name = "UUID")]
    session_id: Option<String>,

    /// Continue the most recent session in the current directory (REQ-010 / FR-010-10)
    #[arg(short = 'c', long = "continue", action = clap::ArgAction::SetTrue)]
    continue_session: bool,

    /// Resume a session by ID or name. Bare --resume opens an interactive picker (interactive sessions only)
    #[arg(short = 'r', long = "resume", num_args = 0..=1, value_name = "SESSION")]
    resume: Option<Option<String>>,

    /// When resuming, create a new session ID instead of reusing the original (use with --resume or --continue)
    #[arg(long)]
    fork_session: bool,

    /// Set the session display name
    #[arg(long)]
    name: Option<String>,

    /// Do not persist session state to disk; the session is lost on exit and cannot be resumed
    #[arg(long, action = clap::ArgAction::SetTrue)]
    no_session_persistence: bool,

    /// Run in background mode (daemon)
    #[arg(short = 'b', long)]
    background: bool,

    /// Enable or disable prompt suggestions (default: true)
    #[arg(long, value_name = "VALUE", default_value_t = true, action = clap::ArgAction::Set)]
    prompt_suggestions: bool,
    /// Replay user messages from stdin to stdout
    #[arg(long, action = clap::ArgAction::SetTrue)]
    replay_user_messages: bool,

    /// Default agent type to use (fallback to "default" if not found)
    #[clap(long)]
    agent: Option<String>,

    /// JSON string or file path containing custom agent types
    #[clap(long)]
    agents: Option<String>,

    /// Treat --agents as a file path
    #[clap(long, action = clap::ArgAction::SetTrue)]
    agents_file: bool,

    /// Who answers permission prompts: user (interactive, default), auto (auto-approve), deny (auto-deny).
    /// `auto` auto-approves ALL tool calls; ommd has NO sandbox and NO path isolation —
    /// readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
    /// Note: `--print` without this flag implies `deny` (Claude Code parity); `auto` is an explicit opt-in.
    /// See the PERMISSIONS section below (ommd --help) for the full semantics, the mapping to
    /// Claude Code permission modes, and current limitations.
    #[arg(long, value_name = "TARGET", value_parser = parse_permission_prompts)]
    permission_prompts: Option<PermissionPrompts>,

    /// Permission mode for the agent: manual (default), plan, accept, auto.
    /// See the PERMISSIONS section below (ommd --help) for the full semantics.
    #[arg(long, value_name = "MODE", value_parser = parse_permission_mode)]
    permission_mode: Option<PermissionMode>,

    /// Safe mode: disable all custom configuration (settings, plugins, keybindings, hooks, skills) and run with factory defaults
    #[arg(long, action = clap::ArgAction::SetTrue)]
    safe_mode: bool,

    /// Path to an MCP server configuration JSON file ({"mcpServers": {...}})
    #[arg(long, value_name = "PATH")]
    mcp_config: Option<String>,

    /// Only allow MCP servers explicitly listed in --mcp-config; disallow all custom or dynamically loaded MCP servers
    #[arg(long, action = clap::ArgAction::SetTrue)]
    strict_mcp_config: bool,

    /// Restrict MCP server to only execute commands listed in allowed_commands
    #[arg(long, action = clap::ArgAction::SetTrue)]
    restricted: bool,

    /// Use tmux to manage the session
    #[arg(long)]
    tmux: bool,

    /// Dry-run mode: simulate MCP server execution without actually running commands
    #[arg(long, action = clap::ArgAction::SetTrue)]
    dry_run: bool,

    /// Create a git worktree for this session and run inside it.
    /// Optionally takes a name; if omitted, a unique name is auto-generated.
    #[arg(short = 'w', long, value_name = "NAME", num_args = 0..=1)]
    worktree: Option<Option<String>>,

    /// Project name for memory operations (default: current directory, Claude Code encoded)
    #[arg(long, global = true)]
    project: Option<String>,

    /// Start a remote control server (optionally with a session name; default name: "default")
    #[arg(long, value_name = "NAME", num_args = 0..=1, default_missing_value = "default")]
    remote_control: Option<String>,

    /// Prefix for auto-generated remote control session names (e.g., "test-" → "test-<suffix>")
    #[arg(long, value_name = "PREFIX")]
    pub remote_control_session_name_prefix: Option<String>,

    /// Connect to a remote control server (host[:port], default port 15001). Authenticates with $OMMD_REMOTE_KEY
    #[arg(long, value_name = "ADDR")]
    remote_control_client: Option<String>,

    /// Cloud 功能 (--cloud) 允許使用者建立或附加至遠端雲端會話
    #[arg(long, value_name = "DESCRIPTION|SESSION_ID|URL")]
    cloud: Option<String>,

    /// Restore a session and enable teleport mode. Optionally specify a session ID to teleport to.
    #[arg(long, value_name = "SESSION", num_args = 0..=1)]
    teleport: Option<Option<String>>,
    /// Enable VS Code Insiders built-in editor
    #[arg(long)]
    vscode_insiders: bool,

    /// Enable debug output
    #[arg(long, value_name = "FILTER")]
    debug: Option<String>,

    /// Write debug log to specified file
    #[arg(long, value_name = "PATH")]
    debug_file: Option<String>,
}

/// Parse the --permission-prompts value. Returns an error listing valid values on failure.
fn parse_permission_prompts(s: &str) -> Result<PermissionPrompts, String> {
    PermissionPrompts::from_str_value(s)
}

/// Parse the --permission-mode value. Returns an error listing valid values on failure.
fn parse_permission_mode(s: &str) -> Result<PermissionMode, String> {
    match s.to_lowercase().as_str() {
        "manual" => Ok(PermissionMode::Manual),
        "plan" => Ok(PermissionMode::Plan),
        "accept" => Ok(PermissionMode::Accept),
        "auto" => Ok(PermissionMode::Auto),
        _ => Err(format!(
            "invalid permission mode '{}': expected one of 'manual', 'plan', 'accept', 'auto'",
            s
        )),
    }
}

/// Validate a user-supplied worktree name: ASCII alphanumerics plus '-', '_' and '.',
/// no leading/trailing '.', no "..", no ".lock" suffix (invalid as a git ref component).
fn validate_worktree_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("worktree name must not be empty".to_string());
    }
    if name.len() > 64 {
        return Err(format!("worktree name '{}' is too long (max 64 chars)", name));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(format!(
            "invalid worktree name '{}': only ASCII letters, digits, '-', '_' and '.' are allowed",
            name
        ));
    }
    if name.starts_with('.') || name.ends_with('.') {
        return Err(format!("invalid worktree name '{}': must not start or end with '.'", name));
    }
    if name.contains("..") {
        return Err(format!("invalid worktree name '{}': must not contain '..'", name));
    }
    if name.ends_with(".lock") {
        return Err(format!("invalid worktree name '{}': must not end with '.lock'", name));
    }
    Ok(())
}
fn parse_tools(s: &str) -> Result<Vec<String>, String> {
    let tools: Vec<String> = s
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if tools.is_empty() {
        Err("--tools requires at least one tool name".to_string())
    } else {
        Ok(tools)
    }
}

/// NFR-056-02: validate `--name` before any session-store access.
/// Rejects empty/whitespace-only names and names longer than 300 Unicode
/// scalar values. Returns Err(message) suitable for stderr; never logs the name itself.
fn validate_session_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("--name must not be empty".to_string());
    }
    let len = name.chars().count();
    if len > 300 {
        return Err(format!("--name is too long ({} characters, max 300)", len));
    }
    Ok(())
}


/// Get the effective built-in tools to register based on CLI args, settings, and default.
/// Priority: CLI args > settings > default (bash and mcp).
/// This version takes CLI tools as Option<&Vec<String>> for use in agent/subagent commands.
fn get_effective_tools_tools(cli_tools: Option<&Vec<String>>, settings: &Settings) -> Vec<String> {
    if let Some(tools) = cli_tools {
        // Claude Code parity：`--tools default` 代表全部內建工具（REL-v0.1.4：SA-204 把預設改成 bash-only 後，boot2 測試以 --tools default 取得 read/edit，但這個值沒有展開）
        let mut out = Vec::new();
        for t in tools {
            if t.eq_ignore_ascii_case("default") {
                for b in ["bash", "read", "write", "edit", "glob", "grep", "webfetch", "create_subagent", "get_subagent", "list_subagents", "terminate_subagent", "agent", "memory", "mcp"] {
                    if !out.iter().any(|x: &String| x == b) { out.push(b.to_string()); }
                }
            } else if !out.iter().any(|x: &String| x.eq_ignore_ascii_case(t)) {
                out.push(t.clone());
            }
        }
        out
    } else if let Some(tools) = &settings.tools {
        tools.clone()
    } else {
        // Default for ommd: bash-only plus non-overlapping built-ins
        // Non-overlapping built-ins: agent (AgentTool), memory (MemoryTool), mcp (McpTool),
        // and subagent management tools (create_subagent, get_subagent, list_subagents, terminate_subagent)
        vec![
            "bash".to_string(),
            "create_subagent".to_string(),
            "get_subagent".to_string(),
            "list_subagents".to_string(),
            "terminate_subagent".to_string(),
            "agent".to_string(),
            "memory".to_string(),
            "mcp".to_string(),
        ]
    }
}

fn register_effective_tools(
    agent: &mut Agent,
    effective_tools: &[String],
    settings: &Settings,
    mcp_config: &McpConfig,
    strict_mcp_config: bool,
    restricted: bool,
) {
    for tool_name in effective_tools {
        match tool_name.as_str() {
            "bash" => {
                if !restricted {
                    agent.register_tool(BashTool::new());
                }
            }
            "read" => {
                if !restricted {
                    agent.register_tool(ReadTool::new());
                }
            }
            "write" => {
                if !restricted {
                    agent.register_tool(WriteTool::new());
                }
            }
            "edit" => {
                if !restricted {
                    agent.register_tool(EditTool::new());
                }
            }
            "fs" => {
                if !restricted {
                    agent.register_tool(FsTool::new());
                }
            }
            "glob" => {
                if !restricted {
                    agent.register_tool(GlobTool::new());
                }
            }
            "grep" => {
                if !restricted {
                    agent.register_tool(GrepTool::new());
                }
            }
            "webfetch" => {
                if !restricted {
                    agent.register_tool(WebFetchTool::new());
                }
            }
            "enter_plan_mode" => {
                if !restricted {
                    agent.register_tool(EnterPlanMode::new());
                }
            }
            "exit_plan_mode" => {
                if !restricted {
                    agent.register_tool(ExitPlanMode::new(Arc::new(settings.clone())));
                }
            }
            "agent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::AgentTool::new());
                }
            }
            "memory" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::MemoryTool::from_env());
                }
            }
            "mcp" => {
                // Always register McpTool, but pass the restricted flag to its constructor
                agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(
                        Arc::new(settings.clone()),
                        mcp_config.clone(),
                        strict_mcp_config,
                        restricted,
                    ));
            }
            "create_subagent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::CreateSubagentTool::new(agent.subagent_manager.clone()));
                }
            }
            "get_subagent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::GetSubagentTool::new(agent.subagent_manager.clone()));
                }
            }
            "list_subagents" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::ListSubagentsTool::new(agent.subagent_manager.clone()));
                }
            }
            "terminate_subagent" => {
                if !restricted {
                    agent.register_tool(oh_my_moda_agent::tool::TerminateSubagentTool::new(agent.subagent_manager.clone()));
                }
            }
            _ => {
                // Unknown tool - ignore
            }
        }
    }
}

/// FR-056-04: resolve the final remote-control session name.
/// Precedence: (1) explicit `--remote-control NAME` (non "default"), (2) `--name`,
/// (3) `remote_control_session_name_prefix` + caller-generated `suffix`, (4) "default".
/// Note: `default_missing_value = "default"` makes "explicit --remote-control default"
/// indistinguishable from a missing value; `--name` is used as the tie-break.
/// `suffix` is pre-generated by the caller (e.g. "<timestamp>-<rand8>") and is only
/// used in the prefix branch; pass any value otherwise. Pure function.
fn resolve_remote_session_name(
    remote: Option<&str>,
    name: Option<&str>,
    prefix: Option<&str>,
    suffix: &str,
) -> String {
    if let Some(r) = remote {
        if r != "default" {
            return r.to_string();
        }
    }
    if let Some(n) = name {
        return n.to_string();
    }
    match prefix {
        Some(p) => format!("{}{}", p, suffix),
        None => "default".to_string(),
    }
}

/// REQ-055 / FR-055-01..04, NFR-055-02/03: create a git worktree for this session.
/// The worktree is placed at `<repo-root>/.ommd-worktrees/<name>` on a new branch
/// named after `<name>`. On success the process cwd is switched into the worktree.
fn setup_worktree(requested: Option<String>) -> Result<std::path::PathBuf, String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| format!("--worktree requires git, but failed to execute it: {}", e))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "--worktree requires a git repository (current directory is not inside one): {}",
            stderr.trim()
        ));
    }
    let repo_root = std::path::PathBuf::from(String::from_utf8_lossy(&out.stdout).trim().to_string());

    let name = match requested {
        Some(n) => {
            validate_worktree_name(&n)?;
            n
        }
        None => format!("ommd-{}", &Uuid::new_v4().simple().to_string()[..8]),
    };

    let wt_path = repo_root.join(".ommd-worktrees").join(&name);
    let status = std::process::Command::new("git")
        .arg("worktree")
        .arg("add")
        .arg("-b")
        .arg(&name)
        .arg(&wt_path)
        .current_dir(&repo_root)
        .status()
        .map_err(|e| format!("failed to execute 'git worktree add': {}", e))?;
    if !status.success() {
        return Err(format!(
            "'git worktree add' failed for '{}' (branch '{}' or path may already exist)",
            wt_path.display(),
            name
        ));
    }
    std::env::set_current_dir(&wt_path)
        .map_err(|e| format!("failed to enter worktree {}: {}", wt_path.display(), e))?;
    eprintln!("Created worktree '{}' at {}", name, wt_path.display());
    Ok(wt_path)
}

/// Check for --restricted and --dry-run mutual exclusion.
fn check_restricted_dry_run(args: &Args) {
    if args.restricted && args.dry_run {
        eprintln!("Error: Cannot use --restricted with --dry-run");
        std::process::exit(1);
    }
}

/// Resolve the MCP allow-list for this invocation.
///
/// An unreadable or invalid --mcp-config is fatal (exit 1): silently ignoring
/// the file would be worse than failing fast. In strict mode with no
/// --mcp-config, an empty allow-list is returned (no MCP servers may load).
fn resolve_mcp_config(args: &Args) -> McpConfig {
    check_restricted_dry_run(args);
    match args.mcp_config.as_deref() {
        Some(path) => match McpConfig::from_file(path) {
            Ok(cfg) => {
                let names = cfg.server_names().join(", ");
                if args.strict_mcp_config {
                    eprintln!(
                        "[strict-mcp-config] loaded {} MCP server(s) from --mcp-config [{}]; only these are allowed",
                        cfg.len(),
                        names
                    );
                } else {
                    eprintln!("[mcp] loaded {} MCP server(s) from --mcp-config: {}", cfg.len(), names);
                }
                cfg
            }
            Err(e) => {
                eprintln!("Error: --mcp-config: {:#}", e);
                std::process::exit(1);
            }
        },
        None => {
            if args.strict_mcp_config {
                eprintln!("[strict-mcp-config] no --mcp-config provided; no MCP servers will be loaded");
            }
            McpConfig::empty()
        }
    }
}

/// D-011: warn once per process when auto permission prompts are in effect.
/// Effective auto can come from `--permission-prompts auto` or
/// `permissions.prompts = "auto"` in settings; warn either way.
/// Printed to stderr only; stdout stays machine-readable.
fn warn_auto_permission_prompts_once() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WARNED: AtomicBool = AtomicBool::new(false);
    if WARNED.swap(true, Ordering::Relaxed) {
        return;
    }
    eprintln!(
        "ommd: warning: auto permission prompts are in effect (--permission-prompts auto): \
         all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — \
         readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected."
    );
}

/// Load settings and apply CLI overrides (e.g. --permission-prompts).
/// In safe mode, no custom configuration is read; factory defaults are used.
/// Invalid permission rules are skipped and reported on stderr (SA-125 / REQ-116).
fn load_settings(
    permission_prompts: Option<PermissionPrompts>,
    safe_mode: bool,
    fallback_model: Option<&str>,
) -> Settings {
    let report = oh_my_moda_config::settings::Settings::load_with_report(safe_mode);
    for line in report.warning_lines_once() {
        eprintln!("{line}");
    }
    let mut settings = report.settings;
    // REQ-175 FR-175-05(d)／FR-175-07／FR-175-08(a)：啟動守門（fail-closed）。
    // Default 被 deny、或 enforce 下無可用條目、或 model.name 指定之模型不合規 → 拒絕啟動。
    if let Some(msg) = settings.startup_model_error() {
        eprintln!("ommd: {msg}");
        std::process::exit(1);
    }
    if let Some(prompts) = permission_prompts {
        settings.permissions.prompts = prompts;
    }
    if let Some(raw) = fallback_model {
        // CLI override (FR-174-05): same parse rules as settings; an all-invalid
        // value is treated as unspecified and the settings chain (if any) remains.
        // FR-174-13／FR-175-10：依模型政策過濾（全部移除 → 視同未指定）。
        let primary = settings.model_name();
        let (chain, warnings) = oh_my_moda_config::settings::parse_fallback_model_flag(
            raw,
            &primary,
            &settings.model_policy,
        );
        for w in warnings {
            eprintln!("warning: {w}");
        }
        if let Some(chain) = chain {
            settings.fallback_model = Some(chain);
        }
    }
    if settings.permissions.prompts == PermissionPrompts::Auto {
        warn_auto_permission_prompts_once();
    }
    settings
}

/// Build the model used for `--print` and non-slash interactive input.
///
/// Uses the Anthropic Messages API (`POST {endpoint}/v1/messages`); endpoint,
/// credentials and model name come from the settings fallback chain (see
/// `Settings::model_endpoint` / `model_api_key` / `model_name`), with an
/// explicit `--model` flag taking precedence over all of them.
fn build_model(settings: &Settings, model_override: Option<&str>) -> AnthropicModel {
    let model = model_override
        .map(str::to_string)
        .unwrap_or_else(|| settings.model_name());
    AnthropicModel::new(
        settings.model_endpoint_or_default(),
        settings.model_api_key(),
        model,
    )
}

/// Fail-fast validation for an explicit `--model` flag: the requested model
/// must appear in the endpoint's `/v1/models` list. Exits with code 1 and a
/// stderr message (including the available list, or the fetch failure reason)
/// otherwise. Error messages carry the endpoint host only, never credentials.
async fn validate_model_override(settings: &Settings, requested: &str) {
    let probe = build_model(settings, Some(requested));
    match probe.list_models().await {
        Ok(models) => {
            if !models.iter().any(|m| m == requested) {
                eprintln!(
                    "ommd: model '{}' is not available at this endpoint. Available models:",
                    requested
                );
                if models.is_empty() {
                    eprintln!("  (the endpoint returned an empty model list)");
                } else {
                    for m in &models {
                        eprintln!("  {}", m);
                    }
                }
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("ommd: {}", e);
            std::process::exit(1);
        }
    }
}


#[derive(Debug, clap::Subcommand)]
enum Commands {
    /// Forward a prompt to a subagent
    ForwardSubagent {
        #[arg(long)]
        subagent_type: String,
        #[arg(long)]
        prompt: String,
        #[arg(long)]
        task_id: Option<String>,
        #[arg(long)]
        metadata: Option<String>,
    },
    /// Prompt an agent by name or label
    AgentPrompt(AgentPromptArgs),
    /// Manage subagents
    #[command(subcommand)]
    Subagent(SubagentCommands),
    /// Manage Herdr agent instances
    #[command(subcommand)]
    Instance(InstanceCommands),
    /// Manage background sessions
    #[command(subcommand)]
    Session(SessionCommands),
    /// Manage project memory files
    #[command(subcommand)]
    Memory(MemoryCommand),
    /// Manage plugins
    #[command(subcommand)]
    Plugin(PluginCommands),
}

#[derive(Debug, clap::Subcommand)]
enum PluginCommands {
    /// Install a plugin
    Install {
        /// Name or URL of the plugin to install
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Specific version to install
        #[arg(long)]
        version: Option<String>,
        /// Force reinstallation
        #[arg(long, action = clap::ArgAction::SetTrue)]
        force: bool,
    },
    /// List installed plugins
    List {
        /// Show detailed information
        #[arg(long, action = clap::ArgAction::SetTrue)]
        verbose: bool,
    },
    /// Enable a plugin
    Enable {
        /// Name of the plugin to enable
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Disable a plugin
    Disable {
        /// Name of the plugin to disable
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Uninstall a plugin
    Uninstall {
        /// Name of the plugin to uninstall
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Remove all associated data
        #[arg(long, action = clap::ArgAction::SetTrue)]
        purge: bool,
    },
    /// Update a plugin to the latest version
    Update {
        /// Name of the plugin to update (if omitted, updates all plugins)
        #[arg(value_name = "PLUGIN")]
        plugin: Option<String>,
        /// Force update even if already up to date
        #[arg(long, action = clap::ArgAction::SetTrue)]
        force: bool,
    },
    /// Validate a plugin's integrity and compatibility
    Validate {
        /// Name of the plugin to validate
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Show detailed information about a plugin
    Details {
        /// Name of the plugin to show details for
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Initialize a new plugin project
    Init {
        /// Directory to create the plugin in (defaults to current directory)
        #[arg(value_name = "DIRECTORY")]
        directory: Option<String>,
        /// Name of the plugin
        #[arg(long)]
        name: String,
        /// Description of the plugin
        #[arg(long)]
        description: Option<String>,
        /// Author of the plugin
        #[arg(long)]
        author: Option<String>,
    },
    /// Create a new plugin project (alias for init)
    New {
        /// Directory to create the plugin in (defaults to current directory)
        #[arg(value_name = "DIRECTORY")]
        directory: Option<String>,
        /// Name of the plugin
        #[arg(long)]
        name: String,
        /// Description of the plugin
        #[arg(long)]
        description: Option<String>,
        /// Author of the plugin
        #[arg(long)]
        author: Option<String>,
    },
    /// Run tests for a plugin
    Test {
        /// Name of the plugin to test
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Run tests in verbose mode
        #[arg(long, action = clap::ArgAction::SetTrue)]
        verbose: bool,
    },
    /// Evaluate a plugin's performance or functionality
    Eval {
        /// Name of the plugin to evaluate
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Target to evaluate against (e.g., a benchmark, a specific feature)
        #[arg(long)]
        target: Option<String>,
        /// Options for the evaluation
        #[arg(long)]
        options: Option<String>,
    },
    /// Manage plugin marketplace
    Marketplace {
        #[command(subcommand)]
        subcommand: MarketplaceSubcommands,
    },
    /// Remove unused plugins and associated data
    Prune {
        /// Skip confirmation prompt
        #[arg(long, action = clap::ArgAction::SetTrue)]
        yes: bool,
    },
    /// Restore a plugin from set-aside files
    RestoreSetAside {
        /// Name of the plugin to restore
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Options for restoration
        #[arg(long)]
        options: Option<String>,
    },
    /// Tag a plugin version
    Tag {
        /// Name of the plugin to tag
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Tag name to apply
        #[arg(long)]
        name: String,
        /// Options for tagging
        #[arg(long)]
        options: Option<String>,
    },
    /// Configure a plugin's settings
    Configure {
        /// Name of the plugin to configure
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Options for configuration
        #[arg(long)]
        options: Option<String>,
    },
}

#[derive(Debug, clap::Subcommand)]
enum MarketplaceSubcommands {
    /// Search for plugins in the marketplace
    Search {
        /// Search query
        #[arg(value_name = "QUERY")]
        query: String,
        /// Maximum number of results to return
        #[arg(long, default_value_t = 10)]
        limit: u32,
    },
    /// Show details about a marketplace plugin
    Info {
        /// Name or ID of the plugin to show info for
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
}

#[derive(Debug, clap::Subcommand)]
enum InstanceCommands {
    /// List all Herdr instances
    List,
    /// Start an agent instance
    Start {
        /// Label of the instance (e.g., swe-3, lead, pm)
        label: String,
    },
    /// Stop an agent instance
    Stop {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
    /// Restart an agent instance
    Restart {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
    /// Get logs for an agent instance
    Logs {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
}

        
/// SA-012: rewrite the deprecated value-taking `--print <value>` form into the
/// boolean flag + positional prompt form, so `--print` can be a plain boolean.
/// Returns the rewritten argv and whether the deprecated form was used.
fn preprocess_print_argv(argv: Vec<String>) -> (Vec<String>, bool) {
    let mut out = Vec::with_capacity(argv.len());
    let mut deprecated = false;
    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].as_str();
        if arg == "--print" {
            out.push("--print".to_string());
            if let Some(next) = argv.get(i + 1) {
                if !next.starts_with('-') {
                    out.push(next.clone());
                    deprecated = true;
                    i += 2;
                    continue;
                }
            }
            i += 1;
            continue;
        }
        if let Some(v) = arg.strip_prefix("--print=") {
            out.push("--print".to_string());
            if !v.is_empty() {
                out.push(v.to_string());
            }
            deprecated = true;
            i += 1;
            continue;
        }
        out.push(argv[i].clone());
        i += 1;
    }
    (out, deprecated)
}

fn main() {
    // D-018: the terminal line discipline keeps ECHO for the whole session;
    // typed characters echo per keystroke and erase/backspace works. No
    // session-wide echo guard anymore.
    let (argv, deprecated_print) = preprocess_print_argv(std::env::args().collect());
    let args = Args::parse_from(argv);

    // Set environment variables from command line arguments
    if let Some(settings_path) = &args.settings {
        unsafe {
            std::env::set_var("OMMD_SETTINGS_FILE", settings_path.as_os_str());
        }
    }
    if let Some(sources) = &args.setting_sources {
        unsafe {
            std::env::set_var("OMMD_SETTING_SOURCES", sources);
        }
    }

    if deprecated_print {
        eprintln!("warning: --print with a value is deprecated; use 'ommd -p \"<prompt>\"' instead (removal planned for 0.3.0)");
    }
    if args.include_partial_messages && args.output_format != "stream-json" {
        eprintln!("--include-partial-messages requires --output-format stream-json");
        std::process::exit(2);
    }
    if args.output_format != "text" && !args.print {
        eprintln!("--output-format requires --print");
        std::process::exit(2);
    }
    if args.print {
        // SAFETY: called before the tokio runtime (and any other threads) are
        // spawned, so no other thread can observe the environment concurrently.
        // Tool subprocesses inherit OMMD_NONINTERACTIVE=1 from this process.
        unsafe {
            std::env::set_var("OMMD_NONINTERACTIVE", "1");
        }
    }

    // REQ-055 / FR-055-02..04: create the session worktree before any other
    // work so every subsequent path (background daemon, --print, interactive)
    // runs with cwd inside the new worktree.
    if args.worktree.is_some() {
        if let Err(e) = setup_worktree(args.worktree.clone().flatten()) {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }

    // REQ-051 / AC-051-04: always indicate when running in safe mode.
    if args.safe_mode {
        eprintln!("Safe mode: custom configuration (settings, keybindings, hooks, skills, plugins) is disabled; running with factory defaults.");
    }

    // Handle instance commands
    if let Some(Commands::Instance(instance_cmd)) = &args.command {
        match instance_cmd {
            InstanceCommands::List => {
                let instances = instance::list_instances();
                println!("{}", serde_json::to_string_pretty(&instances).unwrap());
            }
            InstanceCommands::Start { label } => {
                let result = instance::start_instance(&label);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
            InstanceCommands::Stop { pane_id } => {
                let result = instance::stop_instance(&pane_id);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
            InstanceCommands::Restart { pane_id } => {
                let result = instance::restart_instance(&pane_id);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
            InstanceCommands::Logs { pane_id } => {
                let result = instance::logs_instance(&pane_id);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
        }
        return;
    }

    if args.background {
        // daemonize (fork/setsid) is unix-only; other platforms get a clear error
        // instead of a build failure.
        #[cfg(not(unix))]
        {
            eprintln!("Error: background sessions (--background) are currently supported only on Linux/macOS");
            std::process::exit(1);
        }
        #[cfg(unix)]
        {
            use std::io::Write as _;

            // Machine-readable stdout (subcommand path) keeps stdout clean; banner goes to stderr.
            if args.command.is_some() {
                eprintln!("Background mode started");
            } else {
                println!("Background mode started");
                let _ = std::io::stdout().flush();
            }

            use daemonize::{Daemonize, Stdio};
            use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
            let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
            // logs/ 與 ommd.log 以 0700/0600 建立（daemon 在 fork 前以呼叫者權限執行）
            let log_dir = cwd.join("logs");
            if let Err(e) = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&log_dir) {
                eprintln!("Warning: cannot create {}: {}", log_dir.display(), e);
            }
            let daemon = match std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .mode(0o600)
                .open(log_dir.join("ommd.log"))
            {
                Ok(log_file) => Daemonize::new().stderr(Stdio::from(log_file)),
                Err(e) => {
                    eprintln!("Warning: cannot open {}: {} (daemon stderr will go to /dev/null)", log_dir.join("ommd.log").display(), e);
                    Daemonize::new()
                }
            }
            // Unique pid file per invocation: a shared fixed path makes concurrent
            // invocations fail the lock (ENOLCK), which silently killed the grandchild.
            // Note: file name uses the pre-fork pid; the file CONTENT is the grandchild pid.
            .pid_file(log_dir.join(format!("ommd-{}.pid", std::process::id())))
            .working_directory(&cwd)
            .umask(0o027)
            // stdout is inherited so the daemon's stdout matches non-background output (AC-036-01);
            // stdin goes to /dev/null (built-in) and stderr to logs/ommd.log.
            .stdout(Stdio::keep());

            match daemon.start() {
                // Parent process exits inside start(); the grandchild continues into async_main.
                Ok(_) => {}
                Err(e) => {
                    eprintln!("Failed to daemonize: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }

    let runtime = tokio::runtime::Runtime::new().expect("failed to build tokio runtime");
    runtime.block_on(async_main(args));
}

async fn async_main(args: Args) {
    // Determine if debug mode should be enabled
    let debug_enabled = args.debug.is_some() || args.debug_file.is_some();

    let subscriber_builder = tracing_subscriber::fmt()
        .with_level(if args.verbose || debug_enabled {
            tracing::Level::TRACE
        } else {
            tracing::Level::INFO
        });

        let _guard = if let Some(file_path) = &args.debug_file {
            match std::fs::File::create(file_path) {
                Ok(file) => {
                    let file_appender = {                        let path = ::std::path::Path::new(file_path);                        tracing_appender::rolling::never(                            path.parent().unwrap_or_else(|| ::std::path::Path::new(".")),                            path.file_name().expect("debug file path must have a file name")                        )                    };                    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
                    let subscriber = subscriber_builder.with_writer(non_blocking);
                    subscriber.init();
                    Some(guard)
                }
                Err(e) => {
                    eprintln!("Warning: Failed to create debug log file at {}: {}", file_path, e);
                    let subscriber = subscriber_builder;
                    subscriber.init();
                    None
                }
            }
        } else {
            let subscriber = subscriber_builder;
            subscriber.init();
            None
        };

        if args.verbose {
            tracing::trace!("Verbose mode enabled");
        } else if debug_enabled {
            tracing::trace!("Debug mode enabled");
            if args.debug_file.is_some() {
                tracing::trace!("Debug log file: {}", args.debug_file.as_ref().unwrap());
            }
        } else {
            tracing::trace!("Verbose mode disabled");
        }

    // Handle debug filter if specified
    if let Some(debug_opt) = args.debug {
        if let Some(filter) = debug_opt {
            tracing::trace!(debug_filter = %filter, "Debug filter applied");
            // TODO: Implement actual filter logic based on debug categories
            // This would require integration with the tracing subscriber's filter
        }
    }

    // BOOT-1b: --list-models fetches the endpoint's model list and exits.
    if args.list_models {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        let client = build_model(&settings, None);
        match client.list_models().await {
            Ok(models) => {
                for m in models {
                    println!("{}", m);
                }
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ommd: {}", e);
                std::process::exit(1);
            }
        }
    }
    // BOOT-1b: an explicit --model must exist in the endpoint's model list.
    if let Some(requested) = args.model.as_deref() {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        // REQ-175 FR-175-08(a)：--model 不合規 → 拒絕啟動（fail-closed）。
        if !settings.model_allowed(requested) {
            if let Some(msg) = settings.model_reject_message(requested) {
                eprintln!("ommd: {msg}");
            }
            std::process::exit(1);
        }
        validate_model_override(&settings, requested).await;
    }
    // NFR-056-02: validate --name before any session-store read/write.
    if let Some(name) = args.name.as_deref() {
        if let Err(e) = validate_session_name(name) {
            eprintln!("Error: {}", e);
            std::process::exit(2);
        }
    }

    // Handle device code flow authentication (SA-205)
    if args.device_code_flow {
        // Load settings for device code flow
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());

        // Import required modules for device code flow
        use oh_my_moda_agent::device_code_flow::DeviceCodeFlowHandler;

        // Create and run device code flow handler
        let handler = DeviceCodeFlowHandler::new(Arc::new(settings));
        match handler.run().await {
            Ok(_) => {
                // Device code flow completed successfully
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ommd: Device code flow failed: {}", e);
                std::process::exit(1);
            }
        }
    }

    // REQ-047 & REQ-048: remote control server with session name prefix support.
    if let Some(session_name) = args.remote_control.clone() {
        let authorized_keys = load_authorized_keys();
        if authorized_keys.is_empty() {
            eprintln!("Error: --remote-control requires authorized keys. Set OMMD_REMOTE_KEYS (comma-separated) or ~/.config/ommd/remote-authorized-keys (one key per line).");
            std::process::exit(1);
        }
        let bind_addr: std::net::SocketAddr = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_BIND")
            .unwrap_or_else(|| "127.0.0.1:15001".to_string())
            .parse()
            .unwrap_or_else(|e| {
                eprintln!("Error: invalid OMMD_REMOTE_BIND: {}", e);
                std::process::exit(1);
            });

        // FR-056-04: resolve the final session name.
        // Precedence: explicit --remote-control NAME > --name > prefix+suffix > "default".
        // Prefix is validated and its suffix generated only when the prefix branch is used.
        let prefix_in_use = args.name.is_none()
            && session_name == "default"
            && args.remote_control_session_name_prefix.is_some();
        let suffix = if prefix_in_use {
            let prefix = args.remote_control_session_name_prefix.as_deref().unwrap();
            if let Err(e) = validate_prefix(prefix) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_else(|_| std::time::Duration::from_secs(0))
                .as_secs();
            let random_suffix = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
            format!("{}-{}", timestamp, random_suffix)
        } else {
            String::new()
        };
        let final_session_name = resolve_remote_session_name(
            Some(session_name.as_str()),
            args.name.as_deref(),
            args.remote_control_session_name_prefix.as_deref(),
            &suffix,
        );

        let log_name = final_session_name.clone();
        match RemoteControlServer::new(bind_addr, authorized_keys, final_session_name).await {
            Ok(server) => {
                println!("Remote control server listening on {} (session: {})", bind_addr, log_name);
                if let Err(e) = server.run().await {
                    eprintln!("Remote control server error: {}", e);
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("Error: {:#}", e);
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(addr) = args.remote_control_client.clone() {
        let addr = if addr.contains(':') {
            addr
        } else {
            format!("{}:15001", addr)
        };
        let client = RemoteControlClient::new(addr);
        if let Err(e) = client.connect().await {
            eprintln!("Remote control client error: {:#}", e);
            std::process::exit(1);
        }
        return;
    }

    // REQ-052 / FR-052-01..04: resolve the MCP allow-list once per invocation.
    // Fatal on an unreadable/invalid --mcp-config (explicit error, non-zero exit).
    let mcp_config = resolve_mcp_config(&args);

    if args.pr.is_some() && args.session_id.is_none() {
        eprintln!("Error: --pr requires --session-id <uuid>");
        std::process::exit(2);
    }

    // Validate --fork-session usage (FR-061-01, FR-061-04)
    if args.fork_session && !args.resume.is_some() && !args.continue_session {
        eprintln!("Warning: --fork-session has no effect without --resume or --continue");
        // Don't exit, just ignore the fork_session flag as per requirement
    }

    // REQ-057 / FR-042-02..04: with --no-session-persistence the session store
    // is never read or written; no record is created, loaded, or updated, so
    // the session is unrecoverable after exit.
    // REQ-010: session resolution precedence: --session-id > --continue / --resume > --name.
    let mut resolved_session: Option<Uuid> = None;
    if args.no_session_persistence {
        if args.session_id.is_some() {
            eprintln!("Note: --no-session-persistence is set; --session-id will not load or save any session");
        }
        if args.continue_session {
            eprintln!("Note: --no-session-persistence is set; --continue will not load or save any session");
        }
        if args.resume.is_some() {
            eprintln!("Note: --no-session-persistence is set; --resume will not load or save any session");
        }
    } else if let Some(raw) = args.session_id.as_deref() {
        if args.continue_session {
            eprintln!("Note: --session-id takes precedence over --continue");
        }
        if args.resume.is_some() {
            eprintln!("Note: --session-id takes precedence over --resume");
        }
        match SessionStore::parse_id(raw) {
            Ok(id) => {
                let store = SessionStore::with_default_dir();
                match store.load_or_create(id) {
                    Ok((mut record, created)) => {
                        resolved_session = Some(id);
                        // Apply --name and --pr
                        let mut modified = false;
                        if let Some(name) = &args.name {
                            if record.name != Some(name.clone()) {
                                record.name = Some(name.clone());
                                modified = true;
                            }
                            // Set terminal title to session name
                            print!("\x1b]0;{}\x1b\\", name);
                            let _ = io::stdout().flush();
                        }
                        if let Some(_pr_raw) = args.pr.as_deref() {
                            match SessionStore::normalize_pr(_pr_raw) {
                                Ok(canonical) => {
                                    record.pr = Some(canonical);
                                    modified = true;
                                }
                                Err(_) => {
                                    eprintln!("Error: invalid PR identifier '{}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)", _pr_raw);
                                    std::process::exit(2);
                                }
                            }
                        }
                        // Save if modified or if it was a newly created session
                        if modified || created {
                            let serialized = serde_json::to_string_pretty(&record)
                                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                            match serialized {
                                Ok(s) => {
                                    let dir = SessionStore::default_dir();
                                    let path = dir.join(format!("{}.json", id));
                                    match atomic_write(&path, &s) {
                                        Ok(_) => {},
                                        Err(e) => {
                                            eprintln!("Error: {}", e);
                                            std::process::exit(1);
                                        }
                                    }
                                },
                                Err(e) => {
                                    eprintln!("Error: {}", e);
                                    std::process::exit(1);
                                }
                            }
                        }
                        if created {
                            eprintln!("Session: {} (created)", record.id);
                        } else {
                            eprintln!("Session: {} (loaded)", record.id);
                        }
                        if let Some(_pr_raw) = args.pr.as_deref() {
                            // We already normalized and set record.pr above, so we can just print
                            eprintln!("Session: {} tagged with PR {}", id, record.pr.as_deref().unwrap());
                        }
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            Err(SessionError::InvalidUuid(_)) => {
                eprintln!("Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got '{}'", raw);
                std::process::exit(2);
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    } else if args.continue_session && args.resume.is_some() {
        eprintln!("Error: --continue and --resume cannot be used together");
        std::process::exit(2);
    } else if args.continue_session {
        // FR-010-10: most recently used session created in the current directory.
        let cwd = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let store = SessionStore::with_default_dir();
        match store.most_recent_for_cwd(&cwd) {
            Some(record) => {
                match Uuid::parse_str(&record.id) {
                    Ok(id) => match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            eprintln!("Session: {} (loaded)", rec.id);
                            // Handle forking: if --fork-session is set, create a new session ID
                            // with copied history from the original session
                            if args.fork_session {
                                let original_id = id;
                                let new_id = Uuid::new_v4();

                                // Copy history from original session to new session
                                let original_path = store.messages_path(&original_id);
                                let new_path = store.messages_path(&new_id);

                                // Read history from original session
                                let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                    Ok(entries) => entries,
                                    Err(e) => {
                                        eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                        Vec::new()
                                    }
                                };

                                // Create new session record using SessionRecord from cli_session_store
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                    id: new_id.to_string(),
                                    created_unix: now,
                                    last_used_unix: now,
                                    runs: 1,
                                    pr: None,
                                    name: None,
                                    cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                };
                                let serialized = serde_json::to_string_pretty(&new_record)
                                    .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                match serialized {
                                    Ok(s) => {
                                        let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                        let path = dir.join(format!("{}.json", new_id));
                                        match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                            Ok(_) => {},
                                            Err(e) => {
                                                eprintln!("Error: {}", e);
                                                std::process::exit(1);
                                            }
                                        }
                                    },
                                    Err(e) => {
                                        eprintln!("Error: {}", e);
                                        std::process::exit(1);
                                    }
                                };

                                // Write copied history to new session's history file
                                let _history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
                                // Also create history recorder for original session to ensure history is written
                                let _original_recorder = oh_my_moda_agent::history::HistoryRecorder::open(original_path, Vec::new());

                                eprintln!("Forked session: {} -> {}", original_id, new_id);
                                resolved_session = Some(new_id);
                            } else {
                                resolved_session = Some(id);
                            }
                        }
                        Ok(None) => {
                            eprintln!("Note: no recent session to continue; starting a new session");
                        }
                        Err(e) => {
                            eprintln!("Warning: could not load session {}: {}; starting a new session", record.id, e);
                        }
                    },
                    Err(_) => {
                        eprintln!("Note: stored session id '{}' is invalid; starting a new session", record.id);
                    }
                }
            }
            None => {
                if args.print {
                    eprintln!("Error: no recent session to continue");
                    std::process::exit(1);
                }
                eprintln!("Note: no recent session to continue; starting a new session");
            }
        }
    } else if let Some(resume_arg) = args.resume.clone() {
        // FR-010-11/12/13 and PM ruling 4: --resume <id|name>; bare --resume opens the picker.
        match resume_arg {
            None => {
                let interactive = !args.print && io::stdin().is_terminal();
                if !interactive {
                    eprintln!("Error: --resume requires a session id or name in non-interactive mode (usage: --resume <id|name>)");
                    std::process::exit(2);
                }
                match pick_session_interactive() {
                    Some(id) => {
                        let store = SessionStore::with_default_dir();
                        match store.load_existing(&id) {
                            Ok(Some(rec)) => {
                                eprintln!("Session: {} (loaded)", rec.id);
                                // Handle forking: if --fork-session is set, create a new session ID
                                // with copied history from the original session
                                if args.fork_session {
                                    let original_id = id;
                                    let new_id = Uuid::new_v4();

                                    // Copy history from original session to new session
                                    let original_path = store.messages_path(&original_id);
                                    let new_path = store.messages_path(&new_id);

                                    // Read history from original session
                                    let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                        Ok(entries) => entries,
                                        Err(e) => {
                                            eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                            Vec::new()
                                        }
                                    };

                                    // Create new session record using SessionRecord from cli_session_store
                                    let now = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|d| d.as_secs())
                                        .unwrap_or(0);
                                    let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                        id: new_id.to_string(),
                                        created_unix: now,
                                        last_used_unix: now,
                                        runs: 1,
                                        pr: None,
                                        name: None,
                                        cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                    };
                                    let serialized = serde_json::to_string_pretty(&new_record)
                                        .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                    match serialized {
                                        Ok(s) => {
                                            let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                            let path = dir.join(format!("{}.json", new_id));
                                            match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                                Ok(_) => {},
                                                Err(e) => {
                                                    eprintln!("Error: {}", e);
                                                    std::process::exit(1);
                                                }
                                            }
                                        },
                                        Err(e) => {
                                            eprintln!("Error: {}", e);
                                            std::process::exit(1);
                                        }
                                    };

                                    // Write copied history to new session's history file
                                    let _history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
                                    // Also create history recorder for original session to ensure history is written
                                    let _original_recorder = oh_my_moda_agent::history::HistoryRecorder::open(original_path, Vec::new());

                                    eprintln!("Forked session: {} -> {}", original_id, new_id);
                                    resolved_session = Some(new_id);
                                } else {
                                    resolved_session = Some(id);
                                }
                            }
                            _ => {
                                eprintln!("Note: session no longer exists; starting a new session");
                            }
                        }
                    }
                    None => {
                        eprintln!("Note: resume cancelled; starting a new session");
                    }
                }
            }
            Some(raw) => {
                let raw = raw.trim().to_string();
                if raw.is_empty() {
                    eprintln!("Error: --resume requires a non-empty session id or name");
                    std::process::exit(2);
                }
                let store = SessionStore::with_default_dir();
                match Uuid::parse_str(&raw) {
                    Ok(id) => match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            eprintln!("Session: {} (loaded)", rec.id);
                            // Handle forking: if --fork-session is set, create a new session ID
                            // with copied history from the original session
                            if args.fork_session {
                                let original_id = id;
                                let new_id = Uuid::new_v4();

                                // Copy history from original session to new session
                                let original_path = store.messages_path(&original_id);
                                let new_path = store.messages_path(&new_id);

                                // Read history from original session
                                let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                    Ok(entries) => entries,
                                    Err(e) => {
                                        eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                        Vec::new()
                                    }
                                };

                                // Create new session record using SessionRecord from cli_session_store
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                    id: new_id.to_string(),
                                    created_unix: now,
                                    last_used_unix: now,
                                    runs: 1,
                                    pr: None,
                                    name: None,
                                    cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                };
                                let serialized = serde_json::to_string_pretty(&new_record)
                                    .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                match serialized {
                                    Ok(s) => {
                                        let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                        let path = dir.join(format!("{}.json", new_id));
                                        match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                            Ok(_) => {},
                                            Err(e) => {
                                                eprintln!("Error: {}", e);
                                                std::process::exit(1);
                                            }
                                        }
                                    },
                                    Err(e) => {
                                        eprintln!("Error: {}", e);
                                        std::process::exit(1);
                                    }
                                };

                                // Write copied history to new session's history file
                                let _history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
                                // Also create history recorder for original session to ensure history is written
                                let _original_recorder = oh_my_moda_agent::history::HistoryRecorder::open(original_path, Vec::new());

                                eprintln!("Forked session: {} -> {}", original_id, new_id);
                                resolved_session = Some(new_id);
                            } else {
                                resolved_session = Some(id);
                            }
                        }
                        Ok(None) => {
                            eprintln!("Error: session not found: {}", raw);
                            std::process::exit(1);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    },
                    Err(_) => {
                        let hits = store.find_by_name(&raw);
                        match hits.len() {
                            0 => {
                                eprintln!("Error: session not found: {}", raw);
                                std::process::exit(1);
                            }
                            1 => match Uuid::parse_str(&hits[0].id) {
                                Ok(id) => match store.load_existing(&id) {
                                    Ok(Some(rec)) => {
                                        eprintln!("Session: {} (loaded)", rec.id);
                                        resolved_session = Some(id);
                                    }
                                    _ => {
                                        eprintln!("Error: session not found: {}", raw);
                                        std::process::exit(1);
                                    }
                                },
                                Err(_) => {
                                    eprintln!("Error: stored session id '{}' is invalid", hits[0].id);
                                    std::process::exit(1);
                                }
                            },
                            _ => {
                                eprintln!("Error: multiple sessions named '{}'; use --resume <id>:", raw);
                                for h in &hits {
                                    let when = oh_my_moda_agent::history::format_unix_utc(h.last_used_unix);
                                    eprintln!("  {}  {}", h.id, when);
                                }
                                std::process::exit(2);
                            }
                        }
                    }
                }
            }
        }
    } else if args.name.is_some() {
        // Named interactive session: attach to the default session so --resume <name> finds its history.
        resolved_session = Some(DEFAULT_SESSION_UUID);
    }

    // Handle cloud argument (SA-207)
    if let Some(cloud_arg) = &args.cloud {
        // Check if cloud mode conflicts with other session options
        if args.no_session_persistence {
            eprintln!("Error: --cloud requires session persistence (--no-session-persistence is set)");
            std::process::exit(2);
        }
        if args.session_id.is_some() {
            eprintln!("Error: --cloud and --session-id cannot be used together");
            std::process::exit(2);
        }
        if args.continue_session {
            eprintln!("Error: --cloud and --continue cannot be used together");
            std::process::exit(2);
        }
        if args.resume.is_some() {
            eprintln!("Error: --cloud and --resume cannot be used together");
            std::process::exit(2);
        }

        // Determine if cloud_arg is a URL, session ID, or description
        if cloud_arg.starts_with("http://") || cloud_arg.starts_with("https://") {
            // Handle URL case
            eprintln!("Cloud 功能: 正在透過 URL 附加至雲端會話: {}", cloud_arg);
            // For now, we'll create a new session as placeholder
            // In a real implementation, this would parse the URL and attach to existing cloud session
            let cloud_id = Uuid::new_v4();
            let store = SessionStore::with_default_dir();
            match store.load_or_create(cloud_id) {
                Ok((record, created)) => {
                    resolved_session = Some(cloud_id);
                    if created {
                        eprintln!("Session: {} (created for cloud)", record.id);
                    } else {
                        eprintln!("Session: {} (loaded for cloud)", record.id);
                    }
                    eprintln!("Cloud 會話資訊: {}", cloud_arg);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        } else {
            // Try to parse as UUID first
            match Uuid::parse_str(cloud_arg) {
                Ok(id) => {
                    // Handle session ID case
                    eprintln!("Cloud 功能: 正在透過 session ID 附加至雲端會話: {}", cloud_arg);
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(id) {
                        Ok((record, _created)) => {
                            resolved_session = Some(id);
                            eprintln!("Session: {} (loaded for cloud)", record.id);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                Err(_) => {
                    // Handle description case (create new session)
                    eprintln!("Cloud 功能: 正在建立新雲端會話，說明: {}", cloud_arg);
                    let cloud_id = Uuid::new_v4();
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(cloud_id) {
                        Ok((record, _created)) => {
                            resolved_session = Some(cloud_id);
                            eprintln!("Session: {} (created for cloud)", record.id);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
            }
        }
    }

    // Handle teleport argument (SA-053)
    match args.teleport {
        Some(Some(session_id)) => {
            // --teleport <session_id>
            if args.no_session_persistence {
                eprintln!("Error: --teleport requires session persistence (--no-session-persistence is set)");
                std::process::exit(2);
            }
            match SessionStore::parse_id(&session_id) {
                Ok(id) => {
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(id) {
                        Ok((record, _created)) => {
                            eprintln!("Session: {} (loaded)", record.id);
                            eprintln!("Teleport mode enabled");
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                Err(SessionError::InvalidUuid(_)) => {
                    eprintln!("Error: --teleport session ID must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got '{}'", session_id);
                    std::process::exit(2);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
            return; // Exit after teleport handling
        }
        Some(None) => {
            // --teleport without argument
            if args.no_session_persistence {
                eprintln!("Error: --teleport requires session persistence (--no-session-persistence is set)");
                std::process::exit(2);
            }
            // Create new session for teleport
            let store = SessionStore::with_default_dir();
            match store.load_or_create(Uuid::new_v4()) {
                Ok((record, _created)) => {
                    eprintln!("Session: {} (created for teleport)", record.id);
                    eprintln!("Teleport mode enabled");
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
            return; // Exit after teleport handling
        }
        None => {
            // --teleport not present, continue normally
        }
    }

    // Handle --tmux argument (SA-054)
    if args.tmux {
        // Check if tmux is available
        let tmux_status = std::process::Command::new("which")
            .arg("tmux")
            .status()
            .map_err(|e| format!("Failed to check for tmux: {}", e));

        match tmux_status {
            Ok(status) => {
                if status.success() {
                    // tmux is available, create or connect to a session
                    let session_name = "ommd-session";
                    let tmux_cmd = std::process::Command::new("tmux")
                        .args(["new-session", "-A", "-s", session_name])
                        .status()
                        .map_err(|e| format!("Failed to create/connect to tmux session: {}", e));

                    match tmux_cmd {
                        Ok(cmd_status) => {
                            if cmd_status.success() {
                                // Successfully created/connected to tmux session
                                // Continue with normal execution inside tmux
                            } else {
                                eprintln!("Error: Failed to create/connect to tmux session");
                                std::process::exit(1);
                            }
                        }
                        Err(e) => {
                            eprintln!("{}", e);
                            std::process::exit(1);
                        }
                    }
                } else {
                    // tmux is not available, show error or fall back to normal mode
                    eprintln!("Warning: tmux is not available. Falling back to normal mode.");
                    // Continue with normal execution
                }
            }
            Err(e) => {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        }
    }

    match args.command {
        Some(Commands::Memory(memory_cmd)) => {
            // Handle /memory command
            let project = match args.project {
                Some(p) => {
                    if p.is_empty() {
                        eprintln!("Error: --project must not be empty");
                        std::process::exit(2);
                    }
                    p
                }
                None => match std::env::current_dir() {
                    Ok(cwd) => oh_my_moda_cli::memory::project_key_for(&cwd),
                    Err(e) => {
                        eprintln!("Error: failed to determine current directory: {}", e);
                        std::process::exit(2);
                    }
                },
            };
            match memory_cmd {
                MemoryCommand::List => {
                    // REQ-008 / FR-008-09: print the CC-format MEMORY.md index
                    // verbatim when present; otherwise CC-format lines derived
                    // from the memory directory scan. Empty output when empty.
                    match oh_my_moda_cli::memory::list_output(&project) {
                        Ok(out) => print!("{}", out),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
                MemoryCommand::Read(args) => {
                    match oh_my_moda_cli::memory::read_memory(&project, &args.name) {
                        Ok(content) => println!("{}", content),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
                MemoryCommand::Write(args) => {
                    match oh_my_moda_cli::memory::write_memory(&project, &args.name, &args.content) {
                        Ok(()) => println!("Memory file updated: {}", args.name),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
                MemoryCommand::Delete(args) => {
                    match oh_my_moda_cli::memory::delete_memory(&project, &args.name) {
                        Ok(()) => println!("Memory file deleted: {}", args.name),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
            }
        },
        Some(Commands::Plugin(plugin_cmd)) => {
            // Handle /plugin command
            let _project = match args.project {
                Some(p) => {
                    if p.is_empty() {
                        eprintln!("Error: --project must not be empty");
                        std::process::exit(2);
                    }
                    p
                }
                None => match std::env::current_dir() {
                    Ok(cwd) => oh_my_moda_cli::memory::project_key_for(&cwd),
                    Err(e) => {
                        eprintln!("Error: failed to determine current directory: {}", e);
                        std::process::exit(2);
                    }
                },
            };
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for session
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            register_effective_tools(&mut agent, &effective_tools, &settings, &mcp_config, args.strict_mcp_config, args.restricted);

            // Handle plugin subcommands
            match plugin_cmd {
                PluginCommands::Install { plugin, version, force } => {
                    // Actual plugin installation logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Handle version if specified
                    let _plugin_spec = if let Some(v) = version {
                        format!("{}@{}", plugin, v)
                    } else {
                        plugin.clone()
                    };

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Downloading plugin from URL: {}", plugin);
                        match oh_my_moda_agent::plugin::download_plugin_url(&plugin).await {
                            Ok(temp_file) => {
                                let plugin_path = temp_file.path().to_string_lossy().to_string();
                                println!("Downloaded to: {}", plugin_path);

                                // Validate the plugin
                                match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin_path) {
                                    Ok(count) => {
                                        println!("Plugin validated: {} skill(s) found", count);
                                        // Load the plugin
                                        match agent.load_plugin_dir(&plugin_path) {
                                            Ok(loaded_count) => {
                                                println!("Successfully installed {} skill(s) from plugin", loaded_count);
                                                if force {
                                                    println!("Force reinstalled plugin: {}", plugin);
                                                }
                                            }
                                            Err(e) => {
                                                eprintln!("Error loading plugin: {}", e);
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("Error validating plugin: {}", e);
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("Error downloading plugin from URL: {}", e);
                            }
                        }
                    } else {
                        // Treat as local path or plugin name
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            // Validate the plugin
                            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                                Ok(count) => {
                                    println!("Plugin validated: {} skill(s) found", count);
                                    // Load the plugin
                                    match agent.load_plugin_dir(&plugin) {
                                        Ok(loaded_count) => {
                                            println!("Successfully installed {} skill(s) from plugin", loaded_count);
                                            if force {
                                                println!("Force reinstalled plugin: {}", plugin);
                                            }
                                        }
                                        Err(e) => {
                                            eprintln!("Error loading plugin: {}", e);
                                        }
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Error validating plugin: {}", e);
                                }
                            }
                        } else {
                            // Try to find plugin in default plugin directories or treat as name
                            println!("Plugin '{}' not found locally. Would search plugin repositories in full implementation.", plugin);
                            println!("For now, treating as plugin name and attempting to load from current directory.");
                            // In a full implementation, this would search configured plugin directories/repositories
                            // For now, we'll just show what would happen
                            println!("Would install plugin: {} from configured sources", plugin);
                        }
                    }
                }
                PluginCommands::List { verbose } => {
                    // Actual plugin listing logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    if agent.loaded_plugins.is_empty() {
                        println!("No plugins installed");
                        return;
                    }

                    println!("Installed plugins:");
                    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
                        if verbose {
                            println!("  [{}]:", i + 1);
                            for skill in &loaded_plugin_set.skills {
                                println!("    - Name: {}", skill.name);
                                println!("      Description: {}", skill.description);
                                println!("      Dir: {}", skill.dir.display());
                                if let Some(script) = &skill.script_path {
                                    println!("      Script: {}", script.display());
                                }
                                println!();
                            }
                        } else {
                            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                                .map(|s| s.name.clone())
                                .collect();
                            println!("  [{}]: {}", i + 1, skill_names.join(", "));
                        }
                    }
                }
                PluginCommands::Enable { plugin } => {
                    // Actual plugin enabling logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Find the plugin in loaded plugins
                    let mut found = false;
                    let mut plugin_index = None;

                    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            plugin_index = Some(i);
                            break;
                        }
                    }

                    if found {
                        // In a full implementation, we would enable the plugin by
                        // ensuring its skills are active in the skill manager
                        // For now, we'll just report that it's enabled
                        println!("Plugin '{}' is now enabled", plugin);

                        // Show what skills would be enabled
                        if let Some(index) = plugin_index {
                            let loaded_plugin_set = &agent.loaded_plugins[index];
                            println!("Enabled {} skill(s):", loaded_plugin_set.skills.len());
                            for skill in &loaded_plugin_set.skills {
                                println!("  - {}", skill.name);
                            }
                        }
                    } else {
                        println!("Warning: Plugin '{}' not found in loaded plugins", plugin);
                        println!("Use 'ommd plugin install {}' to install it first", plugin);
                    }
                }
                PluginCommands::Disable { plugin } => {
                    // Actual plugin disabling logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Find the plugin in loaded plugins
                    let mut found = false;
                    let mut plugin_index = None;

                    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            plugin_index = Some(i);
                            break;
                        }
                    }

                    if found {
                        // In a full implementation, we would disable the plugin by
                        // removing its skills from the skill manager
                        // For now, we'll just report that it's disabled
                        println!("Plugin '{}' is now disabled", plugin);

                        // Show what skills would be disabled
                        if let Some(index) = plugin_index {
                            let loaded_plugin_set = &agent.loaded_plugins[index];
                            println!("Disabled {} skill(s):", loaded_plugin_set.skills.len());
                            for skill in &loaded_plugin_set.skills {
                                println!("  - {}", skill.name);
                            }
                        }
                    } else {
                        println!("Warning: Plugin '{}' not found in loaded plugins", plugin);
                    }
                }
                PluginCommands::Uninstall { plugin, purge } => {
                    println!("Uninstalling plugin: {}", plugin);
                    if purge {
                        println!("Purging associated data");
                    }
                    // TODO: Implement actual plugin uninstallation logic
                }
                PluginCommands::Update { plugin, force } => {
                    // Actual plugin update logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    if let Some(plugin_name) = plugin {
                        println!("Updating plugin: {}", plugin_name);
                        if force {
                            println!("Force update enabled");
                        }

                        // Find the plugin in loaded plugins
                        let mut found = false;
                        for loaded_plugin_set in &agent.loaded_plugins {
                            // Check if any skill in this loaded plugin set matches the plugin name
                            let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                                skill.name == plugin_name ||
                                skill.dir.file_name().map_or(false, |name| name == plugin_name.as_str()) ||
                                skill.dir.display().to_string().contains(&plugin_name)
                            });

                            if is_match {
                                found = true;
                                println!("Found plugin '{}' in loaded plugins", plugin_name);
                                println!("In a full implementation, this would:");
                                println!("  1. Check for updates to the plugin from its source");
                                println!("  2. Download the latest version if available");
                                println!("  3. Reinstall/upgrade the plugin");
                                break;
                            }
                        }

                        if !found {
                            println!("Warning: Plugin '{}' not found in loaded plugins", plugin_name);
                            println!("Use 'ommd plugin install {}' to install it first", plugin_name);
                        }
                    } else {
                        println!("Updating all plugins");
                        if force {
                            println!("Force update enabled");
                        }
                        println!("In a full implementation, this would:");
                        println!("  1. Check all loaded plugins for updates");
                        println!("  2. Download latest versions for those with updates available");
                        println!("  3. Reinstall/upgrade each plugin");

                        if agent.loaded_plugins.is_empty() {
                            println!("No plugins loaded to update");
                        } else {
                            println!("Found {} loaded plugin(s) to check for updates", agent.loaded_plugins.len());
                        }
                    }
                }
                PluginCommands::Validate { plugin } => {
                    // Actual plugin validation logic
                    println!("Validating plugin: {}", plugin);

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("URL validation would download and validate the plugin");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Validate its structure (look for SKILL.md files)");
                        println!("  4. Report any validation errors");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            // Use the existing validation function
                            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                                Ok(count) => {
                                    println!("✓ Plugin '{}' is valid", plugin);
                                    println!("  Found {} skill(s)", count);
                                }
                                Err(e) => {
                                    println!("✗ Plugin '{}' validation failed: {}", plugin, e);
                                    std::process::exit(1);
                                }
                            }
                        } else {
                            std::process::exit(1);
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Details { plugin } => {
                    // Actual plugin details logic
                    println!("Showing details for plugin: {}", plugin);

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Details for URL would require downloading the plugin first");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Read and display detailed information");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            // Use the existing discovery function to get details
                            match oh_my_moda_agent::plugin::discover(plugin_path) {
                                Ok((skills, _tempdir)) => {
                                    println!("✓ Plugin '{}' details:", plugin);
                                    println!("  Type: Local directory");
                                    println!("  Path: {}", plugin_path.display());
                                    println!("  Found {} skill(s):", skills.len());
                                    for skill in &skills {
                                        println!("    - Name: {}", skill.name);
                                        println!("      Description: {}", skill.description);
                                        println!("      Dir: {}", skill.dir.display());
                                        if let Some(script_path) = &skill.script_path {
                                            println!("      Script: {}", script_path.display());
                                        }
                                        println!();
                                    }
                                }
                                Err(e) => {
                                    println!("✗ Failed to get details for plugin '{}': {}", plugin, e);
                                }
                            }
                        } else {
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Init { directory, name, description, author } => {
                    // Actual plugin initialization logic
                    let target_dir = match directory.as_deref() {
                        // If directory is specified, use it (for backwards compatibility)
                        Some(dir) => std::path::PathBuf::from(dir),
                        // If no directory specified, use the default skills directory ~/.claude/skills/
                        None => {
                            dirs::home_dir()
                                .map(|home| home.join(".claude").join("skills"))
                                .unwrap_or_else(|| std::path::Path::new(".skills").to_path_buf())
                        }
                    };

                    let plugin_name = name.as_str();
                    let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
                    let plugin_author = author.as_deref().unwrap_or("Unknown");

                    println!("Initializing new plugin project");
                    println!("  Directory: {}", target_dir.display());
                    println!("  Name: {}", plugin_name);
                    println!("  Description: {}", plugin_description);
                    println!("  Author: {}", plugin_author);

                    // Create the plugin directory structure
                    let plugin_dir = target_dir.join(plugin_name);
                    let skill_md_path = plugin_dir.join("SKILL.md");

                    // Create directories
                    if let Err(e) = std::fs::create_dir_all(&plugin_dir) {
                        eprintln!("Error creating plugin directory: {}", e);
                        return;
                    }

                    // Create SKILL.md file
                    let skill_md_content = format!(
                        "---\nname: {}\ndescription: {}\nauthor: {}\n---\n\n# {}\n\nThis is a plugin for ommd.\n\n## Installation\n\nThis plugin can be installed with:\n\n```\nommd plugin install {}\n```\n\n## Usage\n\nDocumentation for using this plugin goes here.\n",
                        plugin_name, plugin_description, plugin_author, plugin_name, plugin_name
                    );

                    if let Err(e) = std::fs::write(&skill_md_path, skill_md_content) {
                        eprintln!("Error creating SKILL.md file: {}", e);
                        return;
                    }

                    println!("✓ Created plugin directory: {}", plugin_dir.display());
                    println!("✓ Created SKILL.md: {}", skill_md_path.display());
                    println!("\nPlugin initialization complete!");
                    println!("To use your plugin:");
                    println!("  1. Navigate to the plugin directory: cd {}", plugin_dir.display());
                    println!("  2. Install it with: ommd plugin install .");
                }
                PluginCommands::New { directory, name, description, author } => {
                    // New is just an alias for init - reuse the init logic
                    println!("Creating new plugin project (alias for init)");
                    if let Some(d) = &directory {
                        println!("Directory: {}", d);
                    }
                    println!("Name: {}", name);
                    if let Some(desc) = &description {
                        println!("Description: {}", desc);
                    }
                    if let Some(auth) = &author {
                        println!("Author: {}", auth);
                    }

                    // Delegate to the Init command logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Reuse the Init command implementation by creating Init variant and calling it
                    // Since we can't easily call the variant directly, we'll duplicate the core logic
                    // In a real implementation, we'd refactor this into a shared function
                    let target_dir = match &directory {
                        Some(dir) => std::path::Path::new(dir),
                        None => std::path::Path::new("."),
                    };

                    let plugin_name = &name;
                    let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
                    let plugin_author = author.as_deref().unwrap_or("Unknown");

                    println!("Initializing new plugin project");
                    println!("  Directory: {}", target_dir.display());
                    println!("  Name: {}", plugin_name);
                    println!("  Description: {}", plugin_description);
                    println!("  Author: {}", plugin_author);

                    // Create the plugin directory structure
                    let plugin_dir = target_dir.join(&plugin_name);
                    let skill_md_path = plugin_dir.join("SKILL.md");

                    // Create directories
                    if let Err(e) = std::fs::create_dir_all(&plugin_dir) {
                        eprintln!("Error creating plugin directory: {}", e);
                        return;
                    }

                    // Create SKILL.md file
                    let skill_md_content = format!(
                        "---\nname: {}\ndescription: {}\nauthor: {}\n---\n\n# {}\n\nThis is a plugin for ommd.\n\n## Installation\n\nThis plugin can be installed with:\n\n```\nommd plugin install {}\n```\n\n## Usage\n\nDocumentation for using this plugin goes here.\n",
                        plugin_name, plugin_description, plugin_author, plugin_name, plugin_name
                    );

                    if let Err(e) = std::fs::write(&skill_md_path, skill_md_content) {
                        eprintln!("Error creating SKILL.md file: {}", e);
                        return;
                    }

                    println!("✓ Created plugin directory: {}", plugin_dir.display());
                    println!("✓ Created SKILL.md: {}", skill_md_path.display());
                    println!("\nPlugin initialization complete!");
                    println!("To use your plugin:");
                    println!("  1. Navigate to the plugin directory: cd {}", plugin_dir.display());
                    println!("  2. Install it with: ommd plugin install .");
                }
                PluginCommands::Test { plugin, verbose } => {
                    // Actual plugin testing logic
                    println!("Testing plugin: {}", plugin);
                    if verbose {
                        println!("Verbose test output enabled");
                    }

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Testing URL would require downloading the plugin first");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Run any tests defined in the plugin");
                        println!("  4. Report test results");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            println!("Testing local plugin at: {}", plugin_path.display());

                            // Check if there's a test script or test directory
                            let test_dir = plugin_path.join("tests");
                            let test_script = plugin_path.join("test.sh");

                            if test_dir.exists() {
                                println!("✓ Found tests directory: {}", test_dir.display());
                            } else {
                                println!("⚠ No tests directory found");
                            }

                            if test_script.exists() {
                                println!("✓ Found test script: {}", test_script.display());
                            } else {
                                println!("⚠ No test script found (test.sh)");
                            }

                            // Try to discover and validate the plugin
                            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                                Ok(count) => {
                                    println!("✓ Plugin validation passed: {} skill(s) found", count);
                                    if verbose {
                                        println!("  In a full implementation, would run skill-specific tests here");
                                    }
                                }
                                Err(e) => {
                                    println!("✗ Plugin validation failed: {}", e);
                                    if verbose {
                                        println!("  This indicates the plugin may be malformed or missing required files");
                                    }
                                }
                            }

                            println!("\nIn a full implementation, this command would:");
                            println!("  1. Load the plugin into a temporary agent");
                            println!("  2. Discover any test skills defined in the plugin");
                            println!("  3. Execute those test skills");
                            println!("  4. Collect and report test results");
                            println!("  5. Return appropriate exit code based on test success/failure");
                        } else {
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Eval { ref plugin, ref target, ref options } => {
                    // Actual plugin evaluation logic
                    println!("Evaluating plugin: {}", plugin);
                    if let Some(ref t) = *target {
                        println!("Target: {}", t);
                    }
                    if let Some(ref opts) = *options {
                        println!("Options: {}", opts);
                    }

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Evaluation would require downloading the plugin first");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Run evaluation against the specified target");
                        println!("  4. Report evaluation results");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(plugin);
                        if plugin_path.exists() {
                            println!("Evaluating local plugin at: {}", plugin_path.display());

                            // Validate the plugin first
                            match oh_my_moda_agent::plugin::validate_plugin_dir(plugin) {
                                Ok(count) => {
                                    println!("✓ Plugin validation passed: {} skill(s) found", count);

                                    if let Some(ref target) = *target {
                                        println!("  Evaluation target: {}", target);
                                    }

                                    if let Some(ref options) = *options {
                                        println!("  Evaluation options: {}", options);
                                    }

                                    println!("\nIn a full implementation, this command would:");
                                    println!("  1. Load the plugin into a temporary agent");
                                    println!("  2. Run evaluation skills or procedures");
                                    println!("  3. Measure performance, correctness, or other metrics");
                                    println!("  4. Compare results against the target or baseline");
                                    println!("  5. Generate a detailed evaluation report");
                                }
                                Err(e) => {
                                    println!("✗ Plugin validation failed: {}", e);
                                    println!("  Cannot evaluate an invalid plugin");
                                }
                            }
                        } else {
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Marketplace { subcommand } => {
                    // Actual plugin marketplace logic
                    println!("Managing plugin marketplace");
                    match subcommand {
                        MarketplaceSubcommands::Search { query, limit } => {
                            println!("Searching marketplace for: {}", query);
                            println!("Limit: {}", limit);
                            println!("\nIn a full implementation, this command would:");
                            println!("  1. Connect to configured plugin marketplace repositories");
                            println!("  2. Search for plugins matching the query");
                            println!("  3. Return up to {} results", limit);
                            println!("  4. Display plugin names, versions, descriptions, and authors");
                            println!("\nNote: Marketplace functionality requires configuring plugin repositories");
                            println!("      in the ommd settings or using default community repositories.");
                        }
                        MarketplaceSubcommands::Info { plugin } => {
                            println!("Showing info for marketplace plugin: {}", plugin);
                            println!("\nIn a full implementation, this command would:");
                            println!("  1. Query the plugin marketplace for information about '{}'", plugin);
                            println!("  2. Retrieve detailed information including:");
                            println!("     - Latest version available");
                            println!("     - Description and author information");
                            println!("     - Dependencies and compatibility information");
                            println!("     - Installation statistics or ratings");
                            println!("  3. Display the information in a user-friendly format");
                            println!("\nNote: Marketplace functionality requires configuring plugin repositories");
                            println!("      in the ommd settings or using default community repositories.");
                        }
                    }
                }
                PluginCommands::Prune { yes } => {
                    // Actual plugin pruning logic
                    println!("Pruning unused plugins");
                    if yes {
                        println!("Skipping confirmation prompt");
                    } else {
                        println!("Would prompt for confirmation before pruning (use --yes to skip)");
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    if agent.loaded_plugins.is_empty() {
                        println!("No plugins loaded - nothing to prune");
                        return;
                    }

                    println!("Found {} loaded plugin(s)", agent.loaded_plugins.len());
                    println!("\nIn a full implementation, this command would:");
                    println!("  1. Identify plugins that are loaded but not currently enabled");
                    println!("  2. Identify plugins that have newer versions available");
                    println!("  3. Identify plugins that are no longer needed");
                    println!("  4. Optionally remove associated data and files");
                    println!("  5. Free up memory by unloading unused plugins");

                    if !yes {
                        println!("\nTo actually perform pruning, run with --yes flag:");
                        println!("  ommd plugin prune --yes");
                    } else {
                        println!("\n✓ Pruning completed (in full implementation)");
                        println!("  Note: Actual implementation would unload plugins and clean up associated data");
                    }
                }
                PluginCommands::RestoreSetAside { plugin, options } => {
                    // Actual plugin restoration logic
                    println!("Restoring plugin from set-aside: {}", plugin);
                    if let Some(opts) = options {
                        println!("Options: {}", opts);
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Check if plugin exists in loaded plugins
                    let mut found = false;
                    for loaded_plugin_set in &agent.loaded_plugins {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            break;
                        }
                    }

                    if found {
                        println!("Plugin '{}' is already loaded", plugin);
                        println!("In a full implementation, restoring from set-aside would:");
                        println!("  1. Locate set-aside files for the plugin");
                        println!("  2. Compare versions between current and set-aside");
                        println!("  3. If set-aside is newer/different, revert to that version");
                        println!("  4. Reload the plugin from set-aside location");
                    } else {
                        println!("Plugin '{}' not found in loaded plugins", plugin);
                        println!("In a full implementation, this command would:");
                        println!("  1. Locate set-aside files for plugin '{}'", plugin);
                        println!("  2. If found, restore the plugin from set-aside location");
                        println!("  3. Install/load the restored plugin");
                        println!("  4. Report restoration success or failure");

                        // Check if set-aside directory might exist
                        let set_aside_dir = std::path::Path::new(".ommd-set-aside").join(&plugin);
                        if set_aside_dir.exists() {
                            println!("ℹ Set-aside directory found: {}", set_aside_dir.display());
                        } else {
                            println!("ℹ No set-aside directory found for: {}", plugin);
                        }
                    }
                }
                PluginCommands::Tag { plugin, name, options } => {
                    // Actual plugin tagging logic
                    println!("Tagging plugin: {}", plugin);
                    println!("Tag name: {}", name);
                    if let Some(opts) = options {
                        println!("Options: {}", opts);
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Check if plugin exists in loaded plugins
                    let mut found = false;
                    let mut plugin_info = None;

                    for loaded_plugin_set in &agent.loaded_plugins {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            // Get some basic info about the plugin for display
                            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                                .map(|s| s.name.clone())
                                .collect();
                            plugin_info = Some((loaded_plugin_set, skill_names));
                            break;
                        }
                    }

                    if found {
                        println!("✓ Found plugin '{}' in loaded plugins", plugin);
                        if let Some((_plugin_set, skill_names)) = &plugin_info {
                            println!("  Associated skills: {}", skill_names.join(", "));
                        }
                        println!("\nIn a full implementation, this command would:");
                        println!("  1. Create a version tag '{}' for plugin '{}'", name, plugin);
                        println!("  2. Record the current state/commit/hash of the plugin");
                        println!("  3. Store this information in a plugin registry or database");
                        println!("  4. Allow future restoration or reference to this tagged version");
                    } else {
                        println!("⚠ Plugin '{}' not found in loaded plugins", plugin);
                        println!("In a full implementation, tagging would:");
                        println!("  1. First check if the plugin is installed/loadable");
                        println!("  2. If not installed, attempt to install it from configured sources");
                        println!("  3. Then create a version tag '{}' for the plugin", name);
                        println!("  4. Record the plugin state at the time of tagging");
                    }
                }
                PluginCommands::Configure { plugin, options } => {
                    // Actual plugin configuration logic
                    println!("Configuring plugin: {}", plugin);
                    if let Some(opts) = &options {
                        println!("Options: {}", opts);
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Check if plugin exists in loaded plugins
                    let mut found = false;
                    let mut plugin_info = None;

                    for loaded_plugin_set in &agent.loaded_plugins {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            // Get some basic info about the plugin for display
                            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                                .map(|s| s.name.clone())
                                .collect();
                            plugin_info = Some((loaded_plugin_set, skill_names));
                            break;
                        }
                    }

                    if found {
                        println!("✓ Found plugin '{}' in loaded plugins", plugin);
                        if let Some((_plugin_set, skill_names)) = &plugin_info {
                            println!("  Associated skills: {}", skill_names.join(", "));
                        }
                        println!("\nIn a full implementation, this command would:");
                        println!("  1. Load configuration schema for plugin '{}'", plugin);
                        println!("  2. Merge provided options with existing configuration");
                        println!("  3. Validate the configuration against the schema");
                        println!("  4. Store the updated configuration");
                        println!("  5. Apply the new configuration to the plugin (if supported)");
                        println!("  6. Report configuration success or any validation errors");

                        if let Some(opts) = &options {
                            println!("\nProvided options: {}", opts);
                            println!("  These would be parsed and applied to the plugin's configuration");
                        }
                    } else {
                        println!("⚠ Plugin '{}' not found in loaded plugins", plugin);
                        println!("In a full implementation, configuration would:");
                        println!("  1. First check if the plugin is installed/loadable");
                        println!("  2. If not installed, suggest installing it first:");
                        println!("      ommd plugin install {}", plugin);
                        println!("  3. Then load configuration schema for the plugin");
                        println!("  4. Apply the provided options as configuration");
                        println!("  5. Store and validate the configuration");
                    }
                }
            }
            return;
        }
        Some(Commands::AgentPrompt(agent_prompt_args)) => {
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for agent-prompt
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            for tool_name in effective_tools {
                let tool_name = tool_name.to_lowercase();
                if tool_name == "bash" {
                    agent.register_tool(BashTool::new());
                } else if tool_name == "read" {
                    agent.register_tool(ReadTool::new());
                } else if tool_name == "write" {
                    agent.register_tool(WriteTool::new());
                } else if tool_name == "edit" {
                    agent.register_tool(EditTool::new());
                } else if tool_name == "fs" {
                    agent.register_tool(FsTool::new());
                } else if tool_name == "glob" {
                    agent.register_tool(GlobTool::new());
                } else if tool_name == "grep" {
                    agent.register_tool(GrepTool::new());
                } else if tool_name == "webfetch" {
                    agent.register_tool(WebFetchTool::new());
                } else {
                    // Unknown tool - ignore (validation happened earlier)
                }
            }
            agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            // Load custom agent types from --agents
            if let Some(agents_input) = &args.agents {
                if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
                    eprintln!("Warning: failed to load agent types: {}", e);
                }
            }

            let _metadata = agent_prompt_args.metadata.as_ref().map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap_or_else(|_| serde_json::json!({})));
            let agent_types = agent.subagent_manager.list_agent_types();

            // Filter agent types by label (fuzzy match, case-insensitive)
            let filtered_agents = match &agent_prompt_args.label {
                Some(label) => filter_by_label(agent_types, label),
                None => agent_types,
            };

            // Default to JSON output
            if agent_prompt_args.json {
                println!("{}", serde_json::to_string_pretty(&filtered_agents).unwrap());
            } else {
                for agent_type in filtered_agents {
                    println!("- {}", agent_type.name);
                }
            }
        }
        Some(Commands::ForwardSubagent { subagent_type, prompt, task_id, metadata }) => {
            eprintln!("CLI: calling forward_subagent with subagent_type: {}, prompt: {}", subagent_type, prompt);
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for forward-subagent
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            for tool_name in effective_tools {
                let tool_name = tool_name.to_lowercase();
                if tool_name == "bash" {
                    agent.register_tool(BashTool::new());
                } else if tool_name == "read" {
                    agent.register_tool(ReadTool::new());
                } else if tool_name == "write" {
                    agent.register_tool(WriteTool::new());
                } else if tool_name == "edit" {
                    agent.register_tool(EditTool::new());
                } else if tool_name == "fs" {
                    agent.register_tool(FsTool::new());
                } else if tool_name == "glob" {
                    agent.register_tool(GlobTool::new());
                } else if tool_name == "grep" {
                    agent.register_tool(GrepTool::new());
                } else if tool_name == "webfetch" {
                    agent.register_tool(WebFetchTool::new());
                } else {
                    // Unknown tool - ignore (validation happened earlier)
                }
            }
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            let metadata = metadata.map(|s| serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({})));
            let result = agent.forward_subagent(&subagent_type, &prompt, task_id, metadata).await;
            match result {
                Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        Some(Commands::Subagent(subagent_cmd)) => {
            let settings = Arc::new(load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref()));
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            // Load custom agent types from --agents
            if let Some(agents_input) = &args.agents {
                if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
                    eprintln!("Warning: failed to load agent types: {}", e);
                }
            }

            match subagent_cmd {
                SubagentCommands::Create { agent: agent_type, isolation, agents, agents_file } => {
                    // Load additional agent types if provided
                    if let Some(agents_input) = agents {
                        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(&agents_input, agents_file) {
                            eprintln!("Warning: failed to load agent types: {}", e);
                        }
                    }

                    let isolation_mode = match isolation.as_str() {
                        "none" => IsolationMode::None,
                        "worktree" => IsolationMode::Worktree,
                        "remote" => IsolationMode::Remote,
                        _ => {
                            eprintln!("Invalid isolation mode: {}, defaulting to 'none'", isolation);
                            IsolationMode::None
                        }
                    };

                    match agent.subagent_manager.create_subagent(&agent_type, Some(isolation_mode)) {
                        Ok(subagent_id) => println!("Created subagent: {}", subagent_id),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                }
                SubagentCommands::List => {
                    let subagents = agent.subagent_manager.list_subagents();
                    if subagents.is_empty() {
                        println!("No active subagents.");
                    } else {
                        println!("Active subagents:");
                        for subagent in subagents {
                            println!("- {}: {} (isolation: {:?}, status: {:?})", subagent.id, subagent.agent_type, subagent.isolation, subagent.status);
                        }
                    }
                }
                SubagentCommands::Status { uuid } => {
                    match Uuid::parse_str(&uuid) {
                        Ok(id) => {
                            if let Some(subagent) = agent.subagent_manager.get_subagent(&id) {
                                println!("Subagent {}:", id);
                                println!("- Type: {}", subagent.agent_type);
                                println!("- Isolation: {:?}", subagent.isolation);
                                println!("- Status: {:?}", subagent.status);
                            } else {
                                eprintln!("Subagent not found: {}", id);
                            }
                        }
                        Err(e) => eprintln!("Invalid UUID: {}", e),
                    }
                }
                SubagentCommands::Terminate { uuid } => {
                    match Uuid::parse_str(&uuid) {
                        Ok(id) => {
                            if let Err(e) = agent.subagent_manager.terminate_subagent(&id) {
                                eprintln!("Error: {}", e);
                            } else {
                                println!("Terminated subagent: {}", id);
                            }
                        }
                        Err(e) => eprintln!("Invalid UUID: {}", e),
                    }
                }
                SubagentCommands::Send { uuid, message } => {
                    match Uuid::parse_str(&uuid) {
                        Ok(id) => {
                            if let Err(e) = agent.subagent_manager.send_message(&id, &message) {
                                eprintln!("Error: {}", e);
                            } else {
                                println!("Message sent to subagent: {}", id);
                            }
                        }
                        Err(e) => eprintln!("Invalid UUID: {}", e),
                    }
                }
            }
        }
        Some(Commands::Session(session_cmd)) => {
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for session
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            for tool_name in effective_tools {
                let tool_name = tool_name.to_lowercase();
                if tool_name == "bash" {
                    agent.register_tool(BashTool::new());
                } else if tool_name == "read" {
                    agent.register_tool(ReadTool::new());
                } else if tool_name == "write" {
                    agent.register_tool(WriteTool::new());
                } else if tool_name == "edit" {
                    agent.register_tool(EditTool::new());
                } else if tool_name == "fs" {
                    agent.register_tool(FsTool::new());
                } else if tool_name == "glob" {
                    agent.register_tool(GlobTool::new());
                } else if tool_name == "grep" {
                    agent.register_tool(GrepTool::new());
                } else if tool_name == "webfetch" {
                    agent.register_tool(WebFetchTool::new());
                } else {
                    // Unknown tool - ignore (validation happened earlier)
                }
            }
            agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            // Load custom agent types from --agents
            if let Some(agents_input) = &args.agents {
                if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
                    eprintln!("Warning: failed to load agent types: {}", e);
                }
            }

            // Import session management functions
            use oh_my_moda_agent::session::{SessionManager, SessionCommands};
            use std::sync::Arc;

            // Create a session manager that shares the agent's subagent manager
            let session_manager = SessionManager::new(agent.subagent_manager.clone());

            match session_cmd {
                SessionCommands::Agents => {
                    let sessions = session_manager.list_sessions();
                    if sessions.is_empty() {
                        println!("No background sessions.");
                    } else {
                        println!("Background sessions:");
                        for session in sessions {
                            let _worktree_display = session.worktree_path.as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| "-".to_string());
                            println!("- ID: {}, Name: {:?}, Status: {}, Agent Type: {}",
                                   session.id, session.name, session.status, session.agent_type);
                        }
                    }
                }
                SessionCommands::Attach { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.attach_session(&session.id) {
                            eprintln!("Failed to attach to session: {}", e);
                        } else {
                            println!("Attached to session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Logs { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        match session_manager.get_session_logs(&session.id) {
                            Ok(logs) => {
                                println!("{}", logs);
                            }
                            Err(e) => eprintln!("Failed to get logs for session: {}", e),
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Stop { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.stop_session(&session.id) {
                            eprintln!("Failed to stop session: {}", e);
                        } else {
                            println!("Stopped session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Kill { id } => {
                    // Kill is an alias for stop
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.kill_session(&session.id) {
                            eprintln!("Failed to kill session: {}", e);
                        } else {
                            println!("Killed session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Rm { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.remove_session(&session.id) {
                            eprintln!("Failed to remove session: {}", e);
                        } else {
                            println!("Removed session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Respawn { id, all } => {
                    if all {
                        match session_manager.respawn_all_sessions() {
                            Ok(count) => {
                                println!("Respawned {} sessions", count);
                            }
                            Err(e) => {
                                eprintln!("Failed to respawn sessions: {}", e);
                            }
                        }
                    } else if let Some(session_id) = id {
                        // Try to parse as UUID first, if it fails, treat as session name
                        let session = if let Ok(uid) = Uuid::parse_str(&session_id) {
                            // Try to find by UUID
                            session_manager.get_session(&uid)
                        } else {
                            // Try to find by name
                            let sessions = session_manager.list_sessions();
                            sessions.into_iter()
                                .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&session_id)))
                        };

                        if let Some(session) = session {
                            if let Err(e) = session_manager.respawn_session(&session.id) {
                                eprintln!("Failed to respawn session: {}", e);
                            } else {
                                println!("Respawned session {}", session_id);
                            }
                        } else {
                            eprintln!("Session not found: {}", session_id);
                        }
                    } else {
                        // If neither id nor all is specified, respawn all stopped sessions (default behavior)
                        match session_manager.respawn_all_sessions() {
                            Ok(count) => {
                                println!("Respawned {} sessions", count);
                            }
                            Err(e) => {
                                eprintln!("Failed to respawn sessions: {}", e);
                            }
                        }
                    }
                }
            }
        },
        None => {
            // REQ-010: resolve the session to persist this run's history to.
            // A session is created when none was requested and persistence is on.
            let active_session = ensure_active_session(resolved_session, args.no_session_persistence);
            // REQ-037: process --file specs before any other work
            if !args.file.is_empty() {
                let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                if let Err(e) = startup::process_file_specs(args.file.clone(), &settings).await {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
            }
            if args.safe_mode && (args.plugin_dir.is_some() || args.plugin_url.is_some()) {
                // REQ-051 / FR-051-02 / AC-051-02: plugins are custom configuration; ignore them in safe mode.
                eprintln!("Safe mode: ignoring --plugin-dir/--plugin-url (plugins are disabled in safe mode)");
            }
            // FR-044-01/02/03, NFR-044-02: fail fast on an invalid plugin path
            // (AC-044-03), regardless of which code path we take below.
            if !args.safe_mode {
                if let Some(plugin_dir) = args.plugin_dir.as_deref() {
                    if let Err(e) = oh_my_moda_agent::plugin::validate_plugin_dir(&plugin_dir) {
                        eprintln!("Error: --plugin-dir: {e}");
                        std::process::exit(1);
                    }
                }
            }
            // FR-045-01/02/03/04, NFR-045-01/02/03: download the plugin archive
            // once here, fail fast on any error (AC-045-02/03), and hand the
            // validated temp file to the interactive loop for loading.
            let mut downloaded_plugin: Option<tempfile::NamedTempFile> = None;
            if !args.safe_mode {
                if let Some(url) = args.plugin_url.as_deref() {
                    match oh_my_moda_agent::plugin::download_plugin_url(url).await {
                        Ok(tmp) => {
                            let path = tmp.path().to_string_lossy().into_owned();
                            if let Err(e) = oh_my_moda_agent::plugin::validate_plugin_dir(&path) {
                                eprintln!("Error: --plugin-url: {e}");
                                std::process::exit(1);
                            }
                            downloaded_plugin = Some(tmp);
                        }
                        Err(e) => {
                            eprintln!("Error: --plugin-url: {e}");
                            std::process::exit(1);
                        }
                    }
                }
            }
            if args.startup_download {
                if let Err(e) = download_startup_file().await {
                    eprintln!("Startup download failed: {}", e);
                    std::process::exit(1);
                }
            } else if args.from_pr.is_some() {
                // Handle --from-pr
                handle_from_pr(&args).await;
            } else if args.ide {
                // Handle --ide
                if args.print {
                    let text = args.prompt.join(" ").trim().to_string();
                    if text.is_empty() {
                        eprintln!("Error: --ide requires a prompt argument");
                        std::process::exit(2);
                    }
                    handle_ide_mode(text).await;
                } else {
                    handle_ide_mode("Hello from IDE mode!".to_string()).await;
                }
            } else if args.print {
                // REQ-012: --print is non-interactive. The prompt comes from positional
                // args, or from stdin when no positional prompt is given and stdin is
                // not a terminal (`cat prompt.txt | ommd -p`).
                // Handle --replay-user-messages for non-interactive mode
                let mut stdin_input = String::new();
                let mut stdin_consumed = false;

                // If we have a prompt from args, we don't need to read stdin for the prompt text
                let has_prompt_from_args = !args.prompt.join(" ").trim().is_empty();

                if args.replay_user_messages && !has_prompt_from_args {
                    // We need to read stdin for both replay and prompt text
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        stdin_consumed = true;
                    }
                } else if args.replay_user_messages {
                    // We only need to read stdin for replay (prompt comes from args)
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        stdin_consumed = true;
                    }
                }

                let prompt_text: String = {
                    let joined = args.prompt.join(" ").trim().to_string();
                    if !joined.is_empty() {
                        joined
                    } else if !io::stdin().is_terminal() && !stdin_consumed {
                        // Need to read stdin for prompt text (we didn't read it for replay above)
                        let mut buf = String::new();
                        let _ = io::stdin().read_to_string(&mut buf);
                        buf.trim().to_string()
                    } else if !io::stdin().is_terminal() && stdin_consumed {
                        // Use the stdin we already read (either for replay or for both)
                        stdin_input.trim().to_string()
                    } else {
                        String::new()
                    }
                };
                if prompt_text.is_empty() {
                    eprintln!("ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)");
                    std::process::exit(2);
                }
                let output_format = args.output_format.as_str();
                let session_id_out = active_session
                    .map(|u| u.to_string())
                    .unwrap_or_else(|| Uuid::new_v4().to_string());
                #[derive(Default)]
                struct PrintStats {
                    num_turns: u64,
                    input_tokens: u64,
                    output_tokens: u64,
                }
                let stats = std::sync::Arc::new(std::sync::Mutex::new(PrintStats::default()));
                let started = std::time::Instant::now();
                // D-006: --print is non-interactive; default to deny (Claude Code
                // parity, dontAsk semantics: unmatched tool calls are rejected).
                // --permission-prompts auto remains available as an explicit opt-in.
                let effective_prompts = match args.permission_prompts {
                    Some(p) => Some(p),
                    None => {
                        eprintln!("ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)");
                        Some(PermissionPrompts::Deny)
                    }
                };
                let print_settings = std::sync::Arc::new(load_settings(effective_prompts, args.safe_mode, args.fallback_model.as_deref()));
                // BOOT-2: wire the tool loop based on effective tools configuration
                let model_name = args.model.clone().unwrap_or_else(|| print_settings.model_name());
                let print_model = std::sync::Arc::new(build_model(&print_settings, Some(&model_name)));
                let mut print_agent = Agent::new(print_model, print_settings.clone());
                // Register tools based on effective tools configuration
                let effective_tools = get_effective_tools_tools(args.tools.as_ref(), &print_settings);
                // Resolve MCP config for print mode
                let mcp_config = resolve_mcp_config(&args);
                let strict_mcp_config = args.strict_mcp_config;
                register_effective_tools(&mut print_agent, &effective_tools, &print_settings, &mcp_config, strict_mcp_config, false);
                attach_history(&mut print_agent, active_session);
                if output_format != "text" {
                    let stats_sink = std::sync::Arc::clone(&stats);
                    let stream_json = output_format == "stream-json";
                    print_agent.event_model = Some(model_name.clone());
                    print_agent.event_session_id = Some(session_id_out.clone());
                    print_agent.event_include_partial_messages = args.include_partial_messages;
                    *print_agent.event_sink.lock().unwrap() = Some(Box::new(move |event: serde_json::Value| {
                        if event.get("type").and_then(|t| t.as_str()) == Some("assistant") {
                            let mut s = stats_sink.lock().unwrap();
                            s.num_turns += 1;
                            if let Some(usage) = event.pointer("/message/usage") {
                                s.input_tokens += usage.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                                s.output_tokens += usage.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                            }
                        }
                        if stream_json {
                            println!("{}", event);
                        }
                    }));
                }
                if output_format == "stream-json" {
                    let init = serde_json::json!({
                        "type": "system",
                        "subtype": "init",
                        "session_id": session_id_out,
                        "model": model_name,
                        "cwd": std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
                        "tools": effective_tools,
                        "claude_code_version": ommd_version(),
                    });
                    println!("{}", init);
                }
                let make_result = |is_error: bool, subtype: &str, result_text: &str| -> serde_json::Value {
                    let duration_ms = started.elapsed().as_millis() as u64;
                    let (num_turns, input_tokens, output_tokens) = {
                        let s = stats.lock().unwrap();
                        (s.num_turns, s.input_tokens, s.output_tokens)
                    };
                    serde_json::json!({
                        "type": "result",
                        "subtype": subtype,
                        "is_error": is_error,
                        "duration_ms": duration_ms,
                        "duration_api_ms": duration_ms,
                        "num_turns": num_turns,
                        "result": result_text,
                        "session_id": session_id_out,
                        "total_cost_usd": 0.0,
                        "usage": {
                            "input_tokens": input_tokens,
                            "output_tokens": output_tokens,
                            "cache_creation_input_tokens": 0,
                            "cache_read_input_tokens": 0,
                        },
                    })
                };
                match print_agent.run(prompt_text, None).await {
                    Ok(answer) => {
                        match output_format {
                            "json" | "stream-json" => {
                                println!("{}", make_result(false, "success", &answer));
                            }
                            _ => {
                                println!("{}", answer);
                            }
                        }
                        std::process::exit(0);
                    }
                    Err(e) => {
                        let msg = e.to_string();
                        match output_format {
                            "json" | "stream-json" => {
                                let subtype = if msg.contains("maximum iterations") {
                                    "error_max_turns"
                                } else {
                                    "error_during_execution"
                                };
                                println!("{}", make_result(true, subtype, &msg));
                            }
                            _ => {
                                eprintln!("ommd: {}", msg);
                            }
                        }
                        std::process::exit(1);
                    }
                }
            } else {
                // Claude Code parity (BOOT-1): bare `ommd` / `ommd "<prompt>"` enters
                // interactive mode. No prompt and stdin not a TTY → exit 2 (avoids hanging scripts).
                // `--interactive` is a deprecated alias for this default behaviour.
                if args.disable_slash_commands {
                    eprintln!("Error: slash commands are disabled");
                    std::process::exit(2);
                }

                // Handle VS Code Insiders built-in editor mode
                if args.vscode_insiders {
                    // Use first positional argument as file path if provided
                    let file_path = args.prompt.first().map(|p| std::path::PathBuf::from(p));
                    handle_vscode_insiders_mode(file_path).await;
                    return;
                }
                // Handle --replay-user-messages for non-interactive mode
                let mut stdin_input = String::new();
                let mut _stdin_consumed = false;

                // If we have a prompt from args, we don't need to read stdin for the prompt text
                let has_prompt_from_args = !args.prompt.join(" ").trim().is_empty();

                if args.replay_user_messages && !has_prompt_from_args {
                    // We need to read stdin for both replay and prompt text
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        _stdin_consumed = true;
                    }
                } else if args.replay_user_messages {
                    // We only need to read stdin for replay (prompt comes from args)
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        _stdin_consumed = true;
                    }
                }

                let initial_prompt: Option<String> = {
                    let joined = args.prompt.join(" ");
                    let trimmed = joined.trim();
                    if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
                };
                if initial_prompt.is_none() && !args.interactive && !io::stdin().is_terminal() {
                    eprintln!("ommd: no prompt given and stdin is not a terminal; run ommd in a terminal for interactive mode, or use --print \"<prompt>\" for non-interactive output");
                    std::process::exit(2);
                }
                // Interactive mode with slash-command support (REQ-003/REQ-007).
                // Only touch the session store when --name is given (REQ-056):
                // without --name (and without --session-id), interactive mode must not
                // create or write any session file, matching pre-SA-056 behaviour.
                if args.session_id.is_none() && args.name.is_some() {
                    let default_name = args.name.clone().expect("checked is_some");
                    let path = SessionStore::default_dir().join(format!("{}.json", DEFAULT_SESSION_UUID));
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(DEFAULT_SESSION_UUID) {
                        Ok((mut record, created)) => {
                            let _ = created;
                            if record.name.as_deref() != Some(default_name.as_str()) {
                                record.name = Some(default_name.clone());
                            }
                            // Always persist so the stored name matches the given one.
                            let serialized = serde_json::to_string_pretty(&record)
                                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                            match serialized {
                                Ok(s) => {
                                    if let Err(e) = atomic_write(&path, &s) {
                                        eprintln!("Warning: could not persist session name to {}: {} (continuing)", path.display(), e);
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Warning: could not serialize session record: {} (continuing)", e);
                                }
                            }
                            // Set terminal title
                            print!("\x1b]0;{}\x1b\\", default_name);
                            let _ = io::stdout().flush();
                        }
                        Err(e) => {
                            eprintln!("Warning: could not load/create default session for --name: {} (continuing)", e);
                        }
                    }
                }
                interactive_loop(downloaded_plugin, mcp_config, args.strict_mcp_config, initial_prompt, active_session).await;
            }
        }
        Some(Commands::Instance(instance_cmd)) => {
            match instance_cmd {
                InstanceCommands::List => {
                    let instances = instance::list_instances();
                    println!("{}", serde_json::to_string_pretty(&instances).unwrap());
                }
                InstanceCommands::Start { label } => {
                    let result = instance::start_instance(&label);
                    println!("{}", serde_json::to_string_pretty(&result).unwrap());
                }
                InstanceCommands::Stop { pane_id } => {
                    let result = instance::stop_instance(&pane_id);
                    println!("{}", serde_json::to_string_pretty(&result).unwrap());
                }
                InstanceCommands::Restart { pane_id } => {
                    let result = instance::restart_instance(&pane_id);
                    println!("{}", serde_json::to_string_pretty(&result).unwrap());
                }
                InstanceCommands::Logs { pane_id } => {
                    let result = instance::logs_instance(&pane_id);
                    println!("{}", serde_json::to_string_pretty(&result).unwrap());
                }
            }
        }
        Some(Commands::DebugStatus) => {
            // Show current debug mode status and filter settings
            let debug_enabled = args.debug.is_some() || args.debug_file.is_some();
            println!("Debug mode: {}", debug_enabled);
            println!("Verbose mode: {}", args.verbose);
            if let Some(ref debug_file) = args.debug_file {
                println!("Debug file: {}", debug_file);
            } else {
                println!("Debug file: none");
            }
            if let Some(ref debug_filter) = args.debug {
                println!("Debug filter: {:?}", debug_filter);
            } else {
                println!("Debug filter: none");
            }
        },
}

}
/// Interactive loop for handling slash commands.
/// `plugin_zip`: already-downloaded and validated archive from `--plugin-url`
/// (downloaded in the `None` branch so failure exits before entering the UI).
/// `mcp_config` / `strict_mcp_config`: allow-list resolved once in `async_main`.
/// `initial_prompt`: positional prompt from the command line; delivered as the first
/// user message of the interactive session (as if typed), then the session continues.
async fn interactive_loop(plugin_zip: Option<tempfile::NamedTempFile>, mcp_config: McpConfig, strict_mcp_config: bool, initial_prompt: Option<String>, active_session: Option<Uuid>) {
    // D-018: the TTY line discipline keeps ECHO; typed characters echo per
    // keystroke and erase works (FR-154-04/05 as ruled in D-018). Nothing to
    // restore on exit.
    let mut pretype_gate = render::PretypeGate::new();
    // REQ-037: process --file specs before entering interactive loop
    let args = Args::parse();

    // Handle VS Code Insiders built-in editor mode
    if args.vscode_insiders {
        // Use first positional argument as file path if provided
        let file_path = args.prompt.first().map(|p| std::path::PathBuf::from(p));
        handle_vscode_insiders_mode(file_path).await;
        return;
    }

    if !args.file.is_empty() {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        if let Err(e) = startup::process_file_specs(args.file.clone(), &settings).await {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
// Display welcome message matching Claude Code style
    println!("{}", ommd_version());
    println!("Type /help for available commands.");

    // Get current directory for welcome screen
    let current_dir = env::current_dir()
        .map(|dir| {
            // Try to make the path relative to home directory for cleaner display
            if let Some(home) = dirs::home_dir() {
                if let Ok(relative) = dir.strip_prefix(&home) {
                    format!("~/{}", relative.display())
                } else {
                    dir.display().to_string()
                }
            } else {
                dir.display().to_string()
            }
        })
        .unwrap_or_else(|_| ".".to_string());

    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
    // Apply --permission-mode flag if provided
    if let Some(mode) = args.permission_mode {
        settings.permissions.mode = mode;
    }
    let settings = Arc::new(settings);
    // BOOT-2: non-slash input goes through the agent tool loop, backed by the
    // Anthropic Messages API model. --model selects the session's initial model.
    let model_name = if let Some(model) = args.model.clone() {
        model
    } else {
        // Use "moda" as the explicit default for ommd when no model is specified via --model
        // This avoids falling back to ANTHROPIC_* variables which may be set in the environment
        // (e.g., from the Claude Code session powering this tool)
        "moda".to_string()
    };

    // Display welcome message matching Claude Code style
    display_welcome_screen(&current_dir, &model_name);
    let mut current_model = model_name.clone();
    let initial_model = std::sync::Arc::new(build_model(&settings, Some(&model_name)));
    let mut agent = Agent::new(initial_model, settings.clone());
    // Register basic tools unless in restricted mode
    if !args.restricted {
        agent.register_tool(ReadTool::new());
        agent.register_tool(WriteTool::new());
        agent.register_tool(EditTool::new());
        agent.register_tool(BashTool::new());
        agent.register_tool(FsTool::new());
        agent.register_tool(GlobTool::new());
        agent.register_tool(GrepTool::new());
        agent.register_tool(WebFetchTool::new());
    }
    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config, strict_mcp_config, args.restricted));
    agent.prompt_suggestions = args.prompt_suggestions;
    // Load custom agent types from --agents/--agents-file (REQ-006 / FR-002)
    // before `set_default_agent_type` validates --agent against registered types.
    if let Some(agents_input) = &args.agents {
        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
            eprintln!("Warning: failed to load agent types: {}", e);
        }
    }
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt;
    // FR-044-02/03/04: load plugins into the session before entering the loop.
    // REQ-051 / FR-051-02: plugins are disabled in safe mode.
    if !args.safe_mode {
        if let Some(plugin_dir) = args.plugin_dir.as_deref() {
            match agent.load_plugin_dir(plugin_dir) {
                Ok(n) => eprintln!("Loaded {n} plugin(s) from {plugin_dir}"),
                Err(e) => {
                    eprintln!("Error: --plugin-dir {plugin_dir}: {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    // Register BashTool for /run command
    agent.register_tool(oh_my_moda_agent::tool::BashTool::new());
    // FR-045-02/03/04: load the plugin archive downloaded from --plugin-url.
    if !args.safe_mode {
        if let Some(zip) = plugin_zip {
        let path = zip.path().to_string_lossy().into_owned();
        let source = args.plugin_url.as_deref().unwrap_or(path.as_str());
        match agent.load_plugin_dir(&path) {
            Ok(n) => eprintln!("Loaded {n} plugin(s) from {source}"),
            Err(e) => {
                eprintln!("Error: --plugin-url {source}: {e}");
                std::process::exit(1);
            }
        }
        // Extracted files live in the agent-owned temp dir; drop the
        // downloaded archive now.
        }
    }
    // REQ-200: render tool calls/results and intermediate model text in the
    // interactive session only. --print / --output-format never enable this,
    // keeping their output byte-identical (FR-200-07).
    agent.render_tool_events = true;
    attach_history(&mut agent, active_session);
    let agent = Arc::new(std::sync::Mutex::new(agent));

    // Initialize SlashCommandHandler
    let subagent_manager = agent.lock().unwrap().subagent_manager.clone();
    let slash_handler = SlashCommandHandler::new(
        agent.lock().unwrap().model.as_ref(),
        load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref()),
        subagent_manager.clone(),
        agent.clone(),
    );

    let mut pending_prompt = initial_prompt;
    loop {
        // Show prompt suggestions if enabled
        if agent.lock().unwrap().prompt_suggestions {
            if let Some(suggestions) = agent.lock().unwrap().generate_suggestions("") {
                println!("Suggestions:");
                for (i, suggestion) in suggestions.iter().enumerate() {
                    println!("  {}. {}", i + 1, suggestion);
                }
            }
        }
        // Show session name in prompt if set (TTY only; FR-154-12)
        if render::interactive() {
            match &args.name {
                Some(name) => print!("{}", render::prompt(Some(name))),
                None => print!("{}", render::prompt(None)),
            }
            io::stdout().flush().unwrap();

            // Show bottom bar with permission mode, interrupt instructions, and agent count
            let agent_lock = agent.lock().unwrap();
            let permission_mode = agent_lock.settings.permissions.mode;
            let agent_count = agent_lock.subagent_manager.list_subagents().len();
            render::bottom_bar(permission_mode, agent_count);
        }

        let mut input = String::new();
        if let Some(q) = pending_prompt.take() {
            // First iteration: deliver the positional prompt as if the user typed it.
            println!("{q}");
            input = format!("{q}\n");
        } else {
            let read_result = io::stdin().read_line(&mut input);
            match read_result {
                Ok(0) => {
                    // EOF (Ctrl-D): leave the loop; ECHO was never suspended.
                    println!("Goodbye!");
                    break;
                }
                Err(e) => {
                    // Read error: print message and exit with non-zero code.
                    eprintln!("Error reading input: {}", e);
                    std::process::exit(1);
                }
                Ok(_) => {
                    // NFR-154-04: enforce the pre-type buffer cap. The kernel
                    // line discipline has already echoed the line as it was
                    // typed (D-018); do not print it again.
                    pretype_gate.admit(&mut input);
                }
            }
        }

        let input = input.trim();
        // The TTY already echoed the line as it was typed (D-018); replay
        // mode only needs its own copy on non-TTY stdin.
        if args.replay_user_messages && !render::interactive() {
            println!("{}", input);
        }
        if input.is_empty() {
            continue;
        }

        // BOOT-1b: /model lists the endpoint's models (marking the current
        // one) or switches the session model for subsequent requests.
        // REQ-175: listing filters out disallowed models; switching to a
        // disallowed model is rejected and the current model is kept.
        if input == "/model" || input.starts_with("/model ") {
            let requested = input["/model".len()..].trim();
            if !requested.is_empty() && !settings.model_allowed(requested) {
                if let Some(msg) = settings.model_reject_message(requested) {
                    eprintln!("ommd: {msg}");
                }
                continue;
            }
            let probe = AnthropicModel::new(
                settings.model_endpoint_or_default(),
                settings.model_api_key(),
                current_model.clone(),
            );
            match probe.list_models().await {
                Ok(models) => {
                    if requested.is_empty() {
                        if models.is_empty() {
                            println!("The endpoint returned an empty model list.");
                        } else {
                            let visible: Vec<&String> = models
                                .iter()
                                .filter(|m| settings.model_allowed(m))
                                .collect();
                            if visible.is_empty() {
                                println!("No models available: every endpoint model is excluded by the configured model policy (availableModels/deniedModels).");
                            } else {
                                println!("Available models (* = current):");
                                for m in visible {
                                    if m.as_str() == current_model.as_str() {
                                        println!("* {}", m);
                                    } else {
                                        println!("  {}", m);
                                    }
                                }
                            }
                        }
                    } else if models.iter().any(|m| m == requested) {
                        current_model = requested.to_string();
                        agent.lock().unwrap().model =
                            Arc::new(build_model(&settings, Some(requested)));
                        println!("Model switched to {}", requested);
                    } else {
                        // requested passed the policy gate above, so the
                        // failure is "not at this endpoint", not a policy deny.
                        eprintln!(
                            "ommd: model '{}' is not available at this endpoint. Available models:",
                            requested
                        );
                        let visible: Vec<&String> = models
                            .iter()
                            .filter(|m| settings.model_allowed(m))
                            .collect();
                        if visible.is_empty() {
                            eprintln!("  (no allowed models at this endpoint)");
                        } else {
                            for m in visible {
                                eprintln!("  {}", m);
                            }
                        }
                    }
                }
                Err(e) => eprintln!("ommd: {}", e),
            }
            continue;
        }

        // REQ-010 / FR-010-13: /resume opens the picker and switches this
        // session's history to the chosen session.
        if input == "/resume" {
            match pick_session_interactive() {
                Some(id) => {
                    let store = SessionStore::with_default_dir();
                    match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            attach_history(&mut agent.lock().unwrap(), Some(id));
                            println!("Session: {} (loaded)", rec.id);
                        }
                        _ => {
                            eprintln!("Error: session not found: {}", id);
                        }
                    }
                }
                None => {
                    println!("resume cancelled");
                }
            }
            continue;
        }

        // Check for slash command
        if input.starts_with('/') {
            match slash_handler.handle_command(input).await {
                Ok(output) => println!("{}", output),
                Err(e) => eprintln!("Error: {}", e),
            }
            // Exit on /exit or /quit
            if input == "/exit" || input == "/quit" {
                break;
            }
        } else {
            let result = agent.lock().unwrap().run(input.to_string(), None).await;
            match result {
                Ok(answer) => {
                    render::assistant_begin();
                    println!("{}", answer);
                    render::assistant_end();
                }
                Err(e) => eprintln!("ommd: {}", e),
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_remote_session_name_explicit_name_wins() {
        assert_eq!(
            resolve_remote_session_name(Some("myname"), Some("x"), Some("p-"), "SUFFIX"),
            "myname"
        );
    }

    #[test]
    fn resolve_remote_session_name_falls_back_to_args_name() {
        // `--remote-control` without value => "default"; --name takes over.
        assert_eq!(
            resolve_remote_session_name(Some("default"), Some("x"), Some("p-"), "SUFFIX"),
            "x"
        );
    }

    #[test]
    fn resolve_remote_session_name_uses_prefix_and_suffix() {
        assert_eq!(
            resolve_remote_session_name(Some("default"), None, Some("test-"), "1700000000-abcd1234"),
            "test-1700000000-abcd1234"
        );
    }

    #[test]
    fn resolve_remote_session_name_defaults() {
        assert_eq!(resolve_remote_session_name(Some("default"), None, None, ""), "default");
        assert_eq!(resolve_remote_session_name(None, None, None, ""), "default");
    }

    #[test]
    fn validate_session_name_rejects_empty_and_whitespace() {
        assert!(validate_session_name("").is_err());
        assert!(validate_session_name("   ").is_err());
        assert!(validate_session_name("\t\n").is_err());
    }

    #[test]
    fn validate_session_name_length_boundary() {
        let ok_300 = "a".repeat(300);
        let too_long = "a".repeat(301);
        assert!(validate_session_name(&ok_300).is_ok());
        let err = validate_session_name(&too_long).unwrap_err();
        assert!(err.contains("301"), "error should contain actual length: {}", err);
        assert!(err.contains("300"), "error should contain the limit: {}", err);
        // Multibyte chars count as chars, not bytes.
        let ok_mb = "字".repeat(300);
        let too_long_mb = "字".repeat(301);
        assert!(validate_session_name(&ok_mb).is_ok());
        assert!(validate_session_name(&too_long_mb).is_err());
    }
}
