use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::fs;
use std::path::{Path, PathBuf};

use crate::tool::Tool;

/// Overrides the memory directory when set (used by tests and sandboxed runs).
const MEMORY_DIR_ENV: &str = "OMMD_MEMORY_DIR";

/// Derives the project memory directory (D-016; implements the default
/// derivation shared by FR-178-04/06).
///
/// Rules:
/// 1. Walk up from `cwd` to the nearest directory containing `.git`:
///    - `.git` is a directory → that directory is the root;
///    - `.git` is a file → parse its `gitdir: <path>` line (a relative path
///      resolves against the directory holding the `.git` file), then read
///      `<gitdir>/commondir` (a relative path resolves against `<gitdir>`)
///      to obtain the common dir; root = the common dir's parent. Any
///      failure in this chain → the directory holding the `.git` file is
///      the root (never an error, never a fallback elsewhere);
///    - no `.git` found on the walk → root = `cwd`.
/// 2. key = the root's absolute path string with every char outside
///    `[A-Za-z0-9]` replaced by `-`. Identical rule to `project_key_for` in
///    `oh-my-moda-cli/src/memory.rs`; duplicated here because crates must not
///    import across the boundary (keep the two in sync by hand).
/// 3. Returns `<home>/.claude/projects/<key>/memory`.
/// 4. Never spawns a `git` subprocess (pure filesystem probing).
///
/// Returns `None` when `home` is not usable, so callers can skip
/// auto-capture instead of writing to a fixed fallback path.
pub fn memory_dir_for(cwd: &Path, home: &Path) -> Option<PathBuf> {
    if home.as_os_str().is_empty() {
        return None;
    }
    let root = memory_root(cwd);
    Some(
        home.join(".claude")
            .join("projects")
            .join(project_key_for(&root))
            .join("memory"),
    )
}

/// Same encoding rule as `oh-my-moda-cli/src/memory.rs::project_key_for`
/// (`[A-Za-z0-9]` kept, everything else → `-`). Duplicated, not imported.
fn project_key_for(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// FR-178-04：以 `cwd` 所在 git 根目錄（無 `.git` 則用 `cwd` 本身）編碼為專案鍵，
/// 供 `ommd memory` 不帶 `--project` 時決定預設專案。
pub fn default_project_key(cwd: &Path) -> String {
    project_key_for(&memory_root(cwd))
}

/// Nearest ancestor of `cwd` containing `.git`, with worktree resolution.
fn memory_root(cwd: &Path) -> PathBuf {
    let start = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
    let mut cur = start.as_path();
    loop {
        let dot_git = cur.join(".git");
        if dot_git.is_dir() {
            return cur.to_path_buf();
        }
        if dot_git.is_file() {
            return worktree_root_from_gitfile(cur, &dot_git);
        }
        match cur.parent() {
            Some(parent) => cur = parent,
            None => return start,
        }
    }
}

/// `.git` is a file: parse `gitdir:` then `<gitdir>/commondir`.
/// Any failure resolves to the directory holding the `.git` file (spec §2a).
fn worktree_root_from_gitfile(holder: &Path, gitfile: &Path) -> PathBuf {
    let holder_owned = || holder.to_path_buf();

    let content = match fs::read_to_string(gitfile) {
        Ok(c) => c,
        Err(_) => return holder_owned(),
    };
    let gitdir_raw = match content
        .lines()
        .find_map(|l| l.trim().strip_prefix("gitdir:"))
        .map(str::trim)
    {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => return holder_owned(),
    };
    let gitdir_path = {
        let p = PathBuf::from(gitdir_raw);
        if p.is_absolute() { p } else { holder.join(p) }
    };
    let gitdir = gitdir_path.canonicalize().unwrap_or(gitdir_path);

    let common_raw = match fs::read_to_string(gitdir.join("commondir")) {
        Ok(c) => {
            let trimmed = c.trim().to_string();
            if trimmed.is_empty() {
                return holder_owned();
            }
            trimmed
        }
        Err(_) => return holder_owned(),
    };
    let common_path = {
        let p = PathBuf::from(common_raw);
        if p.is_absolute() { p } else { gitdir.join(p) }
    };
    let common = match common_path.canonicalize() {
        Ok(c) => c,
        Err(_) => return holder_owned(),
    };
    match common.parent() {
        Some(parent) => parent.to_path_buf(),
        None => holder_owned(),
    }
}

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
    /// `None` when no usable memory directory could be derived (home not
    /// resolvable) — auto-capture is disabled, never a fixed-path fallback.
    memory_dir: Option<PathBuf>,
}

