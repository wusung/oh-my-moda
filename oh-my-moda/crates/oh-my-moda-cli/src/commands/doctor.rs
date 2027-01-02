//! `ommd doctor` — installation health diagnostic (REQ-065).
//!
//! Prints an installation health report to stdout and exits 0. Output format
//! follows REQ-065「輸出範例與格式規則」(aligned with Claude Code 2.1.353
//! `claude doctor`): `Key: value` lines, untitled sections with `- ` items,
//! status words instead of yes/no, a closing summary sentence. All probes are
//! read-only and fast (NFR-065-01: well under 5 s).

mod agent_files;
mod checks;
mod permission_rules;
mod providers;

use crate::*;

pub(crate) use checks::truthy;
use checks::TRAFFIC_ENV;
use oh_my_moda_config::managed_path::{managed_settings_path, SYSTEM_MANAGED_SETTINGS};
use oh_my_moda_config::settings::{AccessDenied, Settings, SettingsReport};
use std::env;
use std::fmt::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::time::Duration;

/// TCP connect timeout for the API connectivity probe (FR-065-03).
const API_PROBE_TIMEOUT_SECS: u64 = 2;
/// TCP connect timeout for the remote-control availability probe (FR-065-04).
const REMOTE_CONTROL_PROBE_TIMEOUT_SECS: u64 = 1;
/// Default remote-control bind address (see `app.rs`).
const REMOTE_CONTROL_DEFAULT_ADDR: &str = "127.0.0.1:15001";
/// Embedded by `build.rs`: commit of the source tree this binary was built from.
const BUILD_COMMIT: &str = env!("OMMD_BUILD_COMMIT");

pub(crate) async fn run(licenses: bool) {
    if licenses {
        print!("{}", oh_my_moda_config::provider_catalog::LICENSE);
        return;
    }
    print!("{}", doctor_report().await);
}

/// `ommd doctor` 報告文字（與 `run` 同一份邏輯；可被單元測試呼叫而不偵測 stdout）。
pub(crate) async fn doctor_report() -> String {
    let report = Settings::load_with_report(false);
    let mut issues = 0usize;
    let mut out = String::new();
    writeln!(out, "ommd doctor\n").unwrap();

    // FR-065-02: identity.
    let method = install_method();
    writeln!(out, "Running: {method} ({})", ommd_version()).unwrap();
    writeln!(out, "Commit: {}", commit_hash()).unwrap();
    writeln!(out, "Platform: {}", platform()).unwrap();
    writeln!(out, "Path: {}", install_dir()).unwrap();
    writeln!(out, "Config install method: not configured — ommd does not record an install method").unwrap();

    // FR-065-03: search, auto-updates.
    let search = checks::search_status(&env::temp_dir()).await;
    issues += usize::from(search.starts_with("failed"));
    writeln!(out, "Search: {search}").unwrap();
    let paths: Vec<PathBuf> = report.sources.iter().map(|s| s.path.clone()).collect();
    let settings_json = checks::settings_json(&paths);
    let settings_json = checks::applied_env(settings_json);
    let auto = checks::auto_updates_status(&checks::shell_env, &settings_json);
    writeln!(out, "Auto-updates: {auto}").unwrap();
    writeln!(out, "Auto-update channel: {}", checks::auto_update_channel(&settings_json)).unwrap();
    writeln!(out, "Last update attempt: not recorded — ommd update does not keep an attempt log").unwrap();

    // FR-065-05: organisation policy.
    writeln!(out, "Managed settings (remote): not fetched — ommd has no remote managed settings service").unwrap();
    let policy = organization_policy(&report);
    issues += usize::from(policy.starts_with("failed"));
    writeln!(out, "Organization policy: {policy}").unwrap();

    // D-177 Redo：doctor 也輸出設定載入警告（managed 非布林鍵等），但不中止，且警告不計入
    // issues（rc 維持 0，REQ-167 AC-167-07）。
    let (invalid, other) = report.invalid_and_other_warnings();
    for w in other.into_iter().cloned().chain(crate::setup::managed_gate::doctor_warnings()) {
        writeln!(out, "- warning: {w}").unwrap();
    }
    if !invalid.is_empty() {
        writeln!(out, "\nInvalid settings").unwrap();
    }
    for w in invalid {
        writeln!(out, "- {w}").unwrap();
    }

    write!(out, "{}", permission_rules::section(&report.issues)).unwrap(); // REQ-401 FR-401-06

    // REQ-332 FR-332-03：代理定義檔的略過清單與警告。
    writeln!(out, "\nAgent files").unwrap();
    for line in agent_files::lines() {
        writeln!(out, "{line}").unwrap();
    }

    // FR-065-03 / FR-065-06: API connectivity (not tested when traffic is disabled).
    writeln!(out, "\nAPI connectivity").unwrap();
    writeln!(out, "{}", api_connectivity_line(&report.settings)).unwrap();

    // REQ-323 FR-323-40：自訂供應商的主機與金鑰來源（不列標頭值與金鑰，也不連線）。
    let providers = providers::providers_section(&report.settings);
    if !providers.is_empty() {
        writeln!(out, "\nCustom Providers").unwrap();
        write!(out, "{providers}").unwrap();
    }

    // REQ-325 FR-325-07：型錄資料日期與來源。
    writeln!(out, "\nProvider catalog").unwrap();
    writeln!(out, "{}", providers::catalog_line()).unwrap();

    // FR-065-04 / FR-065-05: remote control & subscription verification.
    writeln!(out, "\nRemote Control").unwrap();
    writeln!(out, "Remote Control requires authorized keys in OMMD_REMOTE_KEYS or ~/.config/ommd/remote-authorized-keys.").unwrap();
    writeln!(out, "- Listener: {}", remote_control_listener()).unwrap();
    let keys = if authorized_keys_configured() { "configured" } else { "not configured" };
    writeln!(out, "- Authorized keys: {keys}").unwrap();
    writeln!(out, "- Subscription verification: not configured — ommd has no subscription service").unwrap();
    writeln!(out, "- Feature flags: none — ommd has no feature-flag service").unwrap();

    writeln!(out, "\nThis machine").unwrap();
    writeln!(out, "{}", checks::shell_lines()).unwrap();
    let rm_guard = checks::rm_guard_line();
    issues += usize::from(rm_guard.contains(": failed"));
    writeln!(out, "{rm_guard}").unwrap();

    writeln!(out, "\n{}", summary_line(issues)).unwrap();
    writeln!(out, "\nTo re-check after changing settings or environment, run ommd doctor again.").unwrap();
    out
}

