//! 本 crate 的整合測試只編成這一個執行檔。會改變環境變數、目前目錄或全域狀態的測試用 `isolated!()`。
//! 每個 mod 宣告對應 tests/it/ 下的一個測試檔，依字母序排列。

mod bash_shell_test;
mod builtin_tools_test;
mod code_review_command_test;
mod code_review_common;
mod code_review_gh_test;
mod code_review_review_md_test;
mod copy_command_test;
mod d048_empty_response_test;
mod d050_subagent_types;
mod d051_bash_timeout_kills_tree;
mod d063_session_binding;
mod d065_missing_tool_message;
mod d089_thinking_history;
mod d095_streaming_worktree;
mod d102_plugin_slash_command_test;
mod d106_fallback_retry;
mod d109_fr168_28_preserve;
mod d131_plugin_layout;
mod d131_plugin_skill_command;
mod d164_scratchpad_scope;
mod d198_messages_in_one_turn;
mod d199_mid_turn_messages;
mod d217_interrupted_wire;
mod d225_without_bash;
mod d249_discard_needs_approval;
mod d292_subagent_mcp_test;
mod d293_agent_depth_limit;
mod forward_subagent_test;
#[path = "../../../oh-my-moda-config/tests/it/isolated.rs"]
mod isolated;
mod mcp_events_sink_test;
mod mcp_session_test;
mod memory_tool_test;
mod plugin_url_test;
mod sa203_redo_plan_toggle;
mod sa313_read_paging;
mod session_manager;
mod skills_test;
mod subagent_tool_exec_test;
mod subagent_tools_test;
mod test_plan_mode;
mod tool;
mod tool_result_is_error_structured_test;
mod tool_result_is_error_test;
mod ultrareview_test;
