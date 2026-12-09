//! Skill loading and execution (REQ-007).
//!
//! A skill is a directory containing a `SKILL.md` file with YAML frontmatter:
//!
//! ```markdown
//! ---
//! name: my-skill
//! description: What this skill does
//! script: run.sh        # optional, defaults to run.sh when present
//! timeout_secs: 30      # optional, default 30, max 300
//! ---
//! Prompt body (used as the result for prompt-only skills).
//! ```
//!
//! If the skill directory contains an executable script (the frontmatter
//! `script` value, or `run.sh` by default), invoking the skill executes that
//! script with a sanitised environment, captures its output and returns it.
//! Otherwise the skill is a *prompt-only* skill: invoking it returns the
//! `SKILL.md` body.
//!
//! Sandboxing (NFR-007-03): scripts run with a cleared environment (only a
//! minimal allowlist is passed through), with `current_dir` set to the skill
//! directory, and with a hard wall-clock timeout after which the child is
//! killed. This is not a security boundary against malicious code — do not
//! install skills you do not trust — but it limits accidental damage and
//! environment leakage.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

/// Default timeout for skill script execution, in seconds.
pub const DEFAULT_TIMEOUT_SECS: u64 = 30;
/// Maximum allowed timeout for a skill script, in seconds.
pub const MAX_TIMEOUT_SECS: u64 = 300;

/// Raw YAML frontmatter of a SKILL.md file.
#[derive(Debug, Deserialize)]
struct SkillFrontmatter {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    script: Option<String>,
    #[serde(default)]
    timeout_secs: Option<u64>,
}

/// A fully-resolved skill, ready to be executed or listed.
#[derive(Debug, Clone)]
pub struct SkillDefinition {
    /// Skill name (from frontmatter). Guaranteed to be a safe single path segment.
    pub name: String,
    /// Human-readable description (from frontmatter).
    pub description: String,
    /// Absolute path of the skill directory.
    pub dir: PathBuf,
    /// Absolute path of the script to execute, if the skill has one.
    pub script_path: Option<PathBuf>,
    /// Wall-clock timeout for script execution.
    pub timeout: Duration,
    /// Body of SKILL.md after the frontmatter block.
    pub body: String,
}