fn summary_line(issues: usize) -> String {
    match issues {
        0 => "No installation issues found.".to_string(),
        1 => "1 installation issue found.".to_string(),
        n => format!("{n} installation issues found."),
    }
}

/// Build commit (12 chars): `OMMD_COMMIT` runtime override, else the commit
/// embedded at build time, else `unknown`. Never depends on the cwd.
fn commit_hash() -> String {
    pick_commit(env::var("OMMD_COMMIT").ok(), BUILD_COMMIT)
}

fn pick_commit(override_commit: Option<String>, build: &str) -> String {
    let full = override_commit
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| build.trim().to_string());
    if full.is_empty() {
        "unknown".to_string()
    } else {
        full.chars().take(12).collect()
    }
}

/// `<os>-<arch>` with Claude Code naming (`linux-x64`, `darwin-arm64`).
fn platform() -> String {
    let os = match env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let arch = match env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{os}-{arch}")
}

/// Directory containing the running `ommd` executable.
fn install_dir() -> String {
    match env::current_exe() {
        Ok(p) => p.parent().map(|d| d.display().to_string()).unwrap_or_else(|| p.display().to_string()),
        Err(e) => format!("unknown — {e}"),
    }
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
            return "deploy".to_string();
        }
    }
    "custom".to_string()
}

fn api_connectivity_line(settings: &Settings) -> String {
    if checks::env_truthy(TRAFFIC_ENV) {
        return format!("- Not tested: {TRAFFIC_ENV} is set");
    }
    let endpoint = settings.model_endpoint_or_default();
    // D-113、D-242：連線測試不帶金鑰，照常執行；另外標示模型請求會被拒絕。
    let blocked = match settings.endpoint_problem() {
        Some(AccessDenied::ModaKey(b)) => format!(
            " (blocked: the endpoint comes from ANTHROPIC_BASE_URL, but the key comes from {}; set OMMD_BASE_URL to use it)",
            b.key_label()
        ),
        Some(AccessDenied::UntrustedEndpoint(b)) => format!(" (not trusted: set by {}; your API key will not be sent)", b.settings_file.display()),
        None => String::new(),
    };
    let Some(addr) = endpoint_socket_addr(&endpoint) else {
        return format!("- {endpoint}: failed (invalid endpoint){blocked}");
    };
    match TcpStream::connect_timeout(&addr, Duration::from_secs(API_PROBE_TIMEOUT_SECS)) {
        Ok(_) => format!("- {endpoint}: OK{blocked}"),
        Err(e) => format!("- {endpoint}: failed ({e}){blocked}"),
    }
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

fn remote_control_listener() -> String {
    let addr = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_BIND")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| REMOTE_CONTROL_DEFAULT_ADDR.to_string());
    let Ok(sock) = addr.parse::<std::net::SocketAddr>() else {
        return format!("failed (invalid OMMD_REMOTE_BIND: {addr})");
    };
    match TcpStream::connect_timeout(&sock, Duration::from_secs(REMOTE_CONTROL_PROBE_TIMEOUT_SECS)) {
        Ok(_) => format!("OK ({addr})"),
        Err(_) => format!("not running ({addr})"),
    }
}

fn authorized_keys_configured() -> bool {
    !crate::remote_control::load_authorized_keys().is_empty()
}

/// Managed settings loaded → `OK`; present but not loadable → `failed`; else `not configured`.
/// Managed layer 有 `startup_error`（例如 `allowManagedHooksOnly` 不是布林）時不顯示純粹的 `OK`；
/// 警告由 `doctor_report` 同一份 `report.warnings` 輸出，doctor 仍以 0 結束（REQ-167 AC-167-07）。
fn organization_policy(report: &SettingsReport) -> String {
    let managed_error = report.settings.hook_policy.startup_error();
    if let Some(src) = report.sources.iter().find(|s| s.layer == "managed") {
        return match managed_error {
            Some(err) => format!(
                "managed 設定有誤（已視為 true，doctor 不中止）：{}（managed settings: {}）",
                err,
                src.path.display()
            ),
            None => format!("OK (managed settings: {})", src.path.display()),
        };
    }
    match managed_settings_path() {
        Some(f) => format!("failed (managed settings could not be loaded: {})", f.display()),
        None => format!("not configured — no managed settings file at {SYSTEM_MANAGED_SETTINGS}"),
    }
}

#[cfg(test)]
mod tests;
