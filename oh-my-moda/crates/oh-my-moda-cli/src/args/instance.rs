#[derive(Debug, clap::Subcommand)]
pub(crate) enum InstanceCommands {
    /// List all Herdr instances
    List,
    /// Start an agent instance
    Start {
        /// Label of the instance (e.g., swe-3, lead, pm)
        label: String,
    },
    /// Stop an agent instance
    Stop {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
    /// Restart an agent instance
    Restart {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
    /// Get logs for an agent instance
    Logs {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
}
