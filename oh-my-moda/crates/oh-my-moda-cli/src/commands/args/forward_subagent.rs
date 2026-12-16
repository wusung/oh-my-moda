use crate::*;

/// `ommd forward-subagent` 的參數（純搬移自 `src/args.rs`，不改行為）。
#[derive(Debug, clap::Args)]
pub(crate) struct ForwardSubagentArgs {
    /// The type of subagent to forward to (e.g., "claude", "explore").
    #[clap(long)]
    pub(crate) subagent_type: String,
    /// The prompt to forward to the subagent.
    #[clap(long)]
    pub(crate) prompt: String,
    /// Optional task ID for tracking.
    #[clap(long)]
    pub(crate) task_id: Option<String>,
    /// Optional metadata in JSON format.
    #[clap(long)]
    pub(crate) metadata: Option<String>,
}
