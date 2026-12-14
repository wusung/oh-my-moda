use clap::Parser;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::session::SessionCommands;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings, DEFAULT_MODEL_ENDPOINT};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_model::moda::ModaModel;
use oh_my_moda_agent::tool::{ReadTool, WriteTool, EditTool, BashTool, FsTool, GlobTool, GrepTool, WebFetchTool, EnterPlanMode, ExitPlanMode};
use oh_my_moda_cli::filter::filter_by_label;
use oh_my_moda_cli::validate::validate_prefix;
use oh_my_moda_cli::memory::MemoryCommand;
use oh_my_moda_cli::render;
use oh_my_moda_agent::cli_session_store::{atomic_write, SessionError, SessionStore};
use oh_my_moda_agent::subagent::IsolationMode;
use uuid::Uuid;
use std::sync::Arc;
use serde_json;
use crossterm::{
    cursor::MoveTo,
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent},
    execute,
    style::{Color, Print, SetForegroundColor},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use std::io::{self, stdout, Write, Read, IsTerminal};
use std::path::PathBuf;
use tracing;
use tracing_subscriber;
use dirs;
use std::env;

mod app;
mod args;
mod commands;
mod editor;
mod interactive;
mod session_helpers;
mod setup;
mod tools;
use app::*;
use args::*;
use editor::*;
use interactive::*;
use session_helpers::*;
use setup::*;
use tools::*;

const DEFAULT_SESSION_UUID: Uuid = Uuid::from_u128(1);

mod startup;
use startup::download_startup_file;

mod ide;
use ide::handle_ide_mode;

mod instance;

mod remote_control;
use remote_control::{load_authorized_keys, RemoteControlClient, RemoteControlServer};

/// Release version (SEMVER). `scripts/deploy-ommd.sh` computes the next semantic
/// version from the `v*` tags and sets `OMMD_VERSION` at build time; local/dev builds
/// fall back to the crate version.
pub fn ommd_version() -> &'static str {
    match option_env!("OMMD_VERSION") {
        Some(v) if !v.is_empty() => v,
        _ => env!("CARGO_PKG_VERSION"),
    }
}



fn preprocess_print_argv(argv: Vec<String>) -> (Vec<String>, bool) {
    let mut out = Vec::with_capacity(argv.len());
    let mut deprecated = false;
    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].as_str();
        if arg == "--print" {
            out.push("--print".to_string());
            if let Some(next) = argv.get(i + 1) {
                if !next.starts_with("-") {
                    out.push(next.clone());
                    deprecated = true;
                    i += 2;
                    continue;
                }
            }
            i += 1;
            continue;
        }
        if let Some(v) = arg.strip_prefix("--print=") {
            out.push("--print".to_string());
            if !v.is_empty() {
                out.push(v.to_string());
            }
            deprecated = true;
            i += 1;
            continue;
        }
        out.push(argv[i].clone());
        i += 1;
    }
    (out, deprecated)
}

/// 解析 `--settings` 值（Claude Code parity：file-or-json）。
/// 若值為 JSON 物件字串（以 `{` 開頭且可解析），寫入臨時檔案並回傳該路徑，
/// 使其作為 custom（最高優先級）settings source 載入；否則原樣回傳為檔案路徑。
fn resolve_settings_file(value: &std::path::Path) -> std::path::PathBuf {
    let trimmed = value.to_str().unwrap_or("").trim();
    if trimmed.starts_with('{') && serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
        let tmp_path = std::env::temp_dir().join("ommd-settings-override.json");
        if std::fs::write(&tmp_path, trimmed).is_ok() {
            return tmp_path;
        }
    }
    value.to_path_buf()
}

