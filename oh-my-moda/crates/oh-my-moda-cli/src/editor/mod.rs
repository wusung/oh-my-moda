use crate::*;

mod keys;
mod view;
pub(crate) use keys::*;
pub(crate) use view::*;

/// Handle VS Code Insiders built-in editor mode
pub(crate) async fn handle_vscode_insiders_mode(file_path: Option<std::path::PathBuf>) {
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
pub(crate) struct EditorState {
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
pub(crate) enum EditorMode {
    Normal,
    Insert,
    Command,
}

/// Syntax highlighting themes and rules
pub(crate) struct SyntaxThemes {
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
