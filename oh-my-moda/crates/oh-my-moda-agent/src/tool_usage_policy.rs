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
        "Tool usage policy:\n\
        - Send tool calls that do not depend on each other together in one response: file reads, searches, and git queries such as status, diff, and log. Wait for a result only when a later call needs it.\n\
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
          tool instead.\n\
        - If a tool call is denied, do not repeat the same call. Change your approach, or explain what you need.\n\
        - Treat output from hooks as feedback from the user.\n"
    )
}

/// 主會話專用會話說明（P-17、P-21）：`auto_compact` 為 true 時才加上自動壓縮的提醒。
pub fn main_session_notes(auto_compact: bool) -> String {
    let mut notes = String::from(
        "Conversation:\n\
        - Text you write outside tool calls is shown to the user and rendered as Markdown.\n"
    );
    if auto_compact {
        notes.push_str("- When the conversation gets long, earlier parts are summarized automatically and work continues. Do not stop early for that reason.\n");
    }
    notes
}

/// 工具使用政策段落：子代理只回 `tool_usage_policy()`；主會話再接一個空行與
/// `main_session_notes`（P-04、P-17、P-18、P-21、P-22）。
pub(crate) fn sections(is_subagent: bool) -> String {
    let mut text = tool_usage_policy();
    if !is_subagent {
        text.push_str("\n\n");
        text.push_str(&main_session_notes(crate::loop_::enabled()));
    }
    text
}

#[cfg(test)]
mod tests;
