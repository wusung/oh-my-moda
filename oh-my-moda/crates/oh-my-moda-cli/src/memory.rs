use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use oh_my_moda_agent::tool::memory_dir;
use oh_my_moda_config::auto_memory;

/// Memory command subcommands
#[derive(Debug, Subcommand)]
pub enum MemoryCommand {
    /// List all memory files
    List,
    /// Read a memory file
    Read(ReadArgs),
    /// Write a memory file
    Write(WriteArgs),
    /// Delete a memory file
    Delete(DeleteArgs),
    /// Print the resolved memory directory absolute path
    Path,
}

/// Arguments for reading a memory file
#[derive(Debug, Args)]
pub struct ReadArgs {
    /// Name of the memory file (without .md extension)
    pub name: String,
}

/// Arguments for writing a memory file
#[derive(Debug, Args)]
pub struct WriteArgs {
    /// Name of the memory file (without .md extension)
    pub name: String,
    /// Content to write
    #[clap(short, long)]
    pub content: String,
}

/// Arguments for deleting a memory file
#[derive(Debug, Args)]
pub struct DeleteArgs {
    /// Name of the memory file (without .md extension)
    pub name: String,
}

/// Memory file frontmatter
#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryFrontmatter {
    pub name: String,
    pub description: String,
    pub metadata: MemoryMetadata,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryMetadata {
    #[serde(rename = "node_type", default = "default_node_type")]
    pub node_type: String,
    #[serde(rename = "type")]
    pub memory_type: String,
}

fn default_node_type() -> String {
    "memory".to_string()
}

/// Validate memory file name (kebab-case)
pub fn validate_memory_name(name: &str) -> Result<()> {
    if !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        anyhow::bail!("Memory name must be kebab-case (lowercase letters, digits, and hyphens only)");
    }
    Ok(())
}

/// Encode an absolute path the way Claude Code names project directories:
/// every character outside [A-Za-z0-9] is replaced with '-'.
/// Delegates to the shared resolver in `oh-my-moda-agent::tool::memory_dir`.
pub fn project_key_for(path: &Path) -> String {
    memory_dir::project_key_for(path)
}

