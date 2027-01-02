//! Skill loading (REQ-007).
//!
//! A skill is a directory containing a `SKILL.md` file with YAML frontmatter:
//!
//! ```markdown
//! ---
//! name: my-skill
//! description: What this skill does
//! ---
//! Prompt body.
//! ```
//!
//! Invoking a skill only loads the body (D-413): nothing in the directory is run. A skill runs a
//! script through the `Bash` tool or an inline command in its body, both of which go through the
//! permission rules, the sandbox and managed settings. The former `script` and `timeout_secs`
//! fields and the implicit `run.sh` are ignored, see [`ignored_script_fields`].

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Raw YAML frontmatter of a SKILL.md file.
#[derive(Debug, Deserialize)]
struct SkillFrontmatter {
    /// 省略時取目錄名（對標 Claude Code）。
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    description: String,
    /// 外掛宣告的安裝命令（REQ-121：`plugin install --json` 的 commandPrinted/commandFailed 依此執行）。
    #[serde(default)]
    install: Option<String>,
}

/// A fully-resolved skill, ready to be loaded or listed.
#[derive(Debug, Clone)]
pub struct SkillDefinition {
    /// Skill name (from frontmatter). Guaranteed to be a safe single path segment.
    pub name: String,
    /// Human-readable description (from frontmatter).
    pub description: String,
    /// Absolute path of the skill directory.
    pub dir: PathBuf,
    /// 外掛宣告的安裝命令（SKILL.md frontmatter `install` 欄位；REQ-121）。
    pub install: Option<String>,
    /// Body of SKILL.md after the frontmatter block.
    pub body: String,
}

/// Split a SKILL.md document into (frontmatter, body).
///
/// The file must start with a `---` line; the frontmatter ends at the next `---` line.
fn split_frontmatter(content: &str) -> anyhow::Result<(&str, &str)> {
    let content = content.trim_start_matches('\u{feff}');
    let mut offset = 0usize;
    let mut lines = content.lines();
    if lines.next().map(str::trim) != Some("---") {
        anyhow::bail!("SKILL.md must start with a '---' frontmatter marker");
    }
    offset += 4; // "---\n"
    let mut frontmatter_end = None;
    for line in lines {
        let line_start = offset;
        let line_len = line.len() + 1; // assumes \n line endings; \r is stripped by trim()
        offset += line_len;
        if line.trim() == "---" {
            frontmatter_end = Some((line_start, offset));
            break;
        }
    }
    let (fm_end, body_start) = frontmatter_end
        .ok_or_else(|| anyhow::anyhow!("SKILL.md frontmatter is not terminated by a '---' line"))?;
    Ok((&content[4..fm_end], &content[body_start..]))
}

/// A skill name must be a single safe path segment.
pub fn validate_name(name: &str) -> anyhow::Result<()> {
    if name.is_empty() {
        anyhow::bail!("skill name must not be empty");
    }
    if name.len() > 64 {
        anyhow::bail!("skill name too long (max 64 chars)");
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        anyhow::bail!("skill name '{name}' contains invalid characters (allowed: a-z A-Z 0-9 - _ .)");
    }
    if name == "." || name == ".." || name.starts_with('.') {
        anyhow::bail!("skill name '{name}' is not allowed");
    }
    Ok(())
}

/// 以前叫用時會直接執行、現在忽略的腳本檔名，以及是否寫了 `timeout_secs`（D-413）。
///
/// `implicit`：沒有寫 `script` 時，目錄中的 `run.sh` 以前是否也會執行。內文已提到 `run.sh` 的視為自行呼叫。
pub(crate) fn ignored_script_fields(dir: &Path, implicit: bool, body: &str) -> (Option<String>, bool) {
    let content = std::fs::read_to_string(dir.join("SKILL.md")).unwrap_or_default().replace("\r\n", "\n");
    let front: Option<serde_yaml::Value> = split_frontmatter(&content).ok().and_then(|(front, _)| serde_yaml::from_str(front).ok());
    let field = |key: &str| front.as_ref().and_then(|f| f.get(key));
    let explicit = field("script").and_then(|v| v.as_str()).map(str::to_string);
    let default = || (implicit && !body.contains("run.sh") && dir.join("run.sh").is_file()).then(|| "run.sh".to_string());
    (explicit.or_else(default), field("timeout_secs").is_some())
}

/// Load and validate the skill defined in `dir`.
pub fn load_skill_from_dir(dir: &Path) -> anyhow::Result<SkillDefinition> {
    let skill_md = dir.join("SKILL.md");
    let content = std::fs::read_to_string(&skill_md)
        .map_err(|e| anyhow::anyhow!("cannot read {}: {e}", skill_md.display()))?;
    let content = content.replace("\r\n", "\n");
    let (fm_str, body) = split_frontmatter(&content)?;
    let fm: SkillFrontmatter = serde_yaml::from_str(fm_str)
        .map_err(|e| anyhow::anyhow!("invalid SKILL.md frontmatter in {}: {e}", skill_md.display()))?;
    let dir = dir
        .canonicalize()
        .map_err(|e| anyhow::anyhow!("cannot resolve skill dir {}: {e}", dir.display()))?;
    let name = fm.name.unwrap_or_else(|| dir.file_name().unwrap_or_default().to_string_lossy().into_owned());
    validate_name(&name)?;
    Ok(SkillDefinition {
        name,
        description: fm.description,
        dir,
        install: fm.install,
        body: body.trim().to_string(),
    })
}

/// Find a skill by name across the configured search paths.
pub fn find_skill(paths: &[PathBuf], name: &str) -> anyhow::Result<SkillDefinition> {
    validate_name(name)?;
    for base in paths {
        let dir = base.join(name);
        if dir.join("SKILL.md").is_file() {
            return load_skill_from_dir(&dir);
        }
    }
    anyhow::bail!(
        "skill '{name}' not found (searched: {})",
        paths
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
}

/// List all installed skills across the configured search paths.
/// Unreadable or invalid skills are skipped (reported in the second return value).
pub fn list_installed_skills(paths: &[PathBuf]) -> (Vec<SkillDefinition>, Vec<String>) {
    let mut skills = Vec::new();
    let mut warnings = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for base in paths {
        let entries = match std::fs::read_dir(base) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() || !dir.join("SKILL.md").is_file() {
                continue;
            }
            match load_skill_from_dir(&dir) {
                Ok(skill) => {
                    if seen.insert(skill.name.clone()) {
                        skills.push(skill);
                    }
                }
                Err(e) => warnings.push(format!("{}: {e}", dir.display())),
            }
        }
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    (skills, warnings)
}

#[cfg(test)]
mod tests;
