pub mod hook;
mod http;
pub mod interrupt;

pub use hook::post_tool::{FinishedTool, OutputRewrite, PostToolOutcome, PostToolSession};
pub use hook::post_tool_batch::{FinishedToolCall, PostToolBatchInput, PostToolBatchOutcome};
pub use hook::{
    HookSource, Hooks, HookPaths, PermissionAnswer, PermissionDeniedInput, PermissionDeniedOutcome,
    PermissionRequestInput, PermissionRequestOutcome, PluginHooks, PreCompactInput,
    PreCompactOutcome, PreToolUseDecision, PreToolUseOutcome, PromptContext, create_data_dir,
    SessionEndInput, SessionStartInput, SessionStartOutcome,
    StopFailureInput, StopInput, StopOutcome, SubagentStartInput, SubagentStartOutcome,
    UserPromptExpansionInput, UserPromptInput, UserPromptOutcome, claude_tool_name,
};
pub use interrupt::{InterruptDecision, InterruptSource};
#[cfg(unix)]
pub use hook::kill_live_trees;