/// Encode a `--project` value into a path-safe slug (FR-211-01 / FR-211-04):
/// every character outside `[A-Za-z0-9]` is replaced with `-`. This prevents
/// path traversal (e.g. `../../etc` → `------etc`) and keeps the value usable as
/// a directory name under `~/.claude/projects/<slug>/memory/`.
pub fn project_slug(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// Get memory directory path
pub fn get_memory_dir(project: &str) -> PathBuf {
    dirs::home_dir()
        .expect("Failed to get home directory")
        .join(".claude/projects")
        .join(project)
        .join("memory")
}

/// List all memory files as `(name, description)`, sorted by name.
/// `MEMORY.md` (the index) is not a memory entry. An empty description falls
/// back to the name (D-055), so every memory file gets an index line.
/// Does not create the directory if it does not exist.
pub fn list_memories(project: &str) -> Result<Vec<(String, String)>> {
    let memory_dir = get_memory_dir(project);
    if !memory_dir.exists() {
        return Ok(Vec::new());
    }

    let mut memories = Vec::new();
    for entry in fs::read_dir(&memory_dir)? {
        let path = entry?.path();
        if path.extension().map_or(false, |ext| ext == "md") && !is_index_file(&path) {
            if memory_dir::symlink_outside(&path, &memory_dir) {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let content = fs::read_to_string(&path)?;
            let description = extract_description(&content).unwrap_or_else(|| name.clone());
            memories.push((name, description));
        }
    }
    memories.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(memories)
}

fn is_index_file(path: &Path) -> bool {
    path.file_name().map_or(false, |f| f == "MEMORY.md")
}

/// Path of the MEMORY.md index for a project.
pub fn index_path(project: &str) -> PathBuf {
    get_memory_dir(project).join("MEMORY.md")
}

/// Render the CC-compatible index line for one memory entry.
fn index_line(name: &str, description: &str) -> String {
    format!("- [{}]({}.md) — {}", name, name, description)
}

/// Output for `ommd memory list` (REQ-008 / FR-008-09, CC-aligned):
/// - If a non-empty MEMORY.md index exists, print it verbatim (it is the CC
///   `/memory` index; opens for editing without conversion).
/// - Otherwise scan *.md files and print CC-format index lines.
/// Returns an empty string when there is nothing to list.
pub fn list_output(project: &str) -> Result<String> {
    let index = index_path(project);
    if index.exists() {
        let text = fs::read_to_string(&index).context("Failed to read MEMORY.md")?;
        if !text.trim().is_empty() {
            return Ok(text);
        }
    }
    Ok(render_index(&list_memories(project)?))
}

fn render_index(memories: &[(String, String)]) -> String {
    let mut out = String::new();
    for (name, description) in memories {
        out.push_str(&index_line(name, description));
        out.push('\n');
    }
    out
}

/// Read a memory file
pub fn read_memory(project: &str, name: &str) -> Result<String> {
    validate_memory_name(name)?;
    let memory_dir = get_memory_dir(project);
    let path = memory_dir.join(format!("{}.md", name));
    if memory_dir::symlink_outside(&path, &memory_dir) {
        anyhow::bail!("refusing to read memory file: symlink points outside memory directory");
    }
    if !path.exists() {
        anyhow::bail!("Memory file not found: {}", name);
    }
    fs::read_to_string(path).context("Failed to read memory file")
}

/// Write a memory file, then update the MEMORY.md index (D-055: the file is
/// written first so a failed write never leaves a dangling index entry).
/// Content that already carries a frontmatter block is written verbatim;
/// otherwise a frontmatter block is generated (reusing an existing one).
pub fn write_memory(project: &str, name: &str, content: &str) -> Result<()> {
    validate_memory_name(name)?;
    let memory_dir = get_memory_dir(project);
    memory_dir::create_dir_700(&memory_dir)
        .with_context(|| format!("Failed to create {}", memory_dir.display()))?;
    let path = memory_dir.join(format!("{}.md", name));
    if memory_dir::symlink_outside(&path, &memory_dir) {
        anyhow::bail!("refusing to write memory file: symlink points outside memory directory");
    }

    let body = if split_frontmatter(content).is_some() {
        content.to_string()
    } else {
        let frontmatter = existing_frontmatter(&path).unwrap_or_else(|| new_frontmatter(name));
        format!("---\n{}---\n{}\n", serde_yaml::to_string(&frontmatter)?, content)
    };
    fs::write(&path, &body).with_context(|| format!("Failed to write {}", path.display()))?;

    let description = extract_description(&body).unwrap_or_else(|| name.to_string());
    update_memory_index(project, name, Some(&description))
}

fn new_frontmatter(name: &str) -> MemoryFrontmatter {
    MemoryFrontmatter {
        name: name.to_string(),
        description: String::new(),
        metadata: MemoryMetadata {
            node_type: default_node_type(),
            memory_type: "reference".to_string(),
        },
    }
}

fn existing_frontmatter(path: &Path) -> Option<MemoryFrontmatter> {
    let existing = fs::read_to_string(path).ok()?;
    let (yaml, _) = split_frontmatter(&existing)?;
    serde_yaml::from_str(yaml).ok()
}

/// Delete a memory file
pub fn delete_memory(project: &str, name: &str) -> Result<()> {
    validate_memory_name(name)?;
    let memory_dir = get_memory_dir(project);
    let path = memory_dir.join(format!("{}.md", name));
    if memory_dir::symlink_outside(&path, &memory_dir) {
        anyhow::bail!("refusing to delete memory file: symlink points outside memory directory");
    }
    if !path.exists() {
        anyhow::bail!("Memory file not found: {}", name);
    }
    fs::remove_file(path)?;
    update_memory_index(project, name, None) // Remove from index
}

/// Upsert (`Some`) or remove (`None`) one entry in the MEMORY.md index.
/// An existing non-empty index is edited line by line: the entry pointing at
/// `<name>.md` is replaced in place (never appended twice) and every other
/// line is kept. A missing or empty index is rebuilt from the directory scan.
fn update_memory_index(project: &str, name: &str, description: Option<&str>) -> Result<()> {
    let index = index_path(project);
    let existing = if index.exists() {
        fs::read_to_string(&index).context("Failed to read MEMORY.md")?
    } else {
        String::new()
    };
    let out = if existing.trim().is_empty() {
        render_index(&list_memories(project)?)
    } else {
        upsert_index_text(&existing, name, description)
    };
    fs::write(&index, out).context("Failed to write MEMORY.md")
}

fn upsert_index_text(existing: &str, name: &str, description: Option<&str>) -> String {
    let target = format!("]({}.md)", name);
    let mut lines: Vec<String> = Vec::new();
    let mut placed = false;
    for line in existing.lines() {
        if !line.contains(&target) {
            lines.push(line.to_string());
        } else if let (Some(d), false) = (description, placed) {
            lines.push(index_line(name, d));
            placed = true;
        }
    }
    if let (Some(d), false) = (description, placed) {
        lines.push(index_line(name, d));
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

/// Split `---\n<yaml>---\n<body>` into `(yaml, body)`.
fn split_frontmatter(content: &str) -> Option<(&str, &str)> {
    let rest = content.strip_prefix("---\n").or_else(|| content.strip_prefix("---\r\n"))?;
    let mut idx = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Some((&rest[..idx], &rest[idx + line.len()..]));
        }
        idx += line.len();
    }
    None
}

/// Extract the frontmatter `description` (single line), if non-empty.
fn extract_description(content: &str) -> Option<String> {
    let (yaml, _) = split_frontmatter(content)?;
    let value: serde_yaml::Value = serde_yaml::from_str(yaml).ok()?;
    let description = value.get("description")?.as_str()?;
    let description = description.split_whitespace().collect::<Vec<_>>().join(" ");
    (!description.is_empty()).then_some(description)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_key_for_encodes_workspace_path() {
        assert_eq!(
            project_key_for(Path::new("/home/ubuntu/Workspace/oh-my-moda")),
            "-home-ubuntu-Workspace-oh-my-moda"
        );
    }

    #[test]
    fn project_key_for_encodes_dots_underscores_spaces() {
        assert_eq!(project_key_for(Path::new("/tmp/a.b_c/d e")), "-tmp-a-b-c-d-e");
    }

    #[test]
    fn project_key_for_root() {
        assert_eq!(project_key_for(Path::new("/")), "-");
    }
}