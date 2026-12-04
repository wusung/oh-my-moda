use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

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
    #[serde(rename = "type")]
    pub memory_type: String,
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
pub fn project_key_for(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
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

/// List all memory files
pub fn list_memories(project: &str) -> Result<Vec<(String, String)>> {
    let memory_dir = get_memory_dir(project);
    if !memory_dir.exists() {
        fs::create_dir_all(&memory_dir)?;
        return Ok(Vec::new());
    }

    let mut memories = Vec::new();
    for entry in fs::read_dir(&memory_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "md") {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let content = fs::read_to_string(&path)?;
            let description = extract_description(&content).unwrap_or_default();
            memories.push((name, description));
        }
    }
    Ok(memories)
}

/// Read a memory file
pub fn read_memory(project: &str, name: &str) -> Result<String> {
    validate_memory_name(name)?;
    let memory_dir = get_memory_dir(project);
    let path = memory_dir.join(format!("{}.md", name));
    if !path.exists() {
        anyhow::bail!("Memory file not found");
    }
    fs::read_to_string(path).context("Failed to read memory file")
}

/// Write a memory file
pub fn write_memory(project: &str, name: &str, content: &str) -> Result<()> {
    validate_memory_name(name)?;
    let memory_dir = get_memory_dir(project);
    fs::create_dir_all(&memory_dir)?;
    let path = memory_dir.join(format!("{}.md", name));

    // Parse existing frontmatter or create new
    let frontmatter = if path.exists() {
        let existing_content = fs::read_to_string(&path)?;
        serde_yaml::from_str::<MemoryFrontmatter>(&existing_content.split("---").nth(1).unwrap_or(""))
            .unwrap_or_else(|_| MemoryFrontmatter {
                name: name.to_string(),
                description: String::new(),
                metadata: MemoryMetadata {
                    memory_type: "reference".to_string(),
                },
            })
    } else {
        MemoryFrontmatter {
            name: name.to_string(),
            description: String::new(),
            metadata: MemoryMetadata {
                memory_type: "reference".to_string(),
            },
        }
    };

    // Update MEMORY.md
    update_memory_index(project, name, &frontmatter.description)?;

    // Write file
    let mut file = File::create(&path)?;
    writeln!(file, "---")?;
    writeln!(file, "{}---", serde_yaml::to_string(&frontmatter)?)?;
    writeln!(file, "{}", content)?;
    Ok(())
}

/// Delete a memory file
pub fn delete_memory(project: &str, name: &str) -> Result<()> {
    validate_memory_name(name)?;
    let memory_dir = get_memory_dir(project);
    let path = memory_dir.join(format!("{}.md", name));
    if !path.exists() {
        anyhow::bail!("Memory file not found");
    }
    fs::remove_file(path)?;
    update_memory_index(project, name, "")?; // Remove from index
    Ok(())
}

/// Update MEMORY.md index
fn update_memory_index(project: &str, name: &str, description: &str) -> Result<()> {
    let memory_dir = get_memory_dir(project);
    let index_path = memory_dir.join("MEMORY.md");
    let mut memories = list_memories(project)?;

    // Remove existing entry
    memories.retain(|(n, _)| n != name);
    if !description.is_empty() {
        memories.push((name.to_string(), description.to_string()));
    }

    // Sort by name
    memories.sort_by(|a, b| a.0.cmp(&b.0));

    // Write index
    let mut file = File::create(&index_path)?;
    writeln!(file, "# Project Memory Index")?;
    writeln!(file, "")?;
    for (name, description) in memories {
        writeln!(file, "- [{}]({}.md) — {}", name, name, description)?;
    }
    Ok(())
}

/// Extract description from memory file
fn extract_description(content: &str) -> Option<String> {
    let frontmatter_end = content.find("---\n").and_then(|start| {
        content[start + 4..].find("---\n").map(|end| start + 4 + end + 4)
    }).unwrap_or(0);
    let frontmatter = &content[..frontmatter_end];
    let yaml_content = frontmatter.trim_start_matches("---\n").trim_end_matches("---\n");
    let frontmatter: MemoryFrontmatter = serde_yaml::from_str(yaml_content).unwrap_or_else(|_| MemoryFrontmatter {
        name: String::new(),
        description: String::new(),
        metadata: MemoryMetadata {
            memory_type: "reference".to_string(),
        },
    });
    if frontmatter.description.is_empty() {
        None
    } else {
        Some(frontmatter.description)
    }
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