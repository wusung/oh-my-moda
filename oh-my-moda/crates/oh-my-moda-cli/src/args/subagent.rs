#[derive(Debug, clap::Subcommand)]
pub(crate) enum SubagentCommands {
    /// Create a new subagent
    Create {
        /// Agent type to create
        #[clap(long)]
        agent: String,
        /// Isolation mode (none, worktree, remote)
        #[clap(long, default_value = "none")]
        isolation: String,
        /// JSON string or file path containing custom agent types
        #[clap(long)]
        agents: Option<String>,
        /// Treat --agents as a file path
        #[clap(long, action = clap::ArgAction::SetTrue)]
        agents_file: bool,
    },
    /// List all active subagents
    List,
    /// Get status of a subagent
    Status {
        /// UUID of the subagent
        uuid: String,
    },
    /// Terminate a subagent
    Terminate {
        /// UUID of the subagent
        uuid: String,
    },
    /// Send a message to a subagent
    Send {
        /// UUID of the subagent
        uuid: String,
        /// Message to send
        message: String,
    },
}
