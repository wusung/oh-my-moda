/// Validate a user-supplied worktree name: ASCII alphanumerics plus '-', '_' and '.',
/// no leading/trailing '.', no "..", no ".lock" suffix (invalid as a git ref component).
pub(crate) fn validate_worktree_name(name: &str) -> Result<(), String> {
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

/// NFR-056-02: validate `--name` before any session-store access; rejects empty/whitespace-only names and names longer than 300 Unicode scalar values; never logs the name itself.
pub(crate) fn validate_session_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("--name must not be empty".to_string());
    }
    let len = name.chars().count();
    if len > 300 {
        return Err(format!("--name is too long ({} characters, max 300)", len));
    }
    Ok(())
}
