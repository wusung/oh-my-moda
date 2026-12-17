use crate::*;

mod agents;
mod attach;
mod kill;
mod list;
mod logs;
mod rm;
mod respawn;
mod stop;
mod store;

pub(crate) use self::store::{BackgroundSessionStore, register_bg_session};
pub(crate) use {self::agents::run as agents_run, self::attach::run as attach_run};
pub(crate) use {self::kill::run as kill_run, self::logs::run as logs_run, self::rm::run as rm_run};
pub(crate) use self::stop::run as stop_run;
pub(crate) use self::respawn::run as respawn_run;

/// Background session management subcommands (`ommd background <subcommand>`).
/// Mirrors `claude agents`/`attach`/`logs`/`stop`/`kill`/`rm`/`respawn`
/// (REQ-062) on top of a persisted background-session store.
#[derive(Debug, clap::Subcommand)]
pub(crate) enum BackgroundCommands {
    /// List all background sessions (id, name, status, created, working directory).
    #[command(name = "agents")]
    Agents,
    /// Attach the terminal to a background session (by short id, UUID or name).
    Attach {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Print a background session's recent terminal output without changing its state.
    Logs {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Stop a background session (keeps its conversation; attach again later).
    Stop {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Kill a background session (alias for stop).
    Kill {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Remove a background session (only when it has stopped; conversation kept).
    Rm {
        /// Short id, UUID or name prefix of the session.
        id: String,
    },
    /// Respawn a background session with the current ommd version; --all respawns all.
    Respawn {
        /// Short id, UUID or name prefix of the session; omitted means all with --all.
        #[arg(long = "all", action = clap::ArgAction::SetTrue)]
        all: bool,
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
