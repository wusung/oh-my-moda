//! `ommd doctor` — installation health diagnostic (REQ-065).
//!
//! Prints an installation health report to stdout and exits 0. Covers version,
//! commit hash, platform, install path, settings source, search, auto-update
//! status, API connectivity, remote control, organisation policy and
//! subscription verification. All probes are read-only and fast (NFR-065-01:
//! the whole report is generated well under 5 s).

use crate::*;

use oh_my_moda_config::settings::Settings;
use std::env;
use std::fmt::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

/// TCP connect timeout for the API connectivity probe (FR-065-03).
const API_PROBE_TIMEOUT_SECS: u64 = 2;
/// TCP connect timeout for the remote-control availability probe (FR-065-04).
const REMOTE_CONTROL_PROBE_TIMEOUT_SECS: u64 = 1;
/// Default remote-control bind address (see `main.rs`).
const REMOTE_CONTROL_DEFAULT_ADDR: &str = "127.0.0.1:15001";
/// Organisation-policy (managed settings) default file (REQ-008 / REQ-173).
const MANAGED_SETTINGS_DEFAULT: &str = "/etc/oh-my-moda/managed-settings.json";

pub(crate) fn run() {
    let report = Settings::load_with_report(false);
    let settings_source_line = settings_source(&report);
    let settings = report.settings;

    let mut out = String::new();
    writeln!(out, "ommd doctor").unwrap();
    writeln!(out, "===========").unwrap();
    writeln!(out).unwrap();

    // FR-065-02: identity.
    writeln!(out, "Version: {}", ommd_version()).unwrap();
    writeln!(out, "Commit: {}", commit_hash()).unwrap();
    writeln!(
        out,
        "Platform: {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )
    .unwrap();
    writeln!(out, "Install path: {}", install_path().display()).unwrap();
    writeln!(out, "Install method: {}", install_method()).unwrap();
    writeln!(out, "Settings: {settings_source_line}").unwrap();

    writeln!(out).unwrap();

    // FR-065-03: search.
    writeln!(out, "Search:").unwrap();
    writeln!(out, "  Available: yes").unwrap();

    let traffic_disabled = non_essential_traffic_disabled();

    // FR-065-03: auto-updates (honors CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC per FR-065-06).
    if traffic_disabled {
        writeln!(out, "Auto-updates: disabled").unwrap();
    } else {
        writeln!(out, "Auto-updates: enabled").unwrap();
    }

    // FR-065-03 / FR-065-06: API connectivity (skipped when traffic is disabled).
    if traffic_disabled {
        writeln!(
            out,
            "API connectivity: skipped (CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1)"
        )
        .unwrap();
    } else {
        let reachable = api_connectivity_reachable(&settings);
        writeln!(out, "API connectivity: {}", bool_yes_no(reachable)).unwrap();
    }

    writeln!(out).unwrap();

    // FR-065-04: remote control.
    writeln!(out, "Remote control:").unwrap();
    writeln!(out, "  Available: {}", bool_yes_no(remote_control_available())).unwrap();
    writeln!(
        out,
        "  Authorized keys: {}",
        bool_yes_no(authorized_keys_configured())
    )
    .unwrap();
    writeln!(out, "  Feature flags: none").unwrap();

    // FR-065-05: organisation policy & subscription verification.
    writeln!(out, "Organization policy: {}", organization_policy()).unwrap();
    writeln!(
        out,
        "Subscription verification: {}",
        subscription_verification()
    )
    .unwrap();

    print!("{out}");
}

/// Git commit hash of the build, or `OMMD_COMMIT` if set, or `unknown`.
fn commit_hash() -> String {
    if let Ok(v) = env::var("OMMD_COMMIT") {
        if !v.is_empty() {
            return v;
        }
    }
    match Command::new("git").args(["rev-parse", "HEAD"]).output() {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        }
        _ => "unknown".to_string(),
    }
}

fn install_path() -> PathBuf {
    env::current_exe().unwrap_or_else(|_| PathBuf::from("ommd"))
}

/// How the `ommd` binary was installed, guessed from its location.
fn install_method() -> String {
    let exe = match env::current_exe() {
        Ok(p) => p,
        Err(_) => return "unknown".to_string(),
    };
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        if exe.starts_with(home.join(".cargo").join("bin")) {
            return "cargo".to_string();
        }
        if exe.starts_with(home.join(".local").join("state").join("oh-my-moda")) {
            return "deploy script (moda platform)".to_string();
        }
    }
    "custom".to_string()
}

fn settings_source(report: &oh_my_moda_config::settings::SettingsReport) -> String {
    match report.sources.first() {
        Some(src) => format!("{} {}", src.layer, src.path.display()),
        None => "factory defaults (no settings file)".to_string(),
    }
}

/// `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` disables non-essential traffic
/// probes (auto-updates, API connectivity) per FR-065-06.
fn non_essential_traffic_disabled() -> bool {
    env::var("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC")
        .map(|v| v.eq_ignore_ascii_case("1"))
        .unwrap_or(false)
}

fn api_connectivity_reachable(settings: &Settings) -> bool {
    let Some(addr) = endpoint_socket_addr(&settings.model_endpoint_or_default()) else {
        return false;
    };
    TcpStream::connect_timeout(&addr, Duration::from_secs(API_PROBE_TIMEOUT_SECS)).is_ok()
}

/// Extracts `host:port` from a model endpoint URL; defaults to port 443.
fn endpoint_socket_addr(endpoint: &str) -> Option<std::net::SocketAddr> {
    let no_scheme = endpoint
        .strip_prefix("http://")
        .or_else(|| endpoint.strip_prefix("https://"))
        .unwrap_or(endpoint);
    let host_port = no_scheme.split('/').next().unwrap_or(no_scheme);
    let (host, port) = host_port.rsplit_once(':').unwrap_or((host_port, "443"));
    let port: u16 = port.parse().ok()?;
    format!("{host}:{port}").to_socket_addrs().ok()?.next()
}

fn remote_control_available() -> bool {
    let addr = env::var("OMMD_REMOTE_BIND")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| REMOTE_CONTROL_DEFAULT_ADDR.to_string());
    let addr: std::net::SocketAddr = match addr.parse() {
        Ok(a) => a,
        Err(_) => return false,
    };
    TcpStream::connect_timeout(&addr, Duration::from_secs(REMOTE_CONTROL_PROBE_TIMEOUT_SECS)).is_ok()
}

fn authorized_keys_configured() -> bool {
    !crate::remote_control::load_authorized_keys().is_empty()
}

fn bool_yes_no(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}

fn organization_policy() -> String {
    if let Some(f) = env::var("OMMD_MANAGED_SETTINGS_FILE")
        .ok()
        .filter(|v| !v.is_empty())
    {
        return format!("managed {f}");
    }
    let default = PathBuf::from(MANAGED_SETTINGS_DEFAULT);
    if default.exists() {
        return format!("managed {}", default.display());
    }
    "none".to_string()
}

fn subscription_verification() -> &'static str {
    // ommd does not operate a subscription service; nothing to verify.
    "not configured"
}

#[cfg(test)]
mod tests;