#[derive(Debug)]
struct ExtractedMemory {
    name: String,
    description: String,
    content: String,
    why: String,
    how_to_apply: String,
}

impl MemoryTool {
    /// Creates a MemoryTool targeting an explicit directory (tests).
    pub fn with_dir(memory_dir: PathBuf) -> Self {
        Self {
            memory_dir: Some(memory_dir),
        }
    }

    /// Creates a MemoryTool with auto-capture disabled. Emits a one-line
    /// stderr warning; writes nothing.
    fn disabled(reason: &str) -> Self {
        oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: warning: auto memory capture disabled ({reason})"));
        Self { memory_dir: None }
    }

    /// 專案自動記憶的目錄（D-135：其中的 Markdown 檔不算受保護路徑）；不印警告、不建立目錄。
    pub(crate) fn dir_from_env(cwd: &Path, home: Option<&Path>) -> Option<PathBuf> {
        let set = std::env::var_os(MEMORY_DIR_ENV).filter(|d| !d.is_empty());
        set.map(|d| cwd.join(d)).or_else(|| memory_dir_for(cwd, home?))
    }

    /// `$OMMD_MEMORY_DIR` (legacy `OMD_MEMORY_DIR` honored with a warning; non-empty) wins; otherwise derives the project
    /// memory directory from cwd + home. Unresolvable home disables
    /// auto-capture with a one-line warning — never a fixed path.
    pub fn from_env() -> Self {
        if oh_my_moda_config::restricted::active() {
            return Self::disabled("memory is not available in restricted mode");
        }
        if let Some(dir) = oh_my_moda_config::env::lookup_env(MEMORY_DIR_ENV) {
            if !dir.is_empty() {
                return Self::with_dir(PathBuf::from(dir));
            }
        }
        let cwd = crate::exec_cwd::current().unwrap_or_else(|_| PathBuf::from("."));
        match dirs::home_dir() {
            Some(home) => match memory_dir_for(&cwd, &home) {
                Some(dir) => Self::with_dir(dir),
                None => Self::disabled("memory directory not derivable (home path not usable)"),
            },
            None => Self::disabled("home directory not resolvable"),
        }
    }

    fn index_path(dir: &Path) -> PathBuf {
        dir.join("MEMORY.md")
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

    fn write_memory(dir: &Path, mem: &ExtractedMemory) -> anyhow::Result<PathBuf> {
        fs::create_dir_all(dir)?;
        let path = dir.join(format!("{}.md", mem.name));
        fs::write(&path, Self::render(mem))?;
        Self::update_index(dir, mem)?;
        Ok(path)
    }

    fn update_index(dir: &Path, mem: &ExtractedMemory) -> anyhow::Result<()> {
        let index = Self::index_path(dir);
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
    fn name(&self) -> String {
        "memory".to_string()
    }

    fn description(&self) -> String {
        "Persist key decisions from the current conversation as a memory file in the project's memory directory, and update the MEMORY.md index.".to_string()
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

    /// 只存取記憶目錄，不是使用者指定的檔案（D-148）。
    fn file_use(&self, _args: &Value) -> crate::tool::FileUse {
        crate::tool::FileUse::None
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let Some(dir) = self.memory_dir.as_ref() else {
            return Ok(json!({
                "written": false,
                "reason": "auto memory disabled: home directory not resolvable"
            }));
        };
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
                let path = Self::write_memory(dir, &mem)?;
                Ok(json!({
                    "written": true,
                    "path": path.to_string_lossy(),
                    "name": mem.name,
                    "index": Self::index_path(dir).to_string_lossy(),
                }))
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests;
