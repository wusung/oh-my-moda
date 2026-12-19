use crate::*;

/// `ommd agent-prompt` 的參數（純搬移自 `src/args.rs`，不改行為）。
#[derive(Debug, clap::Args)]
pub(crate) struct AgentPromptArgs {
    /// Agent name or label to prompt. Exact name match is preferred; otherwise a
    /// case-insensitive substring (label) match on the registered agent type names.
    /// 未給 --json 時為必填；與 --json 二選一。
    #[clap(required_unless_present = "json")]
    pub(crate) agent: Option<String>,
    /// The prompt to send to the agent.
    /// 未給 --json 時為必填；與 --json 二選一。
    #[clap(required_unless_present = "json")]
    pub(crate) prompt: Option<String>,

    /// Optional task ID for tracking.
    #[clap(long)]
    pub(crate) task_id: Option<String>,

    /// Optional metadata in JSON format.
    #[clap(long)]
    pub(crate) metadata: Option<String>,

    /// List all registered agent types with their system prompts as JSON output.
    #[clap(long, action = clap::ArgAction::SetTrue)]
    pub(crate) json: bool,
}
