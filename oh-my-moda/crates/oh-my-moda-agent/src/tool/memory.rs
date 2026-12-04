use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
use std::path::PathBuf;

use crate::tool::Tool;

/// Fixed memory directory for this project, per handoff SA-046.
const DEFAULT_MEMORY_DIR: &str = "/home/ubuntu/.claude/projects/-home-ubuntu-Workspace-oh-my-moda/memory";

/// Overrides the memory directory when set (used by tests and sandboxed runs).
const MEMORY_DIR_ENV: &str = "OMD_MEMORY_DIR";

/// Captures key decisions from an agent conversation and persists them as a
/// memory file under the project's memory directory. Also maintains the
/// MEMORY.md index next to the memory files.
///
/// Memory file format:
/// ```markdown
/// ---
/// name: <kebab-case-slug>
/// description: <one-line summary>
/// metadata:
///   type: project
/// ---
///
/// ## Key Decisions
///
/// - <summary>
///
/// **Why:** <rationale>
/// **How to apply:** <actionable steps>
/// ```
#[derive(Debug, Clone)]
pub struct MemoryTool {
    memory_dir: PathBuf,
}

#[derive(Debug)]
struct ExtractedMemory {
    name: String,
    description: String,
    content: String,
    why: String,
    how_to_apply: String,
}

impl Default for MemoryTool {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryTool {
    /// Creates a MemoryTool using the fixed project memory directory.
    pub fn new() -> Self {
        Self::with_dir(PathBuf::from(DEFAULT_MEMORY_DIR))
    }

    /// Creates a MemoryTool targeting an explicit directory (tests).
    pub fn with_dir(memory_dir: PathBuf) -> Self {
        Self { memory_dir }
    }

    /// Uses `$OMD_MEMORY_DIR` when set, otherwise the fixed default.
    pub fn from_env() -> Self {
        match std::env::var(MEMORY_DIR_ENV) {
            Ok(dir) if !dir.is_empty() => Self::with_dir(PathBuf::from(dir)),
            _ => Self::new(),
        }
    }

    fn index_path(&self) -> PathBuf {
        self.memory_dir.join("MEMORY.md")
    }

    fn slugify(raw: &str) -> String {
        let mut slug = String::new();
        let mut prev_dash = true; // avoid leading dash
        for ch in raw.chars() {
            if ch.is_ascii_alphanumeric() {
                slug.extend(ch.to_lowercase());
                prev_dash = false;
            } else if !prev_dash {
                slug.push('-');
                prev_dash = true;
            }
        }
        let trimmed: String = slug.trim_matches('-').chars().take(48).collect();
        let trimmed = trimmed.trim_end_matches('-').to_string();
        if trimmed.is_empty() {
            format!("memory-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0))
        } else {
            trimmed
        }
    }

    /// Extract `"summary": "..."` values from arbitrary conversation text.
    /// Works on both pretty-printed and single-line JSON transcripts.
    fn extract_summaries(conversation: &str) -> Vec<String> {
        let marker = "\"summary\"";
        let mut out = Vec::new();
        let mut rest = conversation;
        while let Some(idx) = rest.find(marker) {
            let after = &rest[idx + marker.len()..];
            let value_start = match after.find(':') {
                Some(c) => after[c + 1..].trim_start(),
                None => {
                    rest = &after[1..];
                    continue;
                }
            };
            if let Some(after_quote) = value_start.strip_prefix('"')
                && let Some(end) = after_quote.find('"')
            {
                let s = after_quote[..end].trim();
                if !s.is_empty() {
                    out.push(s.to_string());
                }
                rest = &after_quote[end + 1..];
                continue;
            }
            rest = &after[1..];
        }
        out
    }

    fn extract(conversation: &str) -> Option<ExtractedMemory> {
        let summaries = Self::extract_summaries(conversation);
        if summaries.is_empty() {
            return None;
        }
        let mut seen = std::collections::HashSet::new();
        let summaries: Vec<String> = summaries
            .into_iter()
            .filter(|s| seen.insert(s.clone()))
            .take(10)
            .collect();
        if summaries.is_empty() {
            return None;
        }

        let first = summaries[0].clone();
        let name = Self::slugify(&first);
        let description: String = first.chars().take(120).collect();
        let mut content = String::from("## Key Decisions\n\n");
        for s in &summaries {
            content.push_str("- ");
            content.push_str(s);
            content.push('\n');
        }
        let why = format!("Captured from the agent run; the decision above was made during this execution: {}", first);
        let how_to_apply = "Use these decisions as project context for follow-up work; verify against the current codebase before relying on them.".to_string();
        Some(ExtractedMemory { name, description, content, why, how_to_apply })
    }

    fn render(mem: &ExtractedMemory) -> String {
        format!(
            "---\nname: {name}\ndescription: {desc}\nmetadata:\n  node_type: memory\n  type: project\n---\n\n{content}\n**Why:** {why}\n\n**How to apply:** {how}\n",
            name = mem.name,
            desc = mem.description.replace('\n', " "),
            content = mem.content,
            why = mem.why,
            how = mem.how_to_apply,
        )
    }

    fn title_of(mem: &ExtractedMemory) -> String {
        let t: String = mem.description.chars().take(48).collect();
        if t.is_empty() { mem.name.clone() } else { t }
    }

    fn write_memory(&self, mem: &ExtractedMemory) -> anyhow::Result<PathBuf> {
        fs::create_dir_all(&self.memory_dir)?;
        let path = self.memory_dir.join(format!("{}.md", mem.name));
        fs::write(&path, Self::render(mem))?;
        self.update_index(mem)?;
        Ok(path)
    }

    fn update_index(&self, mem: &ExtractedMemory) -> anyhow::Result<()> {
        let index = self.index_path();
        let line = format!("- [{}]({}.md) — {}", Self::title_of(mem), mem.name, mem.description.replace('\n', " "));
        let needle = format!("]({}.md)", mem.name);
        let existing = fs::read_to_string(&index).unwrap_or_default();
        let mut lines: Vec<String> = existing.lines().map(|l| l.to_string()).collect();
        let mut replaced = false;
        for entry in lines.iter_mut() {
            if entry.contains(&needle) {
                *entry = line.clone();
                replaced = true;
            }
        }
        if !replaced {
            lines.push(line);
        }
        let mut body = lines.join("\n");
        if !body.ends_with('\n') {
            body.push('\n');
        }
        fs::write(&index, body)?;
        Ok(())
    }
}

#[async_trait]
impl Tool for MemoryTool {
    fn name(&self) -> &'static str {
        "memory"
    }

    fn description(&self) -> &'static str {
        "Persist key decisions from the current conversation as a memory file in the project's memory directory, and update the MEMORY.md index."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "conversation": {
                    "type": "string",
                    "description": "The conversation transcript (or relevant excerpt) to extract key decisions from."
                }
            },
            "required": ["conversation"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let conversation = args
            .get("conversation")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'conversation' for memory tool"))?;

        match Self::extract(conversation) {
            None => Ok(json!({
                "written": false,
                "reason": "no key decisions (summary fields) detected in conversation"
            })),
            Some(mem) => {
                let path = self.write_memory(&mem)?;
                Ok(json!({
                    "written": true,
                    "path": path.to_string_lossy(),
                    "name": mem.name,
                    "index": self.index_path().to_string_lossy(),
                }))
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