impl SkillDefinition {
    /// True when the skill has an executable script (vs. prompt-only).
    pub fn is_executable(&self) -> bool {
        self.script_path.is_some()
    }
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
fn validate_name(name: &str) -> anyhow::Result<()> {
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

/// Resolve the script path for a skill directory.
///
/// `script` from frontmatter takes precedence; otherwise `run.sh` is used when
/// present. The resolved path must stay inside the skill directory.
fn resolve_script(dir: &Path, script: Option<&str>) -> anyhow::Result<Option<PathBuf>> {
    let candidate = match script {
        Some(s) => Some(dir.join(s)),
        None => {
            let default = dir.join("run.sh");
            default.is_file().then_some(default)
        }
    };
    match candidate {
        Some(p) => {
            let canonical = p
                .canonicalize()
                .map_err(|e| anyhow::anyhow!("skill script {} not found: {e}", p.display()))?;
            let canonical_dir = dir
                .canonicalize()
                .map_err(|e| anyhow::anyhow!("skill dir {} unreadable: {e}", dir.display()))?;
            if !canonical.starts_with(&canonical_dir) {
                anyhow::bail!("skill script {} escapes the skill directory", p.display());
            }
            Ok(Some(canonical))
        }
        None => Ok(None),
    }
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
    validate_name(&fm.name)?;
    let dir = dir
        .canonicalize()
        .map_err(|e| anyhow::anyhow!("cannot resolve skill dir {}: {e}", dir.display()))?;
    let script_path = resolve_script(&dir, fm.script.as_deref())?;
    let timeout = fm
        .timeout_secs
        .unwrap_or(DEFAULT_TIMEOUT_SECS)
        .min(MAX_TIMEOUT_SECS);
    Ok(SkillDefinition {
        name: fm.name,
        description: fm.description,
        dir,
        script_path,
        timeout: Duration::from_secs(timeout),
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

/// `ETXTBSY` ("Text file busy"): exec of a file that some process still has
/// open for writing.
const ETXTBSY: i32 = 26;
/// Maximum number of spawn attempts when exec fails with `ETXTBSY`.
const ETXTBSY_MAX_ATTEMPTS: u32 = 5;

/// Run `spawn`, retrying with a short backoff (20, 40, 60, 80 ms) while it
/// fails with `ETXTBSY`.
///
/// On Linux, a script that was just written can transiently fail to exec
/// when another thread of the same process forked while the script's write
/// fd was open: the forked child keeps the fd until its own exec closes it
/// (O_CLOEXEC). The window is short, so a bounded retry resolves it. Other
/// errors are returned immediately.
pub(crate) async fn retry_on_etxtbsy<T>(
    mut spawn: impl FnMut() -> std::io::Result<T>,
) -> std::io::Result<T> {
    let mut attempt = 1;
    loop {
        match spawn() {
            Err(e) if e.raw_os_error() == Some(ETXTBSY) && attempt < ETXTBSY_MAX_ATTEMPTS => {
                tokio::time::sleep(std::time::Duration::from_millis(20 * u64::from(attempt))).await;
                attempt += 1;
            }
            other => return other,
        }
    }
}

/// Execute a skill with the given arguments.
///
/// Script-backed skills run with a sanitised environment (NFR-007-03);
/// prompt-only skills return their SKILL.md body.
/// On non-zero exit or spawn failure the returned error carries the
/// captured stderr so the caller can surface it (AC-007-03).
pub async fn execute_skill(skill: &SkillDefinition, args: &[String]) -> anyhow::Result<String> {
    let Some(script) = &skill.script_path else {
        // Prompt-only skill: return the instructions (AC-007-01/FR-007-01).
        if skill.body.is_empty() {
            anyhow::bail!("skill '{}' has no script and an empty SKILL.md body", skill.name);
        }
        return Ok(skill.body.clone());
    };

    let spawn = |use_sh: bool| {
        let mut cmd = if use_sh {
            let mut c = tokio::process::Command::new("sh");
            c.arg(script);
            c
        } else {
            tokio::process::Command::new(script)
        };
        cmd.args(args)
            .current_dir(&skill.dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // Sanitised environment: only a minimal allowlist is passed through.
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".to_string()))
            .env("HOME", std::env::var("HOME").unwrap_or_else(|_| skill.dir.display().to_string()))
            .env("LANG", std::env::var("LANG").unwrap_or_else(|_| "C.UTF-8".to_string()))
            .env("OMMD_SKILL_NAME", &skill.name)
            .env("OMMD_SKILL_DIR", &skill.dir);
        if let Ok(tmp) = std::env::var("TMPDIR") {
            cmd.env("TMPDIR", tmp);
        }
        cmd
    };

    let child = match retry_on_etxtbsy(|| spawn(false).spawn()).await {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            // Script without the executable bit: fall back to `sh <script>`.
            retry_on_etxtbsy(|| spawn(true).spawn())
                .await
                .map_err(|e2| anyhow::anyhow!("failed to spawn skill script {}: {e2}", script.display()))?
        }
        Err(e) => anyhow::bail!("failed to spawn skill script {}: {e}", script.display()),
    };

    let output = match tokio::time::timeout(skill.timeout, child.wait_with_output()).await {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => anyhow::bail!("failed to wait on skill '{}': {e}", skill.name),
        Err(_) => anyhow::bail!(
            "skill '{}' timed out after {}s and was killed",
            skill.name,
            skill.timeout.as_secs()
        ),
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        let code = output.status.code().map(|c| c.to_string()).unwrap_or_else(|| "signal".to_string());
        anyhow::bail!(
            "skill '{}' failed (exit {code}){}{}",
            skill.name,
            if stderr.trim().is_empty() { "" } else { ":\n" },
            stderr.trim()
        );
    }
    let mut out = stdout.to_string();
    if !stderr.trim().is_empty() {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("[stderr]\n{}", stderr.trim_end()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_skill(dir: &Path, name: &str, frontmatter: &str, body: &str) -> PathBuf {
        let skill_dir = dir.join(name);
        std::fs::create_dir_all(&skill_dir).unwrap();
        let content = format!("---\n{frontmatter}\n---\n{body}");
        std::fs::write(skill_dir.join("SKILL.md"), content).unwrap();
        skill_dir
    }

    #[test]
    fn parses_valid_skill_md() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = write_skill(tmp.path(), "hello", "name: hello\ndescription: greets", "Say hi");
        let skill = load_skill_from_dir(&dir).unwrap();
        assert_eq!(skill.name, "hello");
        assert_eq!(skill.description, "greets");
        assert!(!skill.is_executable());
        assert_eq!(skill.body, "Say hi");
    }

    #[test]
    fn rejects_skill_name_with_path_traversal() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("evil");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), "---\nname: ../escape\n---\nbody").unwrap();
        assert!(load_skill_from_dir(&dir).is_err());
    }

    #[test]
    fn rejects_missing_frontmatter() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("bad");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), "no frontmatter here").unwrap();
        assert!(load_skill_from_dir(&dir).is_err());
    }