fn main() {
    // D-018: the terminal line discipline keeps ECHO for the whole session;
    // typed characters echo per keystroke and erase/backspace works. No
    // session-wide echo guard anymore.
    let (argv, deprecated_print) = preprocess_print_argv(std::env::args().collect());
    let args = Args::parse_from(argv);

    // Set environment variables from command line arguments
    // `--settings` accepts either a settings file path or a JSON string (Claude Code parity).
    // A JSON string is written to a temp file and loaded as the custom (highest-priority) source.
    if let Some(settings_value) = &args.settings {
        let resolved = resolve_settings_file(settings_value);
        unsafe {
            std::env::set_var("OMMD_SETTINGS_FILE", resolved.as_os_str());
        }
    }
    if let Some(sources) = &args.setting_sources {
        unsafe {
            std::env::set_var("OMMD_SETTING_SOURCES", sources);
        }
    }
    apply_max_turns(args.print, args.max_turns);
    if deprecated_print {
        eprintln!("warning: --print with a value is deprecated; use 'ommd -p \"<prompt>\"' instead (removal planned for 0.3.0)");
    }
    if args.include_partial_messages && args.output_format != "stream-json" {
        eprintln!("--include-partial-messages requires --output-format stream-json");
        std::process::exit(2);
    }
    if args.output_format != "text" && !args.print {
        eprintln!("--output-format requires --print");
        std::process::exit(2);
    }
    if args.print {
        // SAFETY: called before the tokio runtime (and any other threads) are
        // spawned, so no other thread can observe the environment concurrently.
        // Tool subprocesses inherit OMMD_NONINTERACTIVE=1 from this process.
        unsafe {
            std::env::set_var("OMMD_NONINTERACTIVE", "1");
        }
    }

    // REQ-055 / FR-055-02..04: create the session worktree before any other
    // work so every subsequent path (background daemon, --print, interactive)
    // runs with cwd inside the new worktree.
    if args.worktree.is_some() {
        if let Err(e) = setup_worktree(args.worktree.clone().flatten()) {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }

    // REQ-051 / AC-051-04: always indicate when running in safe mode.
    if args.safe_mode {
        eprintln!("Safe mode: custom configuration (settings, keybindings, hooks, skills, plugins) is disabled; running with factory defaults.");
    }

    // Handle instance commands
    if let Some(Commands::Instance(instance_cmd)) = &args.command {
        match instance_cmd {
            InstanceCommands::List => {
                let instances = instance::list_instances();
                println!("{}", serde_json::to_string_pretty(&instances).unwrap());
            }
            InstanceCommands::Start { label } => {
                let result = instance::start_instance(&label);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
            InstanceCommands::Stop { pane_id } => {
                let result = instance::stop_instance(&pane_id);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
            InstanceCommands::Restart { pane_id } => {
                let result = instance::restart_instance(&pane_id);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
            InstanceCommands::Logs { pane_id } => {
                let result = instance::logs_instance(&pane_id);
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
            }
        }
        return;
    }

    if args.background {
        // daemonize (fork/setsid) is unix-only; other platforms get a clear error
        // instead of a build failure.
        #[cfg(not(unix))]
        {
            eprintln!("Error: background sessions (--background) are currently supported only on Linux/macOS");
            std::process::exit(1);
        }
        #[cfg(unix)]
        {
            use std::io::Write as _;

            // Machine-readable stdout (subcommand path) keeps stdout clean; banner goes to stderr.
            if args.command.is_some() {
                eprintln!("Background mode started");
            } else {
                println!("Background mode started");
                let _ = std::io::stdout().flush();
            }

            use daemonize::{Daemonize, Stdio};
            use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
            let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
            // logs/ 與 ommd.log 以 0700/0600 建立（daemon 在 fork 前以呼叫者權限執行）
            let log_dir = cwd.join("logs");
            if let Err(e) = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&log_dir) {
                eprintln!("Warning: cannot create {}: {}", log_dir.display(), e);
            }
            let daemon = match std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .mode(0o600)
                .open(log_dir.join("ommd.log"))
            {
                Ok(log_file) => Daemonize::new().stderr(Stdio::from(log_file)),
                Err(e) => {
                    eprintln!("Warning: cannot open {}: {} (daemon stderr will go to /dev/null)", log_dir.join("ommd.log").display(), e);
                    Daemonize::new()
                }
            }
            // Unique pid file per invocation: a shared fixed path makes concurrent
            // invocations fail the lock (ENOLCK), which silently killed the grandchild.
            // Note: file name uses the pre-fork pid; the file CONTENT is the grandchild pid.
            .pid_file(log_dir.join(format!("ommd-{}.pid", std::process::id())))
            .working_directory(&cwd)
            .umask(0o027)
            // stdout is inherited so the daemon's stdout matches non-background output (AC-036-01);
            // stdin goes to /dev/null (built-in) and stderr to logs/ommd.log.
            .stdout(Stdio::keep());

            match daemon.start() {
                // Parent process exits inside start(); the grandchild continues into async_main.
                Ok(_) => {}
                Err(e) => {
                    eprintln!("Failed to daemonize: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }

    let runtime = tokio::runtime::Runtime::new().expect("failed to build tokio runtime");
    runtime.block_on(async_main(args));
}

#[cfg(test)]
mod tests;
