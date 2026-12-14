//! REQ-240: Tool usage policy.
//!
//! Guides the model to prefer dedicated tools over bash for file and network
//! operations, improving safety, portability, and execution efficiency.
//! This block is appended to the system prompt so it applies to every session
//! (interactive and --print alike).

/// Return the REQ-240 tool usage policy text.
///
/// Tells the model which dedicated tool to use for each class of bash
/// operation, and which operations (build, test, git, package management)
/// are still allowed via bash because no equivalent dedicated tool exists.
pub fn tool_usage_policy() -> String {
    String::from(
        "Tool usage policy (REQ-240):\n\
        - Prefer dedicated tools over bash for file and network operations.\n\
        - Read a file: use the `read` tool, not `bash cat`.\n\
        - Search file contents: use the `grep` tool, not `bash grep`.\n\
        - List files by name or pattern: use the `glob` tool, not `bash find`.\n\
        - Modify a file: use the `edit` tool, not `bash sed -i`.\n\
        - Create or overwrite a file: use the `write` tool, not bash redirection.\n\
        - Fetch a URL: use the `webfetch` tool, not `bash curl`.\n\
        - Build, test, git, and package-management operations may use `bash` \
          (no equivalent dedicated tool exists).\n\
        - If a bash command has a dedicated-tool equivalent, use the dedicated \
          tool instead.\n"
    )
}

#[cfg(test)]
mod tests;
