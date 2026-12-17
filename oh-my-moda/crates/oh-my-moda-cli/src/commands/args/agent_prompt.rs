use crate::*;

/// `ommd agent-prompt` 的參數（純搬移自 `src/args.rs`，不改行為）。
#[derive(Debug, clap::Args)]
pub(crate) struct AgentPromptArgs {
    /// Agent name or label to prompt. Exact name match is preferred; otherwise a
    /// case-insensitive substring (label) match on the registered agent type names.
    pub(crate) agent: String,
    /// The prompt to send to the agent.
    pub(crate) prompt: String,

    /// Optional task ID for tracking.
    #[clap(long)]
    pub(crate) task_id: Option<String>,

    /// Optional metadata in JSON format.
    #[clap(long)]
    pub(crate) metadata: Option<String>,
}
