//! `ommd doctor` probes whose result depends on the environment (REQ-065
//! FR-065-03): search self-test, auto-update configuration, shell start time.

use oh_my_moda_agent::tool::{GrepTool, Tool};
use oh_my_moda_config::settings_env;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Instant;

/// Env var that disables non-essential traffic (FR-065-06).
pub(super) const TRAFFIC_ENV: &str = "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC";
/// Env var that disables the auto-updater (Claude Code compatible).
pub(super) const AUTOUPDATER_ENV: &str = "DISABLE_AUTOUPDATER";
const SEARCH_PROBE_TEXT: &str = "ommd doctor search probe\n";
const SEARCH_PROBE_PATTERN: &str = r"search\s+probe";

/// Truthy env value: `1`, `true`, `yes`, `on` (case-insensitive).
pub(crate) fn truthy(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

pub(super) fn env_truthy(key: &str) -> bool {
    std::env::var(key).map(|v| truthy(&v)).unwrap_or(false)
}

/// Runs the built-in Grep tool (the same engine the agent uses) against a probe
/// file under `base` and reports `OK (bundled)` or `failed (<reason>)`.
pub(super) async fn search_status(base: &Path) -> String {
    match search_self_test(base).await {
        Ok(()) => "OK (bundled)".to_string(),
        Err(e) => format!("failed ({e})"),
    }
}

async fn search_self_test(base: &Path) -> Result<(), String> {
    let dir = tempfile::Builder::new()
        .prefix("ommd-doctor-")
        .tempdir_in(base)
        .map_err(|e| format!("cannot create probe dir in {}: {e}", base.display()))?;
    let file = dir.path().join("probe.txt");
    std::fs::write(&file, SEARCH_PROBE_TEXT).map_err(|e| format!("cannot write probe file: {e}"))?;
    let args = serde_json::json!({
        "pattern": SEARCH_PROBE_PATTERN,
        "path": dir.path().to_string_lossy(),
    });
    let out = GrepTool::new()
        .invoke(args)
        .await
        .map_err(|e| format!("grep error: {e}"))?;
    let hits = out.get("matches").and_then(Value::as_array).map_or(0, Vec::len);
    if hits == 1 {
        Ok(())
    } else {
        Err(format!("expected 1 match, got {hits}"))
    }
}

/// Settings files in precedence order (managed first), parsed as raw JSON/YAML values.
pub(super) fn settings_json(paths: &[PathBuf]) -> Vec<(PathBuf, Value)> {
    paths
        .iter()
        .filter_map(|p| {
            let text = oh_my_moda_config::link_registry::read_to_string(p).ok()?;
            let yaml = p.extension().is_some_and(|e| e == "yaml" || e == "yml");
            let v: Value = if yaml {
                serde_yaml::from_str(&text).ok()?
            } else {
                serde_json::from_str(&text).ok()?
            };
            Some((p.clone(), v))
        })
        .collect()
}

/// The variable as set by the shell; `None` when a settings file provides it (D-145).
pub(super) fn shell_env(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|_| settings_env::source(key).is_none())
}

/// `settings` with each `env` section reduced to the variables that were applied from that file.
pub(super) fn applied_env(mut settings: Vec<(PathBuf, Value)>) -> Vec<(PathBuf, Value)> {
    for (path, v) in &mut settings {
        if let Some(env) = v.get_mut("env").and_then(Value::as_object_mut) {
            env.retain(|key, _| settings_env::source(key) == Some(path.as_path()));
        }
    }
    settings
}

/// Auto-update state, Claude Code precedence: process env, then settings
/// (`env`, `autoUpdates: false`), else `enabled`.
pub(super) fn auto_updates_status(
    env: &dyn Fn(&str) -> Option<String>,
    settings: &[(PathBuf, Value)],
) -> String {
    for key in [TRAFFIC_ENV, AUTOUPDATER_ENV] {
        if env(key).is_some_and(|v| truthy(&v)) {
            return format!("disabled (set by env: {key})");
        }
    }
    for (path, v) in settings {
        let disables = |key: &&str| match v.get("env").and_then(|e| e.get(key)) {
            Some(Value::String(s)) => truthy(s),
            Some(Value::Bool(b)) => *b,
            Some(Value::Number(n)) => n.as_i64() == Some(1),
            _ => false,
        };
        if let Some(key) = [TRAFFIC_ENV, AUTOUPDATER_ENV].into_iter().find(disables) {
            return format!("disabled (set by settings env: {key} in {})", path.display());
        }
        if v.get("autoUpdates").and_then(Value::as_bool) == Some(false) {
            return format!("disabled (set by config: autoUpdates in {})", path.display());
        }
    }
    "enabled".to_string()
}

/// `autoUpdatesChannel` from the highest-precedence settings file, default `latest`.
pub(super) fn auto_update_channel(settings: &[(PathBuf, Value)]) -> String {
    settings
        .iter()
        .find_map(|(_, v)| v.get("autoUpdatesChannel").and_then(Value::as_str))
        .unwrap_or("latest")
        .to_string()
}

/// 執行 `rm` 時的檢查（REQ-328 FR-328-15）；無法使用時含原因。
pub(super) fn rm_guard_line() -> String {
    let status = match oh_my_moda_config::rm_guard::status() {
        Some(Ok(dir)) => format!("active ({})", dir.display()),
        Some(Err(reason)) => format!("failed, commands run without it ({reason})"),
        None => "not supported on this platform".to_string(),
    };
    format!("- Check that stops rm from deleting your home directory or a system directory: {status}")
}

/// Shell chosen for the Bash tool (REQ-320 FR-320-01), and the fastest of 3 runs of an
/// empty command in it (no startup files read).
pub(super) fn shell_lines() -> String {
    let shell = oh_my_moda_config::shell::current();
    format!("- Bash tool shell: {}\n{}", shell.describe(), shell_start_line(shell))
}

fn shell_start_line(shell: &oh_my_moda_config::shell::Shell) -> String {
    let path = shell.path().display();
    let mut best: Option<u128> = None;
    for _ in 0..3 {
        let start = Instant::now();
        let status = shell
            .command("true")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if let Err(e) = status {
            return format!("- Shell start: failed ({path}: {e})");
        }
        let ms = start.elapsed().as_millis();
        best = Some(best.map_or(ms, |b| b.min(ms)));
    }
    format!(
        "- Shell start, without startup files: {} ms (fastest of 3 runs of {path} -c true)",
        best.unwrap_or(0)
    )
}
