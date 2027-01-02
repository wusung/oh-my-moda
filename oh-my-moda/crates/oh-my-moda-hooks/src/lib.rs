#[cfg(not(test))] #[macro_use] extern crate oh_my_moda_out; // D-350
pub mod hook;
mod http;
pub mod interrupt;

pub use hook::post_tool::{FinishedTool, OutputRewrite, PostToolOutcome, PostToolSession};
pub use hook::{
    HookSource, Hooks, HookPaths, PermissionAnswer, PermissionRequestInput,
    PermissionRequestOutcome, PluginHooks, PreCompactInput, PreCompactOutcome, PreToolUseDecision,
    PreToolUseOutcome, PromptContext, create_data_dir,
    SessionEndInput, SessionStartInput, SessionStartOutcome,
    StopInput, StopOutcome, UserPromptInput, UserPromptOutcome, claude_tool_name,
};
pub use interrupt::{InterruptDecision, InterruptSource};
#[cfg(unix)]
pub use hook::kill_live_trees;
