use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

/// Upper bound for the connection attempt (NFR-041-01: ≤ 2 seconds).
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);

/// A supported IDE detected on PATH.
#[derive(Debug)]
pub struct DetectedIde {
    /// Binary name found on PATH (e.g. `code`, `idea`).
    pub bin: String,
    /// Human-readable label for messages.
    pub label: String,
}

/// Search PATH for an executable file `bin` without spawning an external
/// `which` (keeps detection working when PATH contains only a minimal dir).
fn find_on_path(bin: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

#[cfg(unix)]
fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(p: &Path) -> bool {
    p.is_file()
}

/// Detect installed IDEs by scanning PATH.
pub fn detect_ide() -> Option<DetectedIde> {
    if find_on_path("code").is_some() {
        return Some(DetectedIde {
            bin: "code".to_string(),
            label: "VS Code".to_string(),
        });
    }
    if find_on_path("jetbrains").is_some() {
        return Some(DetectedIde {
            bin: "jetbrains".to_string(),
            label: "JetBrains IDE".to_string(),
        });
    }
    for ide in ["idea", "pycharm", "webstorm", "goland", "clion", "rider"] {
        if find_on_path(ide).is_some() {
            return Some(DetectedIde {
                bin: ide.to_string(),
                label: format!("JetBrains IDE ({})", ide),
            });
        }
    }
    None
}

enum LaunchOutcome {
    /// Child exited within the timeout; carries its exit status.
    Exited(std::process::ExitStatus),
    /// Child was spawned successfully but is still running after the
    /// timeout (e.g. the IDE is starting up). We do not kill it.
    StillRunning,
}

/// Spawn the IDE binary with the current working directory as its argument
/// (open this project in the IDE). Waits at most CONNECT_TIMEOUT for the
/// child to exit; a long-running IDE is reported as launched, not killed.
fn launch_ide(bin: &str, cwd: &Path) -> std::io::Result<LaunchOutcome> {
    let mut child = oh_my_moda_config::env::subprocess::sensitive_command(bin)
        .arg(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    let start = Instant::now();
    loop {
        match child.try_wait()? {
            Some(status) => return Ok(LaunchOutcome::Exited(status)),
            None => {
                if start.elapsed() >= CONNECT_TIMEOUT {
                    return Ok(LaunchOutcome::StillRunning);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// Handle --ide mode: detect a supported IDE, attempt a real connection by
/// launching its binary on the current directory, and fall back to terminal
/// mode (warning + continue) when detection or launch fails.
pub async fn handle_ide_mode(print_text: String) {
    let start = Instant::now();
    match detect_ide() {
        Some(detected) => {
            println!("Detected {}", detected.label);
            let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            println!("Connecting to {} ({} {})...", detected.label, detected.bin, cwd.display());
            match launch_ide(&detected.bin, &cwd) {
                Ok(LaunchOutcome::Exited(status)) if status.success() => {
                    println!("Connected to {} (exit {}).", detected.label, status);
                    println!("{}", print_text);
                }
                Ok(LaunchOutcome::Exited(status)) => {
                    eprintln!(
                        "Warning: {} exited with {}. Falling back to terminal mode.",
                        detected.bin, status
                    );
                    println!("{}", print_text);
                }
                Ok(LaunchOutcome::StillRunning) => {
                    println!(
                        "Connected to {} (still starting after {}s; leaving it running).",
                        detected.label,
                        CONNECT_TIMEOUT.as_secs()
                    );
                    println!("{}", print_text);
                }
                Err(e) => {
                    eprintln!(
                        "Warning: failed to launch {}: {}. Falling back to terminal mode.",
                        detected.bin, e
                    );
                    println!("{}", print_text);
                }
            }
        }
        None => {
            eprintln!("Warning: No supported IDE detected. Falling back to terminal mode.");
            println!("{}", print_text);
        }
    }
    if start.elapsed().as_secs() >= 2 {
        eprintln!("Warning: IDE detection/connection took longer than 2s (NFR-041-01)");
    }
}
