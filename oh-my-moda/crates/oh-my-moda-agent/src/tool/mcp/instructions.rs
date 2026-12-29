//! The servers' `instructions` as one system prompt section (REQ-314 FR-314-01..05).
//!
//! The text comes from third parties. Control characters are removed first;
//! then the markers ommd separates prompt content with are escaped: tags and
//! HTML comments (every `<`) and level 1 and 2 headings at the start of a line.

use super::McpSession;
use crate::prompt_text::is_invisible;
use crate::terminal_text::strip_terminal_controls;
use std::collections::BTreeMap;

const HEADER: &str = "# MCP Server Instructions\n\n\
    The following MCP servers have provided instructions for how to use their tools and resources:";
const TRUNCATED: &str = "… [truncated]";
const DEFAULT_LIMIT: usize = 4096;
/// Most characters sent per server; the ommd name wins (REQ-184).
const LIMIT_ENV: [&str; 2] = ["OMMD_MAX_MCP_DESCRIPTION_LENGTH", "CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH"];

/// The first positive integer among the variables, or the default.
fn limit(lookup: impl Fn(&str) -> Option<String>) -> usize {
    let positive = |name: &&str| lookup(name)?.trim().parse().ok().filter(|n| *n > 0);
    LIMIT_ENV.iter().find_map(positive).unwrap_or(DEFAULT_LIMIT)
}

/// The section for `servers` (name → instructions), or `None` without any text.
fn render(servers: &BTreeMap<String, String>, limit: usize) -> Option<String> {
    let mut section = String::new();
    for (name, text) in servers {
        let text = strip_terminal_controls(text);
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let name = strip_terminal_controls(name).split_whitespace().collect::<Vec<_>>().join(" ");
        section.push_str(&format!("\n\n## {}\n{}", escape(&name, usize::MAX), escape(text, limit)));
    }
    (!section.is_empty()).then(|| format!("{HEADER}{section}"))
}

/// Escape the markers in `clean` (text without control characters). The result
/// has at most `max` characters plus the truncation note; an escaped marker is
/// kept or dropped as a whole.
fn escape(clean: &str, max: usize) -> String {
    let mut out = String::new();
    let mut length = 0;
    let mut line_start = true;
    for (i, c) in clean.char_indices() {
        let shown = match c {
            '<' => "&lt;",
            '#' if line_start && starts_section(&clean[i..]) => r"\#",
            _ => &clean[i..i + c.len_utf8()],
        };
        length += shown.chars().count();
        if length > max {
            return out + TRUNCATED;
        }
        out.push_str(shown);
        line_start = c == '\n' || (line_start && (c.is_whitespace() || is_invisible(c)));
    }
    out
}

/// Whether `rest` starts with `#` or `##`, the headings ommd uses for sections.
fn starts_section(rest: &str) -> bool {
    rest.chars().take_while(|c| *c == '#').count() <= 2
}

/// Placeholder in the system prompt where the instructions section goes. The
/// loop fills it in before every model request (see [`fill_section`]).
pub(crate) const SECTION_SLOT: &str = "\u{1}mcp-instructions\u{1}";

/// Replace [`SECTION_SLOT`] in `template` with `section`, or remove it (with one
/// of its separators) when there is no section. Without a section the result is
/// the same text the prompt had before the section existed.
pub(crate) fn fill_section(template: &str, section: Option<&str>) -> String {
    match section {
        Some(section) => template.replacen(SECTION_SLOT, section, 1),
        None => template
            .replacen(&format!("{SECTION_SLOT}\n\n"), "", 1)
            .replacen(&format!("\n\n{SECTION_SLOT}"), "", 1)
            .replacen(SECTION_SLOT, "", 1),
    }
}

impl McpSession {
    /// The instructions section for the servers connected so far. Each server's
    /// text is the one it sent when it first connected, so the section only grows
    /// (FR-314-05, REQ-319 FR-319-18).
    pub(crate) fn instructions_section(&self) -> Option<String> {
        let catalog = self.catalog.lock().unwrap();
        render(&catalog.instructions, limit(|name| std::env::var(name).ok()))
    }
}

#[cfg(test)]
mod tests;
