pub mod agent;
pub mod auth;
pub mod cli_session_store;
pub mod claude_md;
pub mod code_review;
pub mod core_system_prompt;
pub mod device_code_flow;
pub mod environment_injection;
pub mod history;
pub mod loop_;
pub mod plan_mode;
pub mod classifier;
mod loop_forward;
mod loop_helpers;
pub mod plugin;
pub mod scratchpad;
pub mod skills;
pub mod tool;
pub mod subagent;
pub mod slash_commands;
pub mod session;
pub mod tool_usage_policy;
mod tool_render;

pub use agent::Agent;
pub use loop_::AgenticLoop;
pub use plugin::LoadedPluginSet;
pub use tool::Tool; // Fix for INTEGRATE-a41b55d: ensure crates have changes
pub use tool_render::bullet_glyph;
