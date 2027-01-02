//! `ommd session`（REQ-219）：既有使用者的相容入口。
//! 各子命令呼叫頂層命令的同一套實作與儲存（FR-219-10），不建立 Agent、模型或 MCP 連線（FR-219-11）。

use crate::commands;
use crate::Args;

mod list;
mod removed;

/// Commands for `ommd session`.
#[derive(Debug, clap::Subcommand)]
pub(crate) enum SessionCommands {
    /// Attach to a background session. Same as `ommd attach`.
    Attach {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Removed (FR-219-09).
    #[command(hide = true, disable_help_flag = true)]
    Create {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Stop a background session. Same as `ommd kill`.
    Kill {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// List background sessions (same as `ommd agents`), then stored conversations.
    List,
    /// Print a background session's recent output. Same as `ommd logs`.
    Logs {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Restart a background session's process. Same as `ommd respawn`.
    Respawn {
        /// Restart every running background session.
        #[arg(long, conflicts_with = "id")]
        all: bool,
        /// Short id, UUID or name prefix of the session; omitted means the newest one.
        id: Option<String>,
    },
    /// Removed (FR-219-08).
    #[command(hide = true, disable_help_flag = true)]
    RespawnOne {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        _args: Vec<String>,
    },
    /// Remove a stopped or exited background session. Same as `ommd rm`.
    Rm {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Stop a background session. Same as `ommd stop`.
    Stop {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
}

pub(crate) fn run(cmd: SessionCommands, args: Args) {
    match cmd {
        SessionCommands::Attach { id } => commands::attach::run(id),
        SessionCommands::Create { .. } => removed::run("create", "ommd --bg \"<prompt>\""),
        SessionCommands::Kill { id } => commands::kill::run(id),
        SessionCommands::List => list::run(&args),
        SessionCommands::Logs { id } => commands::logs::run(id),
        SessionCommands::Respawn { all, id } => commands::respawn::run(id, all),
        SessionCommands::RespawnOne { .. } => removed::run("respawn-one", "ommd respawn <id>"),
        SessionCommands::Rm { id } => commands::rm::run(id),
        SessionCommands::Stop { id } => commands::stop::run(id),
    }
}
