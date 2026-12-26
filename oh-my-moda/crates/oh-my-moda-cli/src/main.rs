use clap::Parser;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::session::SessionCommands;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_agent::model_access;
use oh_my_moda_agent::tool::{ReadTool, WriteTool, EditTool, BashTool, GlobTool, GrepTool, WebFetchTool, EnterPlanMode, ExitPlanMode};
use oh_my_moda_cli::filter::filter_by_label;
use oh_my_moda_cli::validate::validate_prefix;
use oh_my_moda_cli::memory::MemoryCommand;
use oh_my_moda_cli::render;
use oh_my_moda_agent::cli_session_store::{atomic_write, SessionError, SessionStore};
use oh_my_moda_agent::subagent::IsolationMode;
use uuid::Uuid;
use std::sync::Arc;
use crossterm::{
    cursor::MoveTo,
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent},
    execute,
    style::{Color, Print, SetForegroundColor},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use std::io::{self, stdout, Write, Read, IsTerminal};
use std::env;

mod app;
mod args;
mod max_tokens;
mod commands;
mod editor;
mod interactive;
use oh_my_moda_cli::paste;
mod prompt_sigint;
mod retry_setup;
mod session_helpers;
mod session_plugins;
mod setup;
mod tools;
use app::*;
use args::*;
use editor::*;
use interactive::*;
use session_helpers::*;
use setup::*;
use tools::*;
mod startup;
use startup::download_startup_file;

mod ide;
use ide::handle_ide_mode;

mod instance;
pub(crate) mod remote_control;
mod workspace_trust;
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

/// 將命令列參數收集為 UTF-8 String。`std::env::args()` 會在遇到非 UTF-8
/// 參數時 panic（exit 101），此處改用 `args_os()` 並於編碼錯誤時印出說明
/// 並以非零結束碼退出，不崩潰、不送請求。
fn collect_args_utf8() -> Vec<String> {
    std::env::args_os()
        .map(|arg| {
            arg.into_string().unwrap_or_else(|os_string| {
                eprintln!(
                    "ommd: error: command-line argument is not valid UTF-8: {}",
                    os_string.to_string_lossy()
                );
                std::process::exit(1);
            })
        })
        .collect()
}

fn main() {
    oh_my_moda_config::rm_guard::enter(ommd_version()); // 以 `rm` 執行時不會返回（D-256），因此先於登記
    oh_my_moda_cli::proc_privacy::start(); // 必須緊接在上一行之後（D-187）
    // D-018: the terminal line discipline keeps ECHO for the whole session;
    // typed characters echo per keystroke and erase/backspace works. No
    // session-wide echo guard anymore.
    unsafe { oh_my_moda_config::trust::take_env_request() }; // SAFETY: 尚未建立其他執行緒（D-113）
    let (argv, deprecated_print) = preprocess_print_argv(collect_args_utf8());
    let mut args = Args::parse_from(argv);
    // REBRAND-oh-my-jet-1: --version 印 `<版號> (oh my jet)`（對標 CC `<版號> (Claude Code)`），crate 名與執行檔名 ommd 不動。
    if args.version == Some(true) {
        println!("{} (oh my jet)", ommd_version());
        std::process::exit(0);
    }
    oh_my_moda_cli::proc_privacy::register_cwd(); // D-187：--help 已由 clap 結束，--version 已於上方結束，兩者都不登記
    // Set environment variables from command line arguments
    args::launch_paths::apply(&mut args);
    setup::settings_env::apply(&mut args);
    setup::apply_config(&mut args);
    apply_max_turns(args.print, args.max_turns); max_tokens::apply_max_tokens(args.print, &args.max_tokens); retry_setup::apply();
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
    if args.forward_subagent_text && !(args.print && args.output_format == "stream-json") {
        eprintln!("Error: --forward-subagent-text requires --print and --output-format=stream-json");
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
    // runs with cwd inside the new worktree. 信任判定更早（D-114）。
    setup::proxy_check::exit_if_invalid(&args); workspace_trust::at_startup(&args);
    if let Some(requested) = args.worktree.clone() {
        if let Err(e) = commands::background::worktree::enter(requested) {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
    // REQ-051 / AC-051-04: always indicate when running in safe mode.
    if args.safe_mode {
        crate::setup::safe_mode_notice::print();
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
        // REQ-036 / REQ-104: register, daemonize and supervise a background session.
        commands::background::daemon::start(&args);
    }

    let runtime = tokio::runtime::Runtime::new().expect("failed to build tokio runtime");
    runtime.block_on(async_main(args));
}

#[cfg(test)]
mod tests;
