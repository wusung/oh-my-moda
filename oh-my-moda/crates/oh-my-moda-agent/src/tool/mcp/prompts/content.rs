//! Rendering a `prompts/get` result into conversation text (REQ-314 FR-314-10, 11).
//!
//! Prompt content is server-supplied and untrusted: the markers ommd uses to
//! separate command content are escaped (`<` → `&lt;` for `system-reminder` and
//! `command-*` tags). `@`, `!` and `/` are kept verbatim and never expanded.
//! Text and inline text resources are supported; images/audio become a one-line
//! notice.

use crate::terminal_text::strip_terminal_controls;
use serde_json::Value;

/// One message of a prompt result.
struct PromptMessage {
    role: String,
    content: Vec<ContentBlock>,
}

/// One content block of a prompt message.
enum ContentBlock {
    Text(String),
    Resource { server: String, uri: String, text: String },
    Unsupported(String),
}

/// Render `result` (a `prompts/get` result) into the text appended to the
/// conversation. Every message becomes a user-side block prefixed with the
/// server, so server content can never be mistaken for a system message.
pub(super) fn render(server: &str, result: &Value) -> String {
    let messages = result.get("messages").and_then(Value::as_array);
    let mut out = String::new();
    match messages {
        Some(messages) => {
            for message in messages {
                let message = match message.as_object() {
                    Some(m) => m,
                    None => continue,
                };
                let role = message.get("role").and_then(Value::as_str).unwrap_or("user");
                let content = message.get("content");
                let blocks = content_blocks(content);
                if blocks.is_empty() {
                    continue;
                }
                let role_tag = if role == "user" { "" } else { &format!("({role}) ") };
                for block in &blocks {
                    let text = match block {
                        ContentBlock::Text(text) => text.clone(),
                        ContentBlock::Resource { server: s, uri, text } => {
                            format!("[Resource from {s} at {uri}] {text}")
                        }
                        ContentBlock::Unsupported(kind) => format!("[{kind} not supported]"),
                    };
                    let text = escape_markers(&text);
                    out.push_str(&format!("[{server}] {role_tag}{text}\n"));
                }
            }
        }
        None => {
            // No `messages`: still send the command marker with any top-level text.
            if let Some(text) = content_text(result.get("content")) {
                out.push_str(&format!("[{server}] {text}\n", text = escape_markers(&text)));
            }
        }
    }
    out
}

/// Content blocks of one message value (a string, an array of blocks, or a
/// single block object).
fn content_blocks(content: Option<&Value>) -> Vec<ContentBlock> {
    let Some(content) = content else { return Vec::new() };
    if content.is_string() {
        return vec![ContentBlock::Text(content.as_str().unwrap_or_default().to_string())];
    }
    if let Some(array) = content.as_array() {
        return array.iter().map(content_block).collect();
    }
    vec![content_block(content)]
}

fn content_block(block: &Value) -> ContentBlock {
    match block.get("type").and_then(Value::as_str) {
        Some("text") => {
            let text = block.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
            ContentBlock::Text(text)
        }
        Some("resource") => {
            let resource = block.get("resource").and_then(Value::as_object);
            let uri = resource.and_then(|r| r.get("uri")).and_then(Value::as_str).unwrap_or("");
            let text = resource.and_then(|r| r.get("text")).and_then(Value::as_str).unwrap_or("");
            ContentBlock::Resource { server: "".to_string(), uri: uri.to_string(), text: text.to_string() }
        }
        Some("image") => ContentBlock::Unsupported("image".to_string()),
        Some("audio") => ContentBlock::Unsupported("audio".to_string()),
        _ => {
            let text = block.get("text").and_then(Value::as_str).unwrap_or_default();
            if text.is_empty() {
                ContentBlock::Unsupported("content".to_string())
            } else {
                ContentBlock::Text(text.to_string())
            }
        }
    }
}

/// Text of `content` when it is a plain string, else `None`.
fn content_text(content: Option<&Value>) -> Option<String> {
    content.and_then(Value::as_str).map(String::from)
}

/// Escape the markers ommd uses to delimit command content so server content
/// cannot impersonate a system message. `<system-reminder ...>`, `</system-reminder>`,
/// `<command-*` and `</command-*>` become `&lt;...>` (case-insensitive tag names).
/// Other `<` is left alone.
fn escape_markers(text: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    let chars: Vec<char> = text.chars().collect();
    while i < chars.len() {
        if chars[i] == '<' {
            let rest = &text[i..];
            let lower = rest.to_ascii_lowercase();
            let after_bracket = &lower[1..]; // skip '<'
            let tag = after_bracket.strip_prefix('/').unwrap_or(after_bracket);
            if tag.starts_with("system-reminder") || tag.starts_with("command-") {
                out.push_str("&lt;");
                i += 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    strip_terminal_controls(&out)
}

