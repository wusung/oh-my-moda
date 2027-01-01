use crate::*;

mod agents;
mod attach;
pub(crate) mod conflict;
pub(crate) mod daemon;
mod identity;
#[cfg(unix)]
pub(crate) mod ipc;
mod kill;
mod list;
mod logs;
mod process;
mod respawn;
mod rm;
mod stop;
mod store;
pub(crate) mod trust;
pub(crate) mod worktree;
#[cfg(test)]
mod tests;

pub(crate) use store::{BackgroundSessionRecord, BackgroundSessionStore, note_worker_conversation};

/// Background session management subcommands (`ommd background <subcommand>`).
/// Mirrors `claude agents`/`attach`/`logs`/`stop`/`kill`/`rm`/`respawn`
/// (REQ-062) on top of a persisted background-session store.
#[derive(Debug, clap::Subcommand)]
pub(crate) enum BackgroundCommands {
    /// List all background sessions (id, name, status, created, working directory).
    #[command(name = "agents")]
    Agents,
    /// Open a background session in this terminal: follow its output, then resume its conversation.
    Attach {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Print a background session's recent terminal output without changing its state.
    Logs {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Stop a background session's process (keeps its conversation; attach again later).
    Stop {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Kill a background session (alias for stop).
    Kill {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Remove a stopped or exited background session and its log (conversation kept).
    Rm {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Restart a background session's process with the current ommd.
    Respawn {
        /// Restart every running background session.
        #[arg(long, conflicts_with = "id")]
        all: bool,
        /// Short id, UUID or name prefix of the session; omitted means the newest one.
        id: Option<String>,
    },
}

pub(crate) fn run(cmd: BackgroundCommands) {
    let store = BackgroundSessionStore::with_default_dir();
    match cmd {
        BackgroundCommands::Agents => agents::run(&store),
        BackgroundCommands::Attach { id } => attach::run(id, &store),
        BackgroundCommands::Logs { id } => logs::run(id, &store),
        BackgroundCommands::Stop { id } => stop::run(id, &store),
        BackgroundCommands::Kill { id } => kill::run(id, &store),
        BackgroundCommands::Rm { id } => rm::run(id, &store),
        BackgroundCommands::Respawn { id, all } => respawn::run(id, all, &store),
    }
}