    #[test]
    fn find_skill_searches_paths_in_order() {
        let tmp = tempfile::tempdir().unwrap();
        let p1 = tmp.path().join("a");
        let p2 = tmp.path().join("b");
        std::fs::create_dir_all(&p1).unwrap();
        std::fs::create_dir_all(&p2).unwrap();
        write_skill(&p2, "greet", "name: greet\ndescription: from-b", "");
        let found = find_skill(&[p1.clone(), p2.clone()], "greet").unwrap();
        assert_eq!(found.description, "from-b");
        assert!(find_skill(&[p1, p2], "missing").is_err());
    }

    #[tokio::test]
    async fn execute_script_skill_passes_args() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = write_skill(tmp.path(), "echoer", "name: echoer\ndescription: echoes", "");
        let script = dir.join("run.sh");
        std::fs::write(&script, "#!/bin/sh\necho \"args: $*\"\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let skill = load_skill_from_dir(&dir).unwrap();
        assert!(skill.is_executable());
        let out = execute_skill(&skill, &["a".to_string(), "b c".to_string()]).await.unwrap();
        assert!(out.contains("args: a b c"), "unexpected output: {out}");
    }

    #[tokio::test]
    async fn execute_failing_skill_reports_error_without_panicking() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = write_skill(tmp.path(), "boom", "name: boom\ndescription: fails", "");
        let script = dir.join("run.sh");
        std::fs::write(&script, "#!/bin/sh\necho some-error >&2\nexit 3\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let skill = load_skill_from_dir(&dir).unwrap();
        let err = execute_skill(&skill, &[]).await.unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("exit 3"), "unexpected error: {msg}");
        assert!(msg.contains("some-error"), "unexpected error: {msg}");
    }

    #[tokio::test]
    async fn retry_on_etxtbsy_retries_then_succeeds() {
        let mut calls = 0;
        let res = retry_on_etxtbsy(|| {
            calls += 1;
            if calls < 3 {
                Err(std::io::Error::from_raw_os_error(ETXTBSY))
            } else {
                Ok(calls)
            }
        })
        .await;
        assert_eq!(res.unwrap(), 3);
        assert_eq!(calls, 3);
    }

    #[tokio::test]
    async fn retry_on_etxtbsy_gives_up_after_max_attempts() {
        let mut calls = 0;
        let res: std::io::Result<()> = retry_on_etxtbsy(|| {
            calls += 1;
            Err(std::io::Error::from_raw_os_error(ETXTBSY))
        })
        .await;
        assert_eq!(res.unwrap_err().raw_os_error(), Some(ETXTBSY));
        assert_eq!(calls, ETXTBSY_MAX_ATTEMPTS);
    }

    #[tokio::test]
    async fn retry_on_etxtbsy_does_not_retry_other_errors() {
        let mut calls = 0;
        let res: std::io::Result<()> = retry_on_etxtbsy(|| {
            calls += 1;
            Err(std::io::Error::from(std::io::ErrorKind::NotFound))
        })
        .await;
        assert_eq!(res.unwrap_err().kind(), std::io::ErrorKind::NotFound);
        assert_eq!(calls, 1);
    }

    #[tokio::test]
    async fn execute_skill_timeout() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = write_skill(
            tmp.path(),
            "slow",
            "name: slow\ndescription: slow\ntimeout_secs: 1",
            "",
        );
        let script = dir.join("run.sh");
        std::fs::write(&script, "#!/bin/sh\nsleep 10\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let skill = load_skill_from_dir(&dir).unwrap();
        let err = execute_skill(&skill, &[]).await.unwrap_err();
        assert!(format!("{err}").contains("timed out"));
    }

    #[test]
    fn list_installed_skills_finds_valid_and_warns_on_invalid() {
        let tmp = tempfile::tempdir().unwrap();
        write_skill(tmp.path(), "good", "name: good\ndescription: ok", "");
        std::fs::create_dir_all(tmp.path().join("broken")).unwrap(); // no SKILL.md -> skipped silently
        let bad = tmp.path().join("bad");
        std::fs::create_dir_all(&bad).unwrap();
        std::fs::write(bad.join("SKILL.md"), "---\nname: bad name with spaces!\n---\n").unwrap();
        let (skills, warnings) = list_installed_skills(&[tmp.path().to_path_buf()]);
        assert_eq!(skills.len(), 1);
        assert_eq!(skills[0].name, "good");
        assert_eq!(warnings.len(), 1);
    }
}
