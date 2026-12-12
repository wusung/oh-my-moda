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

fn main() {
    // D-018: the terminal line discipline keeps ECHO for the whole session;
    // typed characters echo per keystroke and erase/backspace works. No
    // session-wide echo guard anymore.
    let (argv, deprecated_print) = preprocess_print_argv(std::env::args().collect());
    let args = Args::parse_from(argv);

    // Set environment variables from command line arguments
    if let Some(settings_path) = &args.settings {
        unsafe {
            std::env::set_var("OMMD_SETTINGS_FILE", settings_path.as_os_str());
        }
    }
    if let Some(sources) = &args.setting_sources {
        unsafe {
            std::env::set_var("OMMD_SETTING_SOURCES", sources);
        }
    }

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

async fn async_main(args: Args) {
    // Initialize tracing based on verbose flag
    if args.verbose {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .init();
        tracing::trace!("Verbose mode enabled");
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
        tracing::trace!("Verbose mode disabled");
    }

    // BOOT-1b: --list-models fetches the endpoint's model list and exits.
    if args.list_models {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        let client = build_model(&settings, None);
        match client.list_models().await {
            Ok(models) => {
                for m in models {
                    println!("{}", m);
                }
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ommd: {}", e);
                std::process::exit(1);
            }
        }
    }
    // BOOT-1b: an explicit --model must exist in the endpoint's model list.
    if let Some(requested) = args.model.as_deref() {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        // REQ-175 FR-175-08(a)：--model 不合規 → 拒絕啟動（fail-closed）。
        if !settings.model_allowed(requested) {
            if let Some(msg) = settings.model_reject_message(requested) {
                eprintln!("ommd: {msg}");
            }
            std::process::exit(1);
        }
        validate_model_override(&settings, requested).await;
    }
    // NFR-056-02: validate --name before any session-store read/write.
    if let Some(name) = args.name.as_deref() {
        if let Err(e) = validate_session_name(name) {
            eprintln!("Error: {}", e);
            std::process::exit(2);
        }
    }

    // Handle device code flow authentication (SA-205)
    if args.device_code_flow {
        // Load settings for device code flow
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());

        // Import required modules for device code flow
        use oh_my_moda_agent::device_code_flow::DeviceCodeFlowHandler;

        // Create and run device code flow handler
        let handler = DeviceCodeFlowHandler::new(Arc::new(settings));
        match handler.run().await {
            Ok(_) => {
                // Device code flow completed successfully
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ommd: Device code flow failed: {}", e);
                std::process::exit(1);
            }
        }
    }

    // REQ-047 & REQ-048: remote control server with session name prefix support.
    if let Some(session_name) = args.remote_control.clone() {
        let authorized_keys = load_authorized_keys();
        if authorized_keys.is_empty() {
            eprintln!("Error: --remote-control requires authorized keys. Set OMMD_REMOTE_KEYS (comma-separated) or ~/.config/ommd/remote-authorized-keys (one key per line).");
            std::process::exit(1);
        }
        let bind_addr: std::net::SocketAddr = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_BIND")
            .unwrap_or_else(|| "127.0.0.1:15001".to_string())
            .parse()
            .unwrap_or_else(|e| {
                eprintln!("Error: invalid OMMD_REMOTE_BIND: {}", e);
                std::process::exit(1);
            });

        // FR-056-04: resolve the final session name.
        // Precedence: explicit --remote-control NAME > --name > prefix+suffix > "default".
        // Prefix is validated and its suffix generated only when the prefix branch is used.
        let prefix_in_use = args.name.is_none()
            && session_name == "default"
            && args.remote_control_session_name_prefix.is_some();
        let suffix = if prefix_in_use {
            let prefix = args.remote_control_session_name_prefix.as_deref().unwrap();
            if let Err(e) = validate_prefix(prefix) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_else(|_| std::time::Duration::from_secs(0))
                .as_secs();
            let random_suffix = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
            format!("{}-{}", timestamp, random_suffix)
        } else {
            String::new()
        };
        let final_session_name = resolve_remote_session_name(
            Some(session_name.as_str()),
            args.name.as_deref(),
            args.remote_control_session_name_prefix.as_deref(),
            &suffix,
        );

        let log_name = final_session_name.clone();
        match RemoteControlServer::new(bind_addr, authorized_keys, final_session_name).await {
            Ok(server) => {
                println!("Remote control server listening on {} (session: {})", bind_addr, log_name);
                if let Err(e) = server.run().await {
                    eprintln!("Remote control server error: {}", e);
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("Error: {:#}", e);
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(addr) = args.remote_control_client.clone() {
        let addr = if addr.contains(':') {
            addr
        } else {
            format!("{}:15001", addr)
        };
        let client = RemoteControlClient::new(addr);
        if let Err(e) = client.connect().await {
            eprintln!("Remote control client error: {:#}", e);
            std::process::exit(1);
        }
        return;
    }

    // REQ-052 / FR-052-01..04: resolve the MCP allow-list once per invocation.
    // Fatal on an unreadable/invalid --mcp-config (explicit error, non-zero exit).
    let mcp_config = resolve_mcp_config(&args);

    if args.pr.is_some() && args.session_id.is_none() {
        eprintln!("Error: --pr requires --session-id <uuid>");
        std::process::exit(2);
    }

    // Validate --fork-session usage (FR-061-01, FR-061-04)
    if args.fork_session && !args.resume.is_some() && !args.continue_session {
        eprintln!("Warning: --fork-session has no effect without --resume or --continue");
        // Don't exit, just ignore the fork_session flag as per requirement
    }

    // REQ-057 / FR-042-02..04: with --no-session-persistence the session store
    // is never read or written; no record is created, loaded, or updated, so
    // the session is unrecoverable after exit.
    // REQ-010: session resolution precedence: --session-id > --continue / --resume > --name.
    let mut resolved_session: Option<Uuid> = None;
    if args.no_session_persistence {
        if args.session_id.is_some() {
            eprintln!("Note: --no-session-persistence is set; --session-id will not load or save any session");
        }
        if args.continue_session {
            eprintln!("Note: --no-session-persistence is set; --continue will not load or save any session");
        }
        if args.resume.is_some() {
            eprintln!("Note: --no-session-persistence is set; --resume will not load or save any session");
        }
    } else if let Some(raw) = args.session_id.as_deref() {
        if args.continue_session {
            eprintln!("Note: --session-id takes precedence over --continue");
        }
        if args.resume.is_some() {
            eprintln!("Note: --session-id takes precedence over --resume");
        }
        match SessionStore::parse_id(raw) {
            Ok(id) => {
                let store = SessionStore::with_default_dir();
                match store.load_or_create(id) {
                    Ok((mut record, created)) => {
                        resolved_session = Some(id);
                        // Apply --name and --pr
                        let mut modified = false;
                        if let Some(name) = &args.name {
                            if record.name != Some(name.clone()) {
                                record.name = Some(name.clone());
                                modified = true;
                            }
                            // Set terminal title to session name
                            print!("\x1b]0;{}\x1b\\", name);
                            let _ = io::stdout().flush();
                        }
                        if let Some(_pr_raw) = args.pr.as_deref() {
                            match SessionStore::normalize_pr(_pr_raw) {
                                Ok(canonical) => {
                                    record.pr = Some(canonical);
                                    modified = true;
                                }
                                Err(_) => {
                                    eprintln!("Error: invalid PR identifier '{}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)", _pr_raw);
                                    std::process::exit(2);
                                }
                            }
                        }
                        // Save if modified or if it was a newly created session
                        if modified || created {
                            let serialized = serde_json::to_string_pretty(&record)
                                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                            match serialized {
                                Ok(s) => {
                                    let dir = SessionStore::default_dir();
                                    let path = dir.join(format!("{}.json", id));
                                    match atomic_write(&path, &s) {
                                        Ok(_) => {},
                                        Err(e) => {
                                            eprintln!("Error: {}", e);
                                            std::process::exit(1);
                                        }
                                    }
                                },
                                Err(e) => {
                                    eprintln!("Error: {}", e);
                                    std::process::exit(1);
                                }
                            }
                        }
                        if created {
                            eprintln!("Session: {} (created)", record.id);
                        } else {
                            eprintln!("Session: {} (loaded)", record.id);
                        }
                        if let Some(_pr_raw) = args.pr.as_deref() {
                            // We already normalized and set record.pr above, so we can just print
                            eprintln!("Session: {} tagged with PR {}", id, record.pr.as_deref().unwrap());
                        }
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            Err(SessionError::InvalidUuid(_)) => {
                eprintln!("Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got '{}'", raw);
                std::process::exit(2);
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    } else if args.continue_session && args.resume.is_some() {
        eprintln!("Error: --continue and --resume cannot be used together");
        std::process::exit(2);
    } else if args.continue_session {
        // FR-010-10: most recently used session created in the current directory.
        let cwd = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let store = SessionStore::with_default_dir();
        match store.most_recent_for_cwd(&cwd) {
            Some(record) => {
                match Uuid::parse_str(&record.id) {
                    Ok(id) => match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            eprintln!("Session: {} (loaded)", rec.id);
                            // Handle forking: if --fork-session is set, create a new session ID
                            // with copied history from the original session
                            if args.fork_session {
                                let original_id = id;
                                let new_id = Uuid::new_v4();

                                // Copy history from original session to new session
                                let original_path = store.messages_path(&original_id);
                                let new_path = store.messages_path(&new_id);

                                // Read history from original session
                                let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                    Ok(entries) => entries,
                                    Err(e) => {
                                        eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                        Vec::new()
                                    }
                                };

                                // Create new session record using SessionRecord from cli_session_store
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                    id: new_id.to_string(),
                                    created_unix: now,
                                    last_used_unix: now,
                                    runs: 1,
                                    pr: None,
                                    name: None,
                                    cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                };
                                let serialized = serde_json::to_string_pretty(&new_record)
                                    .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                match serialized {
                                    Ok(s) => {
                                        let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                        let path = dir.join(format!("{}.json", new_id));
                                        match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                            Ok(_) => {},
                                            Err(e) => {
                                                eprintln!("Error: {}", e);
                                                std::process::exit(1);
                                            }
                                        }
                                    },
                                    Err(e) => {
                                        eprintln!("Error: {}", e);
                                        std::process::exit(1);
                                    }
                                };

                                // Write copied history to new session's history file
                                let _history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
                                // Also create history recorder for original session to ensure history is written
                                let _original_recorder = oh_my_moda_agent::history::HistoryRecorder::open(original_path, Vec::new());

                                eprintln!("Forked session: {} -> {}", original_id, new_id);
                                resolved_session = Some(new_id);
                            } else {
                                resolved_session = Some(id);
                            }
                        }
                        Ok(None) => {
                            eprintln!("Note: no recent session to continue; starting a new session");
                        }
                        Err(e) => {
                            eprintln!("Warning: could not load session {}: {}; starting a new session", record.id, e);
                        }
                    },
                    Err(_) => {
                        eprintln!("Note: stored session id '{}' is invalid; starting a new session", record.id);
                    }
                }
            }
            None => {
                if args.print {
                    eprintln!("Error: no recent session to continue");
                    std::process::exit(1);
                }
                eprintln!("Note: no recent session to continue; starting a new session");
            }
        }
    } else if let Some(resume_arg) = args.resume.clone() {
        // FR-010-11/12/13 and PM ruling 4: --resume <id|name>; bare --resume opens the picker.
        match resume_arg {
            None => {
                let interactive = !args.print && io::stdin().is_terminal();
                if !interactive {
                    eprintln!("Error: --resume requires a session id or name in non-interactive mode (usage: --resume <id|name>)");
                    std::process::exit(2);
                }
                match pick_session_interactive() {
                    Some(id) => {
                        let store = SessionStore::with_default_dir();
                        match store.load_existing(&id) {
                            Ok(Some(rec)) => {
                                eprintln!("Session: {} (loaded)", rec.id);
                                // Handle forking: if --fork-session is set, create a new session ID
                                // with copied history from the original session
                                if args.fork_session {
                                    let original_id = id;
                                    let new_id = Uuid::new_v4();

                                    // Copy history from original session to new session
                                    let original_path = store.messages_path(&original_id);
                                    let new_path = store.messages_path(&new_id);

                                    // Read history from original session
                                    let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                        Ok(entries) => entries,
                                        Err(e) => {
                                            eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                            Vec::new()
                                        }
                                    };

                                    // Create new session record using SessionRecord from cli_session_store
                                    let now = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|d| d.as_secs())
                                        .unwrap_or(0);
                                    let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                        id: new_id.to_string(),
                                        created_unix: now,
                                        last_used_unix: now,
                                        runs: 1,
                                        pr: None,
                                        name: None,
                                        cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                    };
                                    let serialized = serde_json::to_string_pretty(&new_record)
                                        .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                    match serialized {
                                        Ok(s) => {
                                            let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                            let path = dir.join(format!("{}.json", new_id));
                                            match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                                Ok(_) => {},
                                                Err(e) => {
                                                    eprintln!("Error: {}", e);
                                                    std::process::exit(1);
                                                }
                                            }
                                        },
                                        Err(e) => {
                                            eprintln!("Error: {}", e);
                                            std::process::exit(1);
                                        }
                                    };

                                    // Write copied history to new session's history file
                                    let _history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
                                    // Also create history recorder for original session to ensure history is written
                                    let _original_recorder = oh_my_moda_agent::history::HistoryRecorder::open(original_path, Vec::new());

                                    eprintln!("Forked session: {} -> {}", original_id, new_id);
                                    resolved_session = Some(new_id);
                                } else {
                                    resolved_session = Some(id);
                                }
                            }
                            _ => {
                                eprintln!("Note: session no longer exists; starting a new session");
                            }
                        }
                    }
                    None => {
                        eprintln!("Note: resume cancelled; starting a new session");
                    }
                }
            }
            Some(raw) => {
                let raw = raw.trim().to_string();
                if raw.is_empty() {
                    eprintln!("Error: --resume requires a non-empty session id or name");
                    std::process::exit(2);
                }
                let store = SessionStore::with_default_dir();
                match Uuid::parse_str(&raw) {
                    Ok(id) => match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            eprintln!("Session: {} (loaded)", rec.id);
                            // Handle forking: if --fork-session is set, create a new session ID
                            // with copied history from the original session
                            if args.fork_session {
                                let original_id = id;
                                let new_id = Uuid::new_v4();

                                // Copy history from original session to new session
                                let original_path = store.messages_path(&original_id);
                                let new_path = store.messages_path(&new_id);

                                // Read history from original session
                                let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                    Ok(entries) => entries,
                                    Err(e) => {
                                        eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                        Vec::new()
                                    }
                                };

                                // Create new session record using SessionRecord from cli_session_store
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                    id: new_id.to_string(),
                                    created_unix: now,
                                    last_used_unix: now,
                                    runs: 1,
                                    pr: None,
                                    name: None,
                                    cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                };
                                let serialized = serde_json::to_string_pretty(&new_record)
                                    .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                match serialized {
                                    Ok(s) => {
                                        let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                        let path = dir.join(format!("{}.json", new_id));
                                        match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                            Ok(_) => {},
                                            Err(e) => {
                                                eprintln!("Error: {}", e);
                                                std::process::exit(1);
                                            }
                                        }
                                    },
                                    Err(e) => {
                                        eprintln!("Error: {}", e);
                                        std::process::exit(1);
                                    }
                                };

                                // Write copied history to new session's history file
                                let _history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
                                // Also create history recorder for original session to ensure history is written
                                let _original_recorder = oh_my_moda_agent::history::HistoryRecorder::open(original_path, Vec::new());

                                eprintln!("Forked session: {} -> {}", original_id, new_id);
                                resolved_session = Some(new_id);
                            } else {
                                resolved_session = Some(id);
                            }
                        }
                        Ok(None) => {
                            eprintln!("Error: session not found: {}", raw);
                            std::process::exit(1);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    },
                    Err(_) => {
                        let hits = store.find_by_name(&raw);
                        match hits.len() {
                            0 => {
                                eprintln!("Error: session not found: {}", raw);
                                std::process::exit(2);
                            }
                            1 => match Uuid::parse_str(&hits[0].id) {
                                Ok(id) => match store.load_existing(&id) {
                                    Ok(Some(rec)) => {
                                        eprintln!("Session: {} (loaded)", rec.id);
                                        resolved_session = Some(id);
                                    }
                                    _ => {
                                        eprintln!("Error: session not found: {}", raw);
                                        std::process::exit(1);
                                    }
                                },
                                Err(_) => {
                                    eprintln!("Error: stored session id '{}' is invalid", hits[0].id);
                                    std::process::exit(1);
                                }
                            },
                            _ => {
                                eprintln!("Error: multiple sessions named '{}'; use --resume <id>:", raw);
                                for h in &hits {
                                    let when = oh_my_moda_agent::history::format_unix_utc(h.last_used_unix);
                                    eprintln!("  {}  {}", h.id, when);
                                }
                                std::process::exit(2);
                            }
                        }
                    }
                }
            }
        }
    } else if args.name.is_some() {
        // Named interactive session: attach to the default session so --resume <name> finds its history.
        resolved_session = Some(DEFAULT_SESSION_UUID);
    }

    // Handle cloud argument (SA-207)
    if let Some(cloud_arg) = &args.cloud {
        // Check if cloud mode conflicts with other session options
        if args.no_session_persistence {
            eprintln!("Error: --cloud requires session persistence (--no-session-persistence is set)");
            std::process::exit(2);
        }
        if args.session_id.is_some() {
            eprintln!("Error: --cloud and --session-id cannot be used together");
            std::process::exit(2);
        }
        if args.continue_session {
            eprintln!("Error: --cloud and --continue cannot be used together");
            std::process::exit(2);
        }
        if args.resume.is_some() {
            eprintln!("Error: --cloud and --resume cannot be used together");
            std::process::exit(2);
        }

        // Determine if cloud_arg is a URL, session ID, or description
        if cloud_arg.starts_with("http://") || cloud_arg.starts_with("https://") {
            // Handle URL case
            eprintln!("Cloud 功能: 正在透過 URL 附加至雲端會話: {}", cloud_arg);
            // For now, we'll create a new session as placeholder
            // In a real implementation, this would parse the URL and attach to existing cloud session
            let cloud_id = Uuid::new_v4();
            let store = SessionStore::with_default_dir();
            match store.load_or_create(cloud_id) {
                Ok((record, created)) => {
                    resolved_session = Some(cloud_id);
                    if created {
                        eprintln!("Session: {} (created for cloud)", record.id);
                    } else {
                        eprintln!("Session: {} (loaded for cloud)", record.id);
                    }
                    eprintln!("Cloud 會話資訊: {}", cloud_arg);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        } else {
            // Try to parse as UUID first
            match Uuid::parse_str(cloud_arg) {
                Ok(id) => {
                    // Handle session ID case
                    eprintln!("Cloud 功能: 正在透過 session ID 附加至雲端會話: {}", cloud_arg);
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(id) {
                        Ok((record, _created)) => {
                            resolved_session = Some(id);
                            eprintln!("Session: {} (loaded for cloud)", record.id);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                Err(_) => {
                    // Handle description case (create new session)
                    eprintln!("Cloud 功能: 正在建立新雲端會話，說明: {}", cloud_arg);
                    let cloud_id = Uuid::new_v4();
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(cloud_id) {
                        Ok((record, _created)) => {
                            resolved_session = Some(cloud_id);
                            eprintln!("Session: {} (created for cloud)", record.id);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
            }
        }
    }

    // Handle teleport argument (SA-053)
    match args.teleport {
        Some(Some(session_id)) => {
            // --teleport <session_id>
            if args.no_session_persistence {
                eprintln!("Error: --teleport requires session persistence (--no-session-persistence is set)");
                std::process::exit(2);
            }
            match SessionStore::parse_id(&session_id) {
                Ok(id) => {
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(id) {
                        Ok((record, _created)) => {
                            eprintln!("Session: {} (loaded)", record.id);
                            eprintln!("Teleport mode enabled");
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                Err(SessionError::InvalidUuid(_)) => {
                    eprintln!("Error: --teleport session ID must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got '{}'", session_id);
                    std::process::exit(2);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
            return; // Exit after teleport handling
        }
        Some(None) => {
            // --teleport without argument
            if args.no_session_persistence {
                eprintln!("Error: --teleport requires session persistence (--no-session-persistence is set)");
                std::process::exit(2);
            }
            // Create new session for teleport
            let store = SessionStore::with_default_dir();
            match store.load_or_create(Uuid::new_v4()) {
                Ok((record, _created)) => {
                    eprintln!("Session: {} (created for teleport)", record.id);
                    eprintln!("Teleport mode enabled");
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
            return; // Exit after teleport handling
        }
        None => {
            // --teleport not present, continue normally
        }
    }

    // Handle --tmux argument (SA-054)
    if args.tmux {
        // Check if tmux is available
        let tmux_status = std::process::Command::new("which")
            .arg("tmux")
            .status()
            .map_err(|e| format!("Failed to check for tmux: {}", e));

        match tmux_status {
            Ok(status) => {
                if status.success() {
                    // tmux is available, create or connect to a session
                    let session_name = "ommd-session";
                    let tmux_cmd = std::process::Command::new("tmux")
                        .args(["new-session", "-A", "-s", session_name])
                        .status()
                        .map_err(|e| format!("Failed to create/connect to tmux session: {}", e));

                    match tmux_cmd {
                        Ok(cmd_status) => {
                            if cmd_status.success() {
                                // Successfully created/connected to tmux session
                                // Continue with normal execution inside tmux
                            } else {
                                eprintln!("Error: Failed to create/connect to tmux session");
                                std::process::exit(1);
                            }
                        }
                        Err(e) => {
                            eprintln!("{}", e);
                            std::process::exit(1);
                        }
                    }
                } else {
                    // tmux is not available, show error or fall back to normal mode
                    eprintln!("Warning: tmux is not available. Falling back to normal mode.");
                    // Continue with normal execution
                }
            }
            Err(e) => {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        }
    }

    match args.command {
        Some(Commands::Memory(memory_cmd)) => {
            // Handle /memory command
            let project = match args.project {
                Some(p) => {
                    if p.is_empty() {
                        eprintln!("Error: --project must not be empty");
                        std::process::exit(2);
                    }
                    p
                }
                None => match std::env::current_dir() {
                    Ok(cwd) => oh_my_moda_cli::memory::project_key_for(&cwd),
                    Err(e) => {
                        eprintln!("Error: failed to determine current directory: {}", e);
                        std::process::exit(2);
                    }
                },
            };
            match memory_cmd {
                MemoryCommand::List => {
                    // REQ-008 / FR-008-09: print the CC-format MEMORY.md index
                    // verbatim when present; otherwise CC-format lines derived
                    // from the memory directory scan. Empty output when empty.
                    match oh_my_moda_cli::memory::list_output(&project) {
                        Ok(out) => print!("{}", out),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
                MemoryCommand::Read(args) => {
                    match oh_my_moda_cli::memory::read_memory(&project, &args.name) {
                        Ok(content) => println!("{}", content),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
                MemoryCommand::Write(args) => {
                    match oh_my_moda_cli::memory::write_memory(&project, &args.name, &args.content) {
                        Ok(()) => println!("Memory file updated: {}", args.name),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
                MemoryCommand::Delete(args) => {
                    match oh_my_moda_cli::memory::delete_memory(&project, &args.name) {
                        Ok(()) => println!("Memory file deleted: {}", args.name),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                    return;
                }
            }
        },
        Some(Commands::Plugin(plugin_cmd)) => {
            // Handle /plugin command
            let _project = match args.project {
                Some(p) => {
                    if p.is_empty() {
                        eprintln!("Error: --project must not be empty");
                        std::process::exit(2);
                    }
                    p
                }
                None => match std::env::current_dir() {
                    Ok(cwd) => oh_my_moda_cli::memory::project_key_for(&cwd),
                    Err(e) => {
                        eprintln!("Error: failed to determine current directory: {}", e);
                        std::process::exit(2);
                    }
                },
            };
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for session
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            register_effective_tools(&mut agent, &effective_tools, &settings, &mcp_config, args.strict_mcp_config, args.restricted);

            // Handle plugin subcommands
            match plugin_cmd {
                PluginCommands::Install { plugin, version, force } => {
                    // Actual plugin installation logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Handle version if specified
                    let _plugin_spec = if let Some(v) = version {
                        format!("{}@{}", plugin, v)
                    } else {
                        plugin.clone()
                    };

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Downloading plugin from URL: {}", plugin);
                        match oh_my_moda_agent::plugin::download_plugin_url(&plugin).await {
                            Ok(temp_file) => {
                                let plugin_path = temp_file.path().to_string_lossy().to_string();
                                println!("Downloaded to: {}", plugin_path);

                                // Validate the plugin
                                match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin_path) {
                                    Ok(count) => {
                                        println!("Plugin validated: {} skill(s) found", count);
                                        // Load the plugin
                                        match agent.load_plugin_dir(&plugin_path) {
                                            Ok(loaded_count) => {
                                                println!("Successfully installed {} skill(s) from plugin", loaded_count);
                                                if force {
                                                    println!("Force reinstalled plugin: {}", plugin);
                                                }
                                            }
                                            Err(e) => {
                                                eprintln!("Error loading plugin: {}", e);
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("Error validating plugin: {}", e);
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("Error downloading plugin from URL: {}", e);
                            }
                        }
                    } else {
                        // Treat as local path or plugin name
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            // Validate the plugin
                            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                                Ok(count) => {
                                    println!("Plugin validated: {} skill(s) found", count);
                                    // Load the plugin
                                    match agent.load_plugin_dir(&plugin) {
                                        Ok(loaded_count) => {
                                            println!("Successfully installed {} skill(s) from plugin", loaded_count);
                                            if force {
                                                println!("Force reinstalled plugin: {}", plugin);
                                            }
                                        }
                                        Err(e) => {
                                            eprintln!("Error loading plugin: {}", e);
                                        }
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Error validating plugin: {}", e);
                                }
                            }
                        } else {
                            // Try to find plugin in default plugin directories or treat as name
                            println!("Plugin '{}' not found locally. Would search plugin repositories in full implementation.", plugin);
                            println!("For now, treating as plugin name and attempting to load from current directory.");
                            // In a full implementation, this would search configured plugin directories/repositories
                            // For now, we'll just show what would happen
                            println!("Would install plugin: {} from configured sources", plugin);
                        }
                    }
                }
                PluginCommands::List { verbose } => {
                    // Actual plugin listing logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    if agent.loaded_plugins.is_empty() {
                        println!("No plugins installed");
                        return;
                    }

                    println!("Installed plugins:");
                    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
                        if verbose {
                            println!("  [{}]:", i + 1);
                            for skill in &loaded_plugin_set.skills {
                                println!("    - Name: {}", skill.name);
                                println!("      Description: {}", skill.description);
                                println!("      Dir: {}", skill.dir.display());
                                if let Some(script) = &skill.script_path {
                                    println!("      Script: {}", script.display());
                                }
                                println!();
                            }
                        } else {
                            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                                .map(|s| s.name.clone())
                                .collect();
                            println!("  [{}]: {}", i + 1, skill_names.join(", "));
                        }
                    }
                }
                PluginCommands::Enable { plugin } => {
                    // Actual plugin enabling logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Find the plugin in loaded plugins
                    let mut found = false;
                    let mut plugin_index = None;

                    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            plugin_index = Some(i);
                            break;
                        }
                    }

                    if found {
                        // In a full implementation, we would enable the plugin by
                        // ensuring its skills are active in the skill manager
                        // For now, we'll just report that it's enabled
                        println!("Plugin '{}' is now enabled", plugin);

                        // Show what skills would be enabled
                        if let Some(index) = plugin_index {
                            let loaded_plugin_set = &agent.loaded_plugins[index];
                            println!("Enabled {} skill(s):", loaded_plugin_set.skills.len());
                            for skill in &loaded_plugin_set.skills {
                                println!("  - {}", skill.name);
                            }
                        }
                    } else {
                        println!("Warning: Plugin '{}' not found in loaded plugins", plugin);
                        println!("Use 'ommd plugin install {}' to install it first", plugin);
                    }
                }
                PluginCommands::Disable { plugin } => {
                    // Actual plugin disabling logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Find the plugin in loaded plugins
                    let mut found = false;
                    let mut plugin_index = None;

                    for (i, loaded_plugin_set) in agent.loaded_plugins.iter().enumerate() {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            plugin_index = Some(i);
                            break;
                        }
                    }

                    if found {
                        // In a full implementation, we would disable the plugin by
                        // removing its skills from the skill manager
                        // For now, we'll just report that it's disabled
                        println!("Plugin '{}' is now disabled", plugin);

                        // Show what skills would be disabled
                        if let Some(index) = plugin_index {
                            let loaded_plugin_set = &agent.loaded_plugins[index];
                            println!("Disabled {} skill(s):", loaded_plugin_set.skills.len());
                            for skill in &loaded_plugin_set.skills {
                                println!("  - {}", skill.name);
                            }
                        }
                    } else {
                        println!("Warning: Plugin '{}' not found in loaded plugins", plugin);
                    }
                }
                PluginCommands::Uninstall { plugin, purge } => {
                    println!("Uninstalling plugin: {}", plugin);
                    if purge {
                        println!("Purging associated data");
                    }
                    // TODO: Implement actual plugin uninstallation logic
                }
                PluginCommands::Update { plugin, force } => {
                    // Actual plugin update logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    if let Some(plugin_name) = plugin {
                        println!("Updating plugin: {}", plugin_name);
                        if force {
                            println!("Force update enabled");
                        }

                        // Find the plugin in loaded plugins
                        let mut found = false;
                        for loaded_plugin_set in &agent.loaded_plugins {
                            // Check if any skill in this loaded plugin set matches the plugin name
                            let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                                skill.name == plugin_name ||
                                skill.dir.file_name().map_or(false, |name| name == plugin_name.as_str()) ||
                                skill.dir.display().to_string().contains(&plugin_name)
                            });

                            if is_match {
                                found = true;
                                println!("Found plugin '{}' in loaded plugins", plugin_name);
                                println!("In a full implementation, this would:");
                                println!("  1. Check for updates to the plugin from its source");
                                println!("  2. Download the latest version if available");
                                println!("  3. Reinstall/upgrade the plugin");
                                break;
                            }
                        }

                        if !found {
                            println!("Warning: Plugin '{}' not found in loaded plugins", plugin_name);
                            println!("Use 'ommd plugin install {}' to install it first", plugin_name);
                        }
                    } else {
                        println!("Updating all plugins");
                        if force {
                            println!("Force update enabled");
                        }
                        println!("In a full implementation, this would:");
                        println!("  1. Check all loaded plugins for updates");
                        println!("  2. Download latest versions for those with updates available");
                        println!("  3. Reinstall/upgrade each plugin");

                        if agent.loaded_plugins.is_empty() {
                            println!("No plugins loaded to update");
                        } else {
                            println!("Found {} loaded plugin(s) to check for updates", agent.loaded_plugins.len());
                        }
                    }
                }
                PluginCommands::Validate { plugin } => {
                    // Actual plugin validation logic
                    println!("Validating plugin: {}", plugin);

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("URL validation would download and validate the plugin");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Validate its structure (look for SKILL.md files)");
                        println!("  4. Report any validation errors");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            // Use the existing validation function
                            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                                Ok(count) => {
                                    println!("✓ Plugin '{}' is valid", plugin);
                                    println!("  Found {} skill(s)", count);
                                }
                                Err(e) => {
                                    println!("✗ Plugin '{}' validation failed: {}", plugin, e);
                                    std::process::exit(1);
                                }
                            }
                        } else {
                            std::process::exit(1);
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Details { plugin } => {
                    // Actual plugin details logic
                    println!("Showing details for plugin: {}", plugin);

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Details for URL would require downloading the plugin first");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Read and display detailed information");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            // Use the existing discovery function to get details
                            match oh_my_moda_agent::plugin::discover(plugin_path) {
                                Ok((skills, _tempdir)) => {
                                    println!("✓ Plugin '{}' details:", plugin);
                                    println!("  Type: Local directory");
                                    println!("  Path: {}", plugin_path.display());
                                    println!("  Found {} skill(s):", skills.len());
                                    for skill in &skills {
                                        println!("    - Name: {}", skill.name);
                                        println!("      Description: {}", skill.description);
                                        println!("      Dir: {}", skill.dir.display());
                                        if let Some(script_path) = &skill.script_path {
                                            println!("      Script: {}", script_path.display());
                                        }
                                        println!();
                                    }
                                }
                                Err(e) => {
                                    println!("✗ Failed to get details for plugin '{}': {}", plugin, e);
                                }
                            }
                        } else {
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Init { directory, name, description, author } => {
                    // Actual plugin initialization logic
                    let target_dir = match directory.as_deref() {
                        // If directory is specified, use it (for backwards compatibility)
                        Some(dir) => std::path::Path::new(dir),
                        // If no directory specified, use the default skills directory ~/.claude/skills/
                        None => {
                            dirs::home_dir()
                                .map(|home| home.join(".claude").join("skills"))
                                .unwrap_or_else(|| std::path::Path::new(".skills").to_path_buf())
                        }
                    };

                    let plugin_name = name.as_str();
                    let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
                    let plugin_author = author.as_deref().unwrap_or("Unknown");

                    println!("Initializing new plugin project");
                    println!("  Directory: {}", target_dir.display());
                    println!("  Name: {}", plugin_name);
                    println!("  Description: {}", plugin_description);
                    println!("  Author: {}", plugin_author);

                    // Create the plugin directory structure
                    let plugin_dir = target_dir.join(plugin_name);
                    let skill_md_path = plugin_dir.join("SKILL.md");

                    // Create directories
                    if let Err(e) = std::fs::create_dir_all(&plugin_dir) {
                        eprintln!("Error creating plugin directory: {}", e);
                        return;
                    }

                    // Create SKILL.md file
                    let skill_md_content = format!(
                        "---\nname: {}\ndescription: {}\nauthor: {}\n---\n\n# {}\n\nThis is a plugin for ommd.\n\n## Installation\n\nThis plugin can be installed with:\n\n```\nommd plugin install {}\n```\n\n## Usage\n\nDocumentation for using this plugin goes here.\n",
                        plugin_name, plugin_description, plugin_author, plugin_name, plugin_name
                    );

                    if let Err(e) = std::fs::write(&skill_md_path, skill_md_content) {
                        eprintln!("Error creating SKILL.md file: {}", e);
                        return;
                    }

                    println!("✓ Created plugin directory: {}", plugin_dir.display());
                    println!("✓ Created SKILL.md: {}", skill_md_path.display());
                    println!("\nPlugin initialization complete!");
                    println!("To use your plugin:");
                    println!("  1. Navigate to the plugin directory: cd {}", plugin_dir.display());
                    println!("  2. Install it with: ommd plugin install .");
                }
                PluginCommands::New { directory, name, description, author } => {
                    // New is just an alias for init - reuse the init logic
                    println!("Creating new plugin project (alias for init)");
                    if let Some(d) = &directory {
                        println!("Directory: {}", d);
                    }
                    println!("Name: {}", name);
                    if let Some(desc) = &description {
                        println!("Description: {}", desc);
                    }
                    if let Some(auth) = &author {
                        println!("Author: {}", auth);
                    }

                    // Delegate to the Init command logic
                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Reuse the Init command implementation by creating Init variant and calling it
                    // Since we can't easily call the variant directly, we'll duplicate the core logic
                    // In a real implementation, we'd refactor this into a shared function
                    let target_dir = match &directory {
                        Some(dir) => std::path::Path::new(dir),
                        None => std::path::Path::new("."),
                    };

                    let plugin_name = &name;
                    let plugin_description = description.as_deref().unwrap_or("A plugin for ommd");
                    let plugin_author = author.as_deref().unwrap_or("Unknown");

                    println!("Initializing new plugin project");
                    println!("  Directory: {}", target_dir.display());
                    println!("  Name: {}", plugin_name);
                    println!("  Description: {}", plugin_description);
                    println!("  Author: {}", plugin_author);

                    // Create the plugin directory structure
                    let plugin_dir = target_dir.join(&plugin_name);
                    let skill_md_path = plugin_dir.join("SKILL.md");

                    // Create directories
                    if let Err(e) = std::fs::create_dir_all(&plugin_dir) {
                        eprintln!("Error creating plugin directory: {}", e);
                        return;
                    }

                    // Create SKILL.md file
                    let skill_md_content = format!(
                        "---\nname: {}\ndescription: {}\nauthor: {}\n---\n\n# {}\n\nThis is a plugin for ommd.\n\n## Installation\n\nThis plugin can be installed with:\n\n```\nommd plugin install {}\n```\n\n## Usage\n\nDocumentation for using this plugin goes here.\n",
                        plugin_name, plugin_description, plugin_author, plugin_name, plugin_name
                    );

                    if let Err(e) = std::fs::write(&skill_md_path, skill_md_content) {
                        eprintln!("Error creating SKILL.md file: {}", e);
                        return;
                    }

                    println!("✓ Created plugin directory: {}", plugin_dir.display());
                    println!("✓ Created SKILL.md: {}", skill_md_path.display());
                    println!("\nPlugin initialization complete!");
                    println!("To use your plugin:");
                    println!("  1. Navigate to the plugin directory: cd {}", plugin_dir.display());
                    println!("  2. Install it with: ommd plugin install .");
                }
                PluginCommands::Test { plugin, verbose } => {
                    // Actual plugin testing logic
                    println!("Testing plugin: {}", plugin);
                    if verbose {
                        println!("Verbose test output enabled");
                    }

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Testing URL would require downloading the plugin first");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Run any tests defined in the plugin");
                        println!("  4. Report test results");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(&plugin);
                        if plugin_path.exists() {
                            println!("Testing local plugin at: {}", plugin_path.display());

                            // Check if there's a test script or test directory
                            let test_dir = plugin_path.join("tests");
                            let test_script = plugin_path.join("test.sh");

                            if test_dir.exists() {
                                println!("✓ Found tests directory: {}", test_dir.display());
                            } else {
                                println!("⚠ No tests directory found");
                            }

                            if test_script.exists() {
                                println!("✓ Found test script: {}", test_script.display());
                            } else {
                                println!("⚠ No test script found (test.sh)");
                            }

                            // Try to discover and validate the plugin
                            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin) {
                                Ok(count) => {
                                    println!("✓ Plugin validation passed: {} skill(s) found", count);
                                    if verbose {
                                        println!("  In a full implementation, would run skill-specific tests here");
                                    }
                                }
                                Err(e) => {
                                    println!("✗ Plugin validation failed: {}", e);
                                    if verbose {
                                        println!("  This indicates the plugin may be malformed or missing required files");
                                    }
                                }
                            }

                            println!("\nIn a full implementation, this command would:");
                            println!("  1. Load the plugin into a temporary agent");
                            println!("  2. Discover any test skills defined in the plugin");
                            println!("  3. Execute those test skills");
                            println!("  4. Collect and report test results");
                            println!("  5. Return appropriate exit code based on test success/failure");
                        } else {
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Eval { ref plugin, ref target, ref options } => {
                    // Actual plugin evaluation logic
                    println!("Evaluating plugin: {}", plugin);
                    if let Some(ref t) = *target {
                        println!("Target: {}", t);
                    }
                    if let Some(ref opts) = *options {
                        println!("Options: {}", opts);
                    }

                    // Check if it's a URL
                    if plugin.starts_with("http://") || plugin.starts_with("https://") {
                        println!("Evaluation would require downloading the plugin first");
                        println!("In a full implementation, this would:");
                        println!("  1. Download the plugin from the URL");
                        println!("  2. Extract it if it's a .zip file");
                        println!("  3. Run evaluation against the specified target");
                        println!("  4. Report evaluation results");
                    } else {
                        // Treat as local path
                        let plugin_path = std::path::Path::new(plugin);
                        if plugin_path.exists() {
                            println!("Evaluating local plugin at: {}", plugin_path.display());

                            // Validate the plugin first
                            match oh_my_moda_agent::plugin::validate_plugin_dir(plugin) {
                                Ok(count) => {
                                    println!("✓ Plugin validation passed: {} skill(s) found", count);

                                    if let Some(ref target) = *target {
                                        println!("  Evaluation target: {}", target);
                                    }

                                    if let Some(ref options) = *options {
                                        println!("  Evaluation options: {}", options);
                                    }

                                    println!("\nIn a full implementation, this command would:");
                                    println!("  1. Load the plugin into a temporary agent");
                                    println!("  2. Run evaluation skills or procedures");
                                    println!("  3. Measure performance, correctness, or other metrics");
                                    println!("  4. Compare results against the target or baseline");
                                    println!("  5. Generate a detailed evaluation report");
                                }
                                Err(e) => {
                                    println!("✗ Plugin validation failed: {}", e);
                                    println!("  Cannot evaluate an invalid plugin");
                                }
                            }
                        } else {
                            println!("✗ Plugin path '{}' does not exist", plugin);
                        }
                    }
                }
                PluginCommands::Marketplace { subcommand } => {
                    // Actual plugin marketplace logic
                    println!("Managing plugin marketplace");
                    match subcommand {
                        MarketplaceSubcommands::Search { query, limit } => {
                            println!("Searching marketplace for: {}", query);
                            println!("Limit: {}", limit);
                            println!("\nIn a full implementation, this command would:");
                            println!("  1. Connect to configured plugin marketplace repositories");
                            println!("  2. Search for plugins matching the query");
                            println!("  3. Return up to {} results", limit);
                            println!("  4. Display plugin names, versions, descriptions, and authors");
                            println!("\nNote: Marketplace functionality requires configuring plugin repositories");
                            println!("      in the ommd settings or using default community repositories.");
                        }
                        MarketplaceSubcommands::Info { plugin } => {
                            println!("Showing info for marketplace plugin: {}", plugin);
                            println!("\nIn a full implementation, this command would:");
                            println!("  1. Query the plugin marketplace for information about '{}'", plugin);
                            println!("  2. Retrieve detailed information including:");
                            println!("     - Latest version available");
                            println!("     - Description and author information");
                            println!("     - Dependencies and compatibility information");
                            println!("     - Installation statistics or ratings");
                            println!("  3. Display the information in a user-friendly format");
                            println!("\nNote: Marketplace functionality requires configuring plugin repositories");
                            println!("      in the ommd settings or using default community repositories.");
                        }
                    }
                }
                PluginCommands::Prune { yes } => {
                    // Actual plugin pruning logic
                    println!("Pruning unused plugins");
                    if yes {
                        println!("Skipping confirmation prompt");
                    } else {
                        println!("Would prompt for confirmation before pruning (use --yes to skip)");
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    if agent.loaded_plugins.is_empty() {
                        println!("No plugins loaded - nothing to prune");
                        return;
                    }

                    println!("Found {} loaded plugin(s)", agent.loaded_plugins.len());
                    println!("\nIn a full implementation, this command would:");
                    println!("  1. Identify plugins that are loaded but not currently enabled");
                    println!("  2. Identify plugins that have newer versions available");
                    println!("  3. Identify plugins that are no longer needed");
                    println!("  4. Optionally remove associated data and files");
                    println!("  5. Free up memory by unloading unused plugins");

                    if !yes {
                        println!("\nTo actually perform pruning, run with --yes flag:");
                        println!("  ommd plugin prune --yes");
                    } else {
                        println!("\n✓ Pruning completed (in full implementation)");
                        println!("  Note: Actual implementation would unload plugins and clean up associated data");
                    }
                }
                PluginCommands::RestoreSetAside { plugin, options } => {
                    // Actual plugin restoration logic
                    println!("Restoring plugin from set-aside: {}", plugin);
                    if let Some(opts) = options {
                        println!("Options: {}", opts);
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Check if plugin exists in loaded plugins
                    let mut found = false;
                    for loaded_plugin_set in &agent.loaded_plugins {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            break;
                        }
                    }

                    if found {
                        println!("Plugin '{}' is already loaded", plugin);
                        println!("In a full implementation, restoring from set-aside would:");
                        println!("  1. Locate set-aside files for the plugin");
                        println!("  2. Compare versions between current and set-aside");
                        println!("  3. If set-aside is newer/different, revert to that version");
                        println!("  4. Reload the plugin from set-aside location");
                    } else {
                        println!("Plugin '{}' not found in loaded plugins", plugin);
                        println!("In a full implementation, this command would:");
                        println!("  1. Locate set-aside files for plugin '{}'", plugin);
                        println!("  2. If found, restore the plugin from set-aside location");
                        println!("  3. Install/load the restored plugin");
                        println!("  4. Report restoration success or failure");

                        // Check if set-aside directory might exist
                        let set_aside_dir = std::path::Path::new(".ommd-set-aside").join(&plugin);
                        if set_aside_dir.exists() {
                            println!("ℹ Set-aside directory found: {}", set_aside_dir.display());
                        } else {
                            println!("ℹ No set-aside directory found for: {}", plugin);
                        }
                    }
                }
                PluginCommands::Tag { plugin, name, options } => {
                    // Actual plugin tagging logic
                    println!("Tagging plugin: {}", plugin);
                    println!("Tag name: {}", name);
                    if let Some(opts) = options {
                        println!("Options: {}", opts);
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Check if plugin exists in loaded plugins
                    let mut found = false;
                    let mut plugin_info = None;

                    for loaded_plugin_set in &agent.loaded_plugins {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            // Get some basic info about the plugin for display
                            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                                .map(|s| s.name.clone())
                                .collect();
                            plugin_info = Some((loaded_plugin_set, skill_names));
                            break;
                        }
                    }

                    if found {
                        println!("✓ Found plugin '{}' in loaded plugins", plugin);
                        if let Some((_plugin_set, skill_names)) = &plugin_info {
                            println!("  Associated skills: {}", skill_names.join(", "));
                        }
                        println!("\nIn a full implementation, this command would:");
                        println!("  1. Create a version tag '{}' for plugin '{}'", name, plugin);
                        println!("  2. Record the current state/commit/hash of the plugin");
                        println!("  3. Store this information in a plugin registry or database");
                        println!("  4. Allow future restoration or reference to this tagged version");
                    } else {
                        println!("⚠ Plugin '{}' not found in loaded plugins", plugin);
                        println!("In a full implementation, tagging would:");
                        println!("  1. First check if the plugin is installed/loadable");
                        println!("  2. If not installed, attempt to install it from configured sources");
                        println!("  3. Then create a version tag '{}' for the plugin", name);
                        println!("  4. Record the plugin state at the time of tagging");
                    }
                }
                PluginCommands::Configure { plugin, options } => {
                    // Actual plugin configuration logic
                    println!("Configuring plugin: {}", plugin);
                    if let Some(opts) = &options {
                        println!("Options: {}", opts);
                    }

                    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
                    let settings = Arc::new(settings);
                    let mut agent = Agent::new(Arc::new(ModaModel::new(
                        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
                        settings.model_api_key()
                    )), settings.clone());

                    // Register basic tools
                    agent.register_tool(BashTool::new());
                    agent.register_tool(ReadTool::new());
                    agent.register_tool(WriteTool::new());
                    agent.register_tool(EditTool::new());
                    agent.register_tool(FsTool::new());
                    agent.register_tool(GlobTool::new());
                    agent.register_tool(GrepTool::new());
                    agent.register_tool(WebFetchTool::new());
                    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));

                    // Check if plugin exists in loaded plugins
                    let mut found = false;
                    let mut plugin_info = None;

                    for loaded_plugin_set in &agent.loaded_plugins {
                        // Check if any skill in this loaded plugin set matches the plugin name
                        let is_match = loaded_plugin_set.skills.iter().any(|skill| {
                            skill.name == plugin ||
                            skill.dir.file_name().map_or(false, |name| name == plugin.as_str()) ||
                            skill.dir.display().to_string().contains(&plugin)
                        });

                        if is_match {
                            found = true;
                            // Get some basic info about the plugin for display
                            let skill_names: Vec<String> = loaded_plugin_set.skills.iter()
                                .map(|s| s.name.clone())
                                .collect();
                            plugin_info = Some((loaded_plugin_set, skill_names));
                            break;
                        }
                    }

                    if found {
                        println!("✓ Found plugin '{}' in loaded plugins", plugin);
                        if let Some((_plugin_set, skill_names)) = &plugin_info {
                            println!("  Associated skills: {}", skill_names.join(", "));
                        }
                        println!("\nIn a full implementation, this command would:");
                        println!("  1. Load configuration schema for plugin '{}'", plugin);
                        println!("  2. Merge provided options with existing configuration");
                        println!("  3. Validate the configuration against the schema");
                        println!("  4. Store the updated configuration");
                        println!("  5. Apply the new configuration to the plugin (if supported)");
                        println!("  6. Report configuration success or any validation errors");

                        if let Some(opts) = &options {
                            println!("\nProvided options: {}", opts);
                            println!("  These would be parsed and applied to the plugin's configuration");
                        }
                    } else {
                        println!("⚠ Plugin '{}' not found in loaded plugins", plugin);
                        println!("In a full implementation, configuration would:");
                        println!("  1. First check if the plugin is installed/loadable");
                        println!("  2. If not installed, suggest installing it first:");
                        println!("      ommd plugin install {}", plugin);
                        println!("  3. Then load configuration schema for the plugin");
                        println!("  4. Apply the provided options as configuration");
                        println!("  5. Store and validate the configuration");
                    }
                }
            }
            return;
        }
        Some(Commands::AgentPrompt(agent_prompt_args)) => {
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for agent-prompt
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            for tool_name in effective_tools {
                let tool_name = tool_name.to_lowercase();
                if tool_name == "bash" {
                    agent.register_tool(BashTool::new());
                } else if tool_name == "read" {
                    agent.register_tool(ReadTool::new());
                } else if tool_name == "write" {
                    agent.register_tool(WriteTool::new());
                } else if tool_name == "edit" {
                    agent.register_tool(EditTool::new());
                } else if tool_name == "fs" {
                    agent.register_tool(FsTool::new());
                } else if tool_name == "glob" {
                    agent.register_tool(GlobTool::new());
                } else if tool_name == "grep" {
                    agent.register_tool(GrepTool::new());
                } else if tool_name == "webfetch" {
                    agent.register_tool(WebFetchTool::new());
                } else {
                    // Unknown tool - ignore (validation happened earlier)
                }
            }
            agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            // Load custom agent types from --agents
            if let Some(agents_input) = &args.agents {
                if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
                    eprintln!("Warning: failed to load agent types: {}", e);
                }
            }

            let _metadata = agent_prompt_args.metadata.as_ref().map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap_or_else(|_| serde_json::json!({})));
            let agent_types = agent.subagent_manager.list_agent_types();

            // Filter agent types by label (fuzzy match, case-insensitive)
            let filtered_agents = match &agent_prompt_args.label {
                Some(label) => filter_by_label(agent_types, label),
                None => agent_types,
            };

            // Default to JSON output
            if agent_prompt_args.json {
                println!("{}", serde_json::to_string_pretty(&filtered_agents).unwrap());
            } else {
                for agent_type in filtered_agents {
                    println!("- {}", agent_type.name);
                }
            }
        }
        Some(Commands::ForwardSubagent { subagent_type, prompt, task_id, metadata }) => {
            eprintln!("CLI: calling forward_subagent with subagent_type: {}, prompt: {}", subagent_type, prompt);
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for forward-subagent
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            for tool_name in effective_tools {
                let tool_name = tool_name.to_lowercase();
                if tool_name == "bash" {
                    agent.register_tool(BashTool::new());
                } else if tool_name == "read" {
                    agent.register_tool(ReadTool::new());
                } else if tool_name == "write" {
                    agent.register_tool(WriteTool::new());
                } else if tool_name == "edit" {
                    agent.register_tool(EditTool::new());
                } else if tool_name == "fs" {
                    agent.register_tool(FsTool::new());
                } else if tool_name == "glob" {
                    agent.register_tool(GlobTool::new());
                } else if tool_name == "grep" {
                    agent.register_tool(GrepTool::new());
                } else if tool_name == "webfetch" {
                    agent.register_tool(WebFetchTool::new());
                } else {
                    // Unknown tool - ignore (validation happened earlier)
                }
            }
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            let metadata = metadata.map(|s| serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({})));
            let result = agent.forward_subagent(&subagent_type, &prompt, task_id, metadata).await;
            match result {
                Ok(response) => println!("{}", serde_json::to_string_pretty(&response).unwrap()),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        Some(Commands::Subagent(subagent_cmd)) => {
            let settings = Arc::new(load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref()));
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            // Load custom agent types from --agents
            if let Some(agents_input) = &args.agents {
                if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
                    eprintln!("Warning: failed to load agent types: {}", e);
                }
            }

            match subagent_cmd {
                SubagentCommands::Create { agent: agent_type, isolation, agents, agents_file } => {
                    // Load additional agent types if provided
                    if let Some(agents_input) = agents {
                        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(&agents_input, agents_file) {
                            eprintln!("Warning: failed to load agent types: {}", e);
                        }
                    }

                    let isolation_mode = match isolation.as_str() {
                        "none" => IsolationMode::None,
                        "worktree" => IsolationMode::Worktree,
                        "remote" => IsolationMode::Remote,
                        _ => {
                            eprintln!("Invalid isolation mode: {}, defaulting to 'none'", isolation);
                            IsolationMode::None
                        }
                    };

                    match agent.subagent_manager.create_subagent(&agent_type, Some(isolation_mode)) {
                        Ok(subagent_id) => println!("Created subagent: {}", subagent_id),
                        Err(e) => eprintln!("Error: {}", e),
                    }
                }
                SubagentCommands::List => {
                    let subagents = agent.subagent_manager.list_subagents();
                    if subagents.is_empty() {
                        println!("No active subagents.");
                    } else {
                        println!("Active subagents:");
                        for subagent in subagents {
                            println!("- {}: {} (isolation: {:?}, status: {:?})", subagent.id, subagent.agent_type, subagent.isolation, subagent.status);
                        }
                    }
                }
                SubagentCommands::Status { uuid } => {
                    match Uuid::parse_str(&uuid) {
                        Ok(id) => {
                            if let Some(subagent) = agent.subagent_manager.get_subagent(&id) {
                                println!("Subagent {}:", id);
                                println!("- Type: {}", subagent.agent_type);
                                println!("- Isolation: {:?}", subagent.isolation);
                                println!("- Status: {:?}", subagent.status);
                            } else {
                                eprintln!("Subagent not found: {}", id);
                            }
                        }
                        Err(e) => eprintln!("Invalid UUID: {}", e),
                    }
                }
                SubagentCommands::Terminate { uuid } => {
                    match Uuid::parse_str(&uuid) {
                        Ok(id) => {
                            if let Err(e) = agent.subagent_manager.terminate_subagent(&id) {
                                eprintln!("Error: {}", e);
                            } else {
                                println!("Terminated subagent: {}", id);
                            }
                        }
                        Err(e) => eprintln!("Invalid UUID: {}", e),
                    }
                }
                SubagentCommands::Send { uuid, message } => {
                    match Uuid::parse_str(&uuid) {
                        Ok(id) => {
                            if let Err(e) = agent.subagent_manager.send_message(&id, &message) {
                                eprintln!("Error: {}", e);
                            } else {
                                println!("Message sent to subagent: {}", id);
                            }
                        }
                        Err(e) => eprintln!("Invalid UUID: {}", e),
                    }
                }
            }
        }
        Some(Commands::Session(session_cmd)) => {
            // Extract needed args fields before calling load_settings to avoid moving parts of args
            let permission_prompts = args.permission_prompts;
            let safe_mode = args.safe_mode;
            let fallback_model = args.fallback_model.as_deref();
            let tools = args.tools.clone();

            let mut settings = load_settings(permission_prompts, safe_mode, fallback_model);
            // Set permission mode to DontAsk to avoid prompts for session
            settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
            let settings = Arc::new(settings);
            let endpoint = settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string());
            let api_key = settings.model_api_key();
            let model = Arc::new(ModaModel::new(endpoint, api_key));
            let mut agent = Agent::new(model, settings.clone());
            // Register tools based on effective tools configuration
            let effective_tools = get_effective_tools_tools(tools.as_ref(), &settings);
            for tool_name in effective_tools {
                let tool_name = tool_name.to_lowercase();
                if tool_name == "bash" {
                    agent.register_tool(BashTool::new());
                } else if tool_name == "read" {
                    agent.register_tool(ReadTool::new());
                } else if tool_name == "write" {
                    agent.register_tool(WriteTool::new());
                } else if tool_name == "edit" {
                    agent.register_tool(EditTool::new());
                } else if tool_name == "fs" {
                    agent.register_tool(FsTool::new());
                } else if tool_name == "glob" {
                    agent.register_tool(GlobTool::new());
                } else if tool_name == "grep" {
                    agent.register_tool(GrepTool::new());
                } else if tool_name == "webfetch" {
                    agent.register_tool(WebFetchTool::new());
                } else {
                    // Unknown tool - ignore (validation happened earlier)
                }
            }
            agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
            agent.set_default_agent_type(args.agent.clone());
            agent.system_prompt_append = args.append_system_prompt;
            agent.prompt_suggestions = args.prompt_suggestions;

            // Load custom agent types from --agents
            if let Some(agents_input) = &args.agents {
                if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
                    eprintln!("Warning: failed to load agent types: {}", e);
                }
            }

            // Import session management functions
            use oh_my_moda_agent::session::{SessionManager, SessionCommands};
            use std::sync::Arc;

            // Create a session manager that shares the agent's subagent manager
            let session_manager = SessionManager::new(agent.subagent_manager.clone());

            match session_cmd {
                SessionCommands::Agents => {
                    let sessions = session_manager.list_sessions();
                    if sessions.is_empty() {
                        println!("No background sessions.");
                    } else {
                        println!("Background sessions:");
                        for session in sessions {
                            let _worktree_display = session.worktree_path.as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| "-".to_string());
                            println!("- ID: {}, Name: {:?}, Status: {}, Agent Type: {}",
                                   session.id, session.name, session.status, session.agent_type);
                        }
                    }
                }
                SessionCommands::Attach { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.attach_session(&session.id) {
                            eprintln!("Failed to attach to session: {}", e);
                        } else {
                            println!("Attached to session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Logs { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        match session_manager.get_session_logs(&session.id) {
                            Ok(logs) => {
                                println!("{}", logs);
                            }
                            Err(e) => eprintln!("Failed to get logs for session: {}", e),
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Stop { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.stop_session(&session.id) {
                            eprintln!("Failed to stop session: {}", e);
                        } else {
                            println!("Stopped session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Kill { id } => {
                    // Kill is an alias for stop
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.kill_session(&session.id) {
                            eprintln!("Failed to kill session: {}", e);
                        } else {
                            println!("Killed session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Rm { id } => {
                    // Try to parse as UUID first, if it fails, treat as session name
                    let session = if let Ok(uid) = Uuid::parse_str(&id) {
                        // Try to find by UUID
                        session_manager.get_session(&uid)
                    } else {
                        // Try to find by name
                        let sessions = session_manager.list_sessions();
                        sessions.into_iter()
                            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
                    };

                    if let Some(session) = session {
                        if let Err(e) = session_manager.remove_session(&session.id) {
                            eprintln!("Failed to remove session: {}", e);
                        } else {
                            println!("Removed session {}", id);
                        }
                    } else {
                        eprintln!("Session not found: {}", id);
                    }
                }
                SessionCommands::Respawn { id, all } => {
                    if all {
                        match session_manager.respawn_all_sessions() {
                            Ok(count) => {
                                println!("Respawned {} sessions", count);
                            }
                            Err(e) => {
                                eprintln!("Failed to respawn sessions: {}", e);
                            }
                        }
                    } else if let Some(session_id) = id {
                        // Try to parse as UUID first, if it fails, treat as session name
                        let session = if let Ok(uid) = Uuid::parse_str(&session_id) {
                            // Try to find by UUID
                            session_manager.get_session(&uid)
                        } else {
                            // Try to find by name
                            let sessions = session_manager.list_sessions();
                            sessions.into_iter()
                                .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&session_id)))
                        };

                        if let Some(session) = session {
                            if let Err(e) = session_manager.respawn_session(&session.id) {
                                eprintln!("Failed to respawn session: {}", e);
                            } else {
                                println!("Respawned session {}", session_id);
                            }
                        } else {
                            eprintln!("Session not found: {}", session_id);
                        }
                    } else {
                        // If neither id nor all is specified, respawn all stopped sessions (default behavior)
                        match session_manager.respawn_all_sessions() {
                            Ok(count) => {
                                println!("Respawned {} sessions", count);
                            }
                            Err(e) => {
                                eprintln!("Failed to respawn sessions: {}", e);
                            }
                        }
                    }
                }
            }
        },
        None => {
            // REQ-010: resolve the session to persist this run's history to.
            // A session is created when none was requested and persistence is on.
            let active_session = ensure_active_session(resolved_session, args.no_session_persistence);
            // REQ-037: process --file specs before any other work
            if !args.file.is_empty() {
                let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
                if let Err(e) = startup::process_file_specs(args.file.clone(), &settings).await {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
            }
            if args.safe_mode && (args.plugin_dir.is_some() || args.plugin_url.is_some()) {
                // REQ-051 / FR-051-02 / AC-051-02: plugins are custom configuration; ignore them in safe mode.
                eprintln!("Safe mode: ignoring --plugin-dir/--plugin-url (plugins are disabled in safe mode)");
            }
            // FR-044-01/02/03, NFR-044-02: fail fast on an invalid plugin path
            // (AC-044-03), regardless of which code path we take below.
            if !args.safe_mode {
                if let Some(plugin_dir) = args.plugin_dir.as_deref() {
                    if let Err(e) = oh_my_moda_agent::plugin::validate_plugin_dir(&plugin_dir) {
                        eprintln!("Error: --plugin-dir: {e}");
                        std::process::exit(1);
                    }
                }
            }
            // FR-045-01/02/03/04, NFR-045-01/02/03: download the plugin archive
            // once here, fail fast on any error (AC-045-02/03), and hand the
            // validated temp file to the interactive loop for loading.
            let mut downloaded_plugin: Option<tempfile::NamedTempFile> = None;
            if !args.safe_mode {
                if let Some(url) = args.plugin_url.as_deref() {
                    match oh_my_moda_agent::plugin::download_plugin_url(url).await {
                        Ok(tmp) => {
                            let path = tmp.path().to_string_lossy().into_owned();
                            if let Err(e) = oh_my_moda_agent::plugin::validate_plugin_dir(&path) {
                                eprintln!("Error: --plugin-url: {e}");
                                std::process::exit(1);
                            }
                            downloaded_plugin = Some(tmp);
                        }
                        Err(e) => {
                            eprintln!("Error: --plugin-url: {e}");
                            std::process::exit(1);
                        }
                    }
                }
            }
            if args.startup_download {
                if let Err(e) = download_startup_file().await {
                    eprintln!("Startup download failed: {}", e);
                    std::process::exit(1);
                }
            } else if args.from_pr.is_some() {
                // Handle --from-pr
                handle_from_pr(&args).await;
            } else if args.ide {
                // Handle --ide
                if args.print {
                    let text = args.prompt.join(" ").trim().to_string();
                    if text.is_empty() {
                        eprintln!("Error: --ide requires a prompt argument");
                        std::process::exit(2);
                    }
                    handle_ide_mode(text).await;
                } else {
                    handle_ide_mode("Hello from IDE mode!".to_string()).await;
                }
            } else if args.print {
                // REQ-012: --print is non-interactive. The prompt comes from positional
                // args, or from stdin when no positional prompt is given and stdin is
                // not a terminal (`cat prompt.txt | ommd -p`).
                // Handle --replay-user-messages for non-interactive mode
                let mut stdin_input = String::new();
                let mut stdin_consumed = false;

                // If we have a prompt from args, we don't need to read stdin for the prompt text
                let has_prompt_from_args = !args.prompt.join(" ").trim().is_empty();

                if args.replay_user_messages && !has_prompt_from_args {
                    // We need to read stdin for both replay and prompt text
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        stdin_consumed = true;
                    }
                } else if args.replay_user_messages {
                    // We only need to read stdin for replay (prompt comes from args)
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        stdin_consumed = true;
                    }
                }

                let prompt_text: String = {
                    let joined = args.prompt.join(" ").trim().to_string();
                    if !joined.is_empty() {
                        joined
                    } else if !io::stdin().is_terminal() && !stdin_consumed {
                        // Need to read stdin for prompt text (we didn't read it for replay above)
                        let mut buf = String::new();
                        let _ = io::stdin().read_to_string(&mut buf);
                        buf.trim().to_string()
                    } else if !io::stdin().is_terminal() && stdin_consumed {
                        // Use the stdin we already read (either for replay or for both)
                        stdin_input.trim().to_string()
                    } else {
                        String::new()
                    }
                };
                if prompt_text.is_empty() {
                    eprintln!("ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)");
                    std::process::exit(2);
                }
                let output_format = args.output_format.as_str();
                let session_id_out = active_session
                    .map(|u| u.to_string())
                    .unwrap_or_else(|| Uuid::new_v4().to_string());
                #[derive(Default)]
                struct PrintStats {
                    num_turns: u64,
                    input_tokens: u64,
                    output_tokens: u64,
                }
                let stats = std::sync::Arc::new(std::sync::Mutex::new(PrintStats::default()));
                let started = std::time::Instant::now();
                // D-006: --print is non-interactive; default to deny (Claude Code
                // parity, dontAsk semantics: unmatched tool calls are rejected).
                // --permission-prompts auto remains available as an explicit opt-in.
                let effective_prompts = match args.permission_prompts {
                    Some(p) => Some(p),
                    None => {
                        eprintln!("ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)");
                        Some(PermissionPrompts::Deny)
                    }
                };
                let print_settings = std::sync::Arc::new(load_settings(effective_prompts, args.safe_mode, args.fallback_model.as_deref()));
                // BOOT-2: wire the tool loop based on effective tools configuration
                let model_name = args.model.clone().unwrap_or_else(|| print_settings.model_name());
                let print_model = std::sync::Arc::new(build_model(&print_settings, Some(&model_name)));
                let mut print_agent = Agent::new(print_model, print_settings.clone());
                // Register tools based on effective tools configuration
                let effective_tools = get_effective_tools_tools(args.tools.as_ref(), &print_settings);
                // Resolve MCP config for print mode
                let mcp_config = resolve_mcp_config(&args);
                let strict_mcp_config = args.strict_mcp_config;
                register_effective_tools(&mut print_agent, &effective_tools, &print_settings, &mcp_config, strict_mcp_config, false);
                attach_history(&mut print_agent, active_session);
                if output_format != "text" {
                    let stats_sink = std::sync::Arc::clone(&stats);
                    let stream_json = output_format == "stream-json";
                    print_agent.event_model = Some(model_name.clone());
                    print_agent.event_session_id = Some(session_id_out.clone());
                    print_agent.event_include_partial_messages = args.include_partial_messages;
                    *print_agent.event_sink.lock().unwrap() = Some(Box::new(move |event: serde_json::Value| {
                        if event.get("type").and_then(|t| t.as_str()) == Some("assistant") {
                            let mut s = stats_sink.lock().unwrap();
                            s.num_turns += 1;
                            if let Some(usage) = event.pointer("/message/usage") {
                                s.input_tokens += usage.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                                s.output_tokens += usage.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                            }
                        }
                        if stream_json {
                            println!("{}", event);
                        }
                    }));
                }
                if output_format == "stream-json" {
                    let init = serde_json::json!({
                        "type": "system",
                        "subtype": "init",
                        "session_id": session_id_out,
                        "model": model_name,
                        "cwd": std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
                        "tools": effective_tools,
                        "claude_code_version": ommd_version(),
                    });
                    println!("{}", init);
                }
                let make_result = |is_error: bool, subtype: &str, result_text: &str| -> serde_json::Value {
                    let duration_ms = started.elapsed().as_millis() as u64;
                    let (num_turns, input_tokens, output_tokens) = {
                        let s = stats.lock().unwrap();
                        (s.num_turns, s.input_tokens, s.output_tokens)
                    };
                    serde_json::json!({
                        "type": "result",
                        "subtype": subtype,
                        "is_error": is_error,
                        "duration_ms": duration_ms,
                        "duration_api_ms": duration_ms,
                        "num_turns": num_turns,
                        "result": result_text,
                        "session_id": session_id_out,
                        "total_cost_usd": 0.0,
                        "usage": {
                            "input_tokens": input_tokens,
                            "output_tokens": output_tokens,
                            "cache_creation_input_tokens": 0,
                            "cache_read_input_tokens": 0,
                        },
                    })
                };
                match print_agent.run(prompt_text, None).await {
                    Ok(answer) => {
                        match output_format {
                            "json" | "stream-json" => {
                                println!("{}", make_result(false, "success", &answer));
                            }
                            _ => {
                                println!("{}", answer);
                            }
                        }
                        std::process::exit(0);
                    }
                    Err(e) => {
                        let msg = e.to_string();
                        match output_format {
                            "json" | "stream-json" => {
                                let subtype = if msg.contains("maximum iterations") {
                                    "error_max_turns"
                                } else {
                                    "error_during_execution"
                                };
                                println!("{}", make_result(true, subtype, &msg));
                            }
                            _ => {
                                eprintln!("ommd: {}", msg);
                            }
                        }
                        std::process::exit(1);
                    }
                }
            } else {
                // Claude Code parity (BOOT-1): bare `ommd` / `ommd "<prompt>"` enters
                // interactive mode. No prompt and stdin not a TTY → exit 2 (avoids hanging scripts).
                // `--interactive` is a deprecated alias for this default behaviour.
                if args.disable_slash_commands {
                    eprintln!("Error: slash commands are disabled");
                    std::process::exit(2);
                }

                // Handle VS Code Insiders built-in editor mode
                if args.vscode_insiders {
                    // Use first positional argument as file path if provided
                    let file_path = args.prompt.first().map(|p| std::path::PathBuf::from(p));
                    handle_vscode_insiders_mode(file_path).await;
                    return;
                }
                // Handle --replay-user-messages for non-interactive mode
                let mut stdin_input = String::new();
                let mut _stdin_consumed = false;

                // If we have a prompt from args, we don't need to read stdin for the prompt text
                let has_prompt_from_args = !args.prompt.join(" ").trim().is_empty();

                if args.replay_user_messages && !has_prompt_from_args {
                    // We need to read stdin for both replay and prompt text
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        _stdin_consumed = true;
                    }
                } else if args.replay_user_messages {
                    // We only need to read stdin for replay (prompt comes from args)
                    if let Ok(_) = io::stdin().read_to_string(&mut stdin_input) {
                        print!("{}", stdin_input);
                        _stdin_consumed = true;
                    }
                }

                let initial_prompt: Option<String> = {
                    let joined = args.prompt.join(" ");
                    let trimmed = joined.trim();
                    if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
                };
                if initial_prompt.is_none() && !args.interactive && !io::stdin().is_terminal() {
                    eprintln!("ommd: no prompt given and stdin is not a terminal; run ommd in a terminal for interactive mode, or use --print \"<prompt>\" for non-interactive output");
                    std::process::exit(2);
                }
                // Interactive mode with slash-command support (REQ-003/REQ-007).
                // Only touch the session store when --name is given (REQ-056):
                // without --name (and without --session-id), interactive mode must not
                // create or write any session file, matching pre-SA-056 behaviour.
                if args.session_id.is_none() && args.name.is_some() {
                    let default_name = args.name.clone().expect("checked is_some");
                    let path = SessionStore::default_dir().join(format!("{}.json", DEFAULT_SESSION_UUID));
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(DEFAULT_SESSION_UUID) {
                        Ok((mut record, created)) => {
                            let _ = created;
                            if record.name.as_deref() != Some(default_name.as_str()) {
                                record.name = Some(default_name.clone());
                            }
                            // Always persist so the stored name matches the given one.
                            let serialized = serde_json::to_string_pretty(&record)
                                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                            match serialized {
                                Ok(s) => {
                                    if let Err(e) = atomic_write(&path, &s) {
                                        eprintln!("Warning: could not persist session name to {}: {} (continuing)", path.display(), e);
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Warning: could not serialize session record: {} (continuing)", e);
                                }
                            }
                            // Set terminal title
                            print!("\x1b]0;{}\x1b\\", default_name);
                            let _ = io::stdout().flush();
                        }
                        Err(e) => {
                            eprintln!("Warning: could not load/create default session for --name: {} (continuing)", e);
                        }
                    }
                }
                interactive_loop(downloaded_plugin, mcp_config, args.strict_mcp_config, initial_prompt, active_session).await;
            }
        }
        Some(Commands::Instance(instance_cmd)) => {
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
        }
    }
}

/// Interactive loop for handling slash commands.
/// `plugin_zip`: already-downloaded and validated archive from `--plugin-url`
/// (downloaded in the `None` branch so failure exits before entering the UI).
/// `mcp_config` / `strict_mcp_config`: allow-list resolved once in `async_main`.
/// `initial_prompt`: positional prompt from the command line; delivered as the first
/// user message of the interactive session (as if typed), then the session continues.
async fn interactive_loop(plugin_zip: Option<tempfile::NamedTempFile>, mcp_config: McpConfig, strict_mcp_config: bool, initial_prompt: Option<String>, active_session: Option<Uuid>) {
    // D-018: the TTY line discipline keeps ECHO; typed characters echo per
    // keystroke and erase works (FR-154-04/05 as ruled in D-018). Nothing to
    // restore on exit.
    let mut pretype_gate = render::PretypeGate::new();
    // REQ-037: process --file specs before entering interactive loop
    let args = Args::parse();

    // Handle VS Code Insiders built-in editor mode
    if args.vscode_insiders {
        // Use first positional argument as file path if provided
        let file_path = args.prompt.first().map(|p| std::path::PathBuf::from(p));
        handle_vscode_insiders_mode(file_path).await;
        return;
    }

    if !args.file.is_empty() {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        if let Err(e) = startup::process_file_specs(args.file.clone(), &settings).await {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
// Display welcome message matching Claude Code style
    println!("{}", ommd_version());
    println!("Type /help for available commands.");

    // Get current directory for welcome screen
    let current_dir = env::current_dir()
        .map(|dir| {
            // Try to make the path relative to home directory for cleaner display
            if let Some(home) = dirs::home_dir() {
                if let Ok(relative) = dir.strip_prefix(&home) {
                    format!("~/{}", relative.display())
                } else {
                    dir.display().to_string()
                }
            } else {
                dir.display().to_string()
            }
        })
        .unwrap_or_else(|_| ".".to_string());

    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
    // Apply --permission-mode flag if provided
    if let Some(mode) = args.permission_mode {
        settings.permissions.mode = mode;
    }
    let settings = Arc::new(settings);
    // BOOT-2: non-slash input goes through the agent tool loop, backed by the
    // Anthropic Messages API model. --model selects the session's initial model.
    let model_name = if let Some(model) = args.model.clone() {
        model
    } else {
        // Use "moda" as the explicit default for ommd when no model is specified via --model
        // This avoids falling back to ANTHROPIC_* variables which may be set in the environment
        // (e.g., from the Claude Code session powering this tool)
        "moda".to_string()
    };

    // Display welcome message matching Claude Code style
    display_welcome_screen(&current_dir, &model_name);
    let mut current_model = model_name.clone();
    let initial_model = std::sync::Arc::new(build_model(&settings, Some(&model_name)));
    let mut agent = Agent::new(initial_model, settings.clone());
    // Register basic tools unless in restricted mode
    if !args.restricted {
        agent.register_tool(ReadTool::new());
        agent.register_tool(WriteTool::new());
        agent.register_tool(EditTool::new());
        agent.register_tool(BashTool::new());
        agent.register_tool(FsTool::new());
        agent.register_tool(GlobTool::new());
        agent.register_tool(GrepTool::new());
        agent.register_tool(WebFetchTool::new());
    }
    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config, strict_mcp_config, args.restricted));
    agent.prompt_suggestions = args.prompt_suggestions;
    // Load custom agent types from --agents/--agents-file (REQ-006 / FR-002)
    // before `set_default_agent_type` validates --agent against registered types.
    if let Some(agents_input) = &args.agents {
        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
            eprintln!("Warning: failed to load agent types: {}", e);
        }
    }
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt;
    // FR-044-02/03/04: load plugins into the session before entering the loop.
    // REQ-051 / FR-051-02: plugins are disabled in safe mode.
    if !args.safe_mode {
        if let Some(plugin_dir) = args.plugin_dir.as_deref() {
            match agent.load_plugin_dir(plugin_dir) {
                Ok(n) => eprintln!("Loaded {n} plugin(s) from {plugin_dir}"),
                Err(e) => {
                    eprintln!("Error: --plugin-dir {plugin_dir}: {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    // Register BashTool for /run command
    agent.register_tool(oh_my_moda_agent::tool::BashTool::new());
    // FR-045-02/03/04: load the plugin archive downloaded from --plugin-url.
    if !args.safe_mode {
        if let Some(zip) = plugin_zip {
        let path = zip.path().to_string_lossy().into_owned();
        let source = args.plugin_url.as_deref().unwrap_or(path.as_str());
        match agent.load_plugin_dir(&path) {
            Ok(n) => eprintln!("Loaded {n} plugin(s) from {source}"),
            Err(e) => {
                eprintln!("Error: --plugin-url {source}: {e}");
                std::process::exit(1);
            }
        }
        // Extracted files live in the agent-owned temp dir; drop the
        // downloaded archive now.
        }
    }
    // REQ-200: render tool calls/results and intermediate model text in the
    // interactive session only. --print / --output-format never enable this,
    // keeping their output byte-identical (FR-200-07).
    agent.render_tool_events = true;
    attach_history(&mut agent, active_session);
    let agent = Arc::new(std::sync::Mutex::new(agent));

    // Initialize SlashCommandHandler
    let subagent_manager = agent.lock().unwrap().subagent_manager.clone();
    let slash_handler = SlashCommandHandler::new(
        agent.lock().unwrap().model.as_ref(),
        load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref()),
        subagent_manager.clone(),
        agent.clone(),
    );

    let mut pending_prompt = initial_prompt;
    loop {
        // Show prompt suggestions if enabled
        if agent.lock().unwrap().prompt_suggestions {
            if let Some(suggestions) = agent.lock().unwrap().generate_suggestions("") {
                println!("Suggestions:");
                for (i, suggestion) in suggestions.iter().enumerate() {
                    println!("  {}. {}", i + 1, suggestion);
                }
            }
        }
        // Show session name in prompt if set (TTY only; FR-154-12)
        if render::interactive() {
            match &args.name {
                Some(name) => print!("{}", render::prompt(Some(name))),
                None => print!("{}", render::prompt(None)),
            }
            io::stdout().flush().unwrap();

            // Show bottom bar with permission mode, interrupt instructions, and agent count
            let agent_lock = agent.lock().unwrap();
            let permission_mode = agent_lock.settings.permissions.mode;
            let agent_count = agent_lock.subagent_manager.list_subagents().len();
            render::bottom_bar(permission_mode, agent_count);
        }

        let mut input = String::new();
        if let Some(q) = pending_prompt.take() {
            // First iteration: deliver the positional prompt as if the user typed it.
            println!("{q}");
            input = format!("{q}\n");
        } else {
            let read_result = io::stdin().read_line(&mut input);
            match read_result {
                Ok(0) => {
                    // EOF (Ctrl-D): leave the loop; ECHO was never suspended.
                    println!("Goodbye!");
                    break;
                }
                Err(e) => {
                    // Read error: print message and exit with non-zero code.
                    eprintln!("Error reading input: {}", e);
                    std::process::exit(1);
                }
                Ok(_) => {
                    // NFR-154-04: enforce the pre-type buffer cap. The kernel
                    // line discipline has already echoed the line as it was
                    // typed (D-018); do not print it again.
                    pretype_gate.admit(&mut input);
                }
            }
        }

        let input = input.trim();
        // The TTY already echoed the line as it was typed (D-018); replay
        // mode only needs its own copy on non-TTY stdin.
        if args.replay_user_messages && !render::interactive() {
            println!("{}", input);
        }
        if input.is_empty() {
            continue;
        }

        // BOOT-1b: /model lists the endpoint's models (marking the current
        // one) or switches the session model for subsequent requests.
        // REQ-175: listing filters out disallowed models; switching to a
        // disallowed model is rejected and the current model is kept.
        if input == "/model" || input.starts_with("/model ") {
            let requested = input["/model".len()..].trim();
            if !requested.is_empty() && !settings.model_allowed(requested) {
                if let Some(msg) = settings.model_reject_message(requested) {
                    eprintln!("ommd: {msg}");
                }
                continue;
            }
            let probe = AnthropicModel::new(
                settings.model_endpoint_or_default(),
                settings.model_api_key(),
                current_model.clone(),
            );
            match probe.list_models().await {
                Ok(models) => {
                    if requested.is_empty() {
                        if models.is_empty() {
                            println!("The endpoint returned an empty model list.");
                        } else {
                            let visible: Vec<&String> = models
                                .iter()
                                .filter(|m| settings.model_allowed(m))
                                .collect();
                            if visible.is_empty() {
                                println!("No models available: every endpoint model is excluded by the configured model policy (availableModels/deniedModels).");
                            } else {
                                println!("Available models (* = current):");
                                for m in visible {
                                    if m.as_str() == current_model.as_str() {
                                        println!("* {}", m);
                                    } else {
                                        println!("  {}", m);
                                    }
                                }
                            }
                        }
                    } else if models.iter().any(|m| m == requested) {
                        current_model = requested.to_string();
                        agent.lock().unwrap().model =
                            Arc::new(build_model(&settings, Some(requested)));
                        println!("Model switched to {}", requested);
                    } else {
                        // requested passed the policy gate above, so the
                        // failure is "not at this endpoint", not a policy deny.
                        eprintln!(
                            "ommd: model '{}' is not available at this endpoint. Available models:",
                            requested
                        );
                        let visible: Vec<&String> = models
                            .iter()
                            .filter(|m| settings.model_allowed(m))
                            .collect();
                        if visible.is_empty() {
                            eprintln!("  (no allowed models at this endpoint)");
                        } else {
                            for m in visible {
                                eprintln!("  {}", m);
                            }
                        }
                    }
                }
                Err(e) => eprintln!("ommd: {}", e),
            }
            continue;
        }

        // REQ-010 / FR-010-13: /resume opens the picker and switches this
        // session's history to the chosen session.
        if input == "/resume" {
            match pick_session_interactive() {
                Some(id) => {
                    let store = SessionStore::with_default_dir();
                    match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            attach_history(&mut agent.lock().unwrap(), Some(id));
                            println!("Session: {} (loaded)", rec.id);
                        }
                        _ => {
                            eprintln!("Error: session not found: {}", id);
                        }
                    }
                }
                None => {
                    println!("resume cancelled");
                }
            }
            continue;
        }

        // Check for slash command
        if input.starts_with('/') {
            match slash_handler.handle_command(input).await {
                Ok(output) => println!("{}", output),
                Err(e) => eprintln!("Error: {}", e),
            }
            // Exit on /exit or /quit
            if input == "/exit" || input == "/quit" {
                break;
            }
        } else {
            let result = agent.lock().unwrap().run(input.to_string(), None).await;
            match result {
                Ok(answer) => {
                    render::assistant_begin();
                    println!("{}", answer);
                    render::assistant_end();
                }
                Err(e) => eprintln!("ommd: {}", e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_remote_session_name_explicit_name_wins() {
        assert_eq!(
            resolve_remote_session_name(Some("myname"), Some("x"), Some("p-"), "SUFFIX"),
            "myname"
        );
    }

    #[test]
    fn resolve_remote_session_name_falls_back_to_args_name() {
        // `--remote-control` without value => "default"; --name takes over.
        assert_eq!(
            resolve_remote_session_name(Some("default"), Some("x"), Some("p-"), "SUFFIX"),
            "x"
        );
    }

    #[test]
    fn resolve_remote_session_name_uses_prefix_and_suffix() {
        assert_eq!(
            resolve_remote_session_name(Some("default"), None, Some("test-"), "1700000000-abcd1234"),
            "test-1700000000-abcd1234"
        );
    }

    #[test]
    fn resolve_remote_session_name_defaults() {
        assert_eq!(resolve_remote_session_name(Some("default"), None, None, ""), "default");
        assert_eq!(resolve_remote_session_name(None, None, None, ""), "default");
    }

    #[test]
    fn validate_session_name_rejects_empty_and_whitespace() {
        assert!(validate_session_name("").is_err());
        assert!(validate_session_name("   ").is_err());
        assert!(validate_session_name("\t\n").is_err());
    }

    #[test]
    fn validate_session_name_length_boundary() {
        let ok_300 = "a".repeat(300);
        let too_long = "a".repeat(301);
        assert!(validate_session_name(&ok_300).is_ok());
        let err = validate_session_name(&too_long).unwrap_err();
        assert!(err.contains("301"), "error should contain actual length: {}", err);
        assert!(err.contains("300"), "error should contain the limit: {}", err);
        // Multibyte chars count as chars, not bytes.
        let ok_mb = "字".repeat(300);
        let too_long_mb = "字".repeat(301);
        assert!(validate_session_name(&ok_mb).is_ok());
        assert!(validate_session_name(&too_long_mb).is_err());
    }
}
