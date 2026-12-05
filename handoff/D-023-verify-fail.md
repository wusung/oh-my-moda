**Task ID:** D-023
**失敗項目:**
1. loop_::tests::fallback_sticky_within_turn_across_tool_iterations
2. loop_::tests::test_max_iterations_env_override_and_progress_summary
3. loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls
4. loop_::tests::test_no_progress_limit_env_override
5. loop_::tests::test_pre_tool_use_hook_allow_executes_tool
6. loop_::tests::test_pre_tool_use_hook_deny_blocks_tool_execution
7. loop_::tests::test_pre_tool_use_hook_stdout_deny_json_blocks_tool
8. loop_::tests::test_pre_tool_use_hook_unexpected_failure_fails_closed
9. loop_::tests::test_settings_deny_rule_blocks_tool
10. loop_::tests::test_settings_deny_rule_wins_over_auto_prompts
11. loop_::tests::test_tool_calling_flow
12. loop_::tests::test_tool_invoke_failure_continues_loop
13. loop_::tests::test_unknown_tool_continues_loop
14. tool_render::tests::format_result_block_empty

**真實輸出:**
See the test output above. The failures are panics and assertion failures in the loop and tool_render modules.

**建議修正點:**
This task (D-023) introduced changes to the agent loop and tool rendering. The failures indicate regressions in the loop logic and tool rendering output. Please review the changes in the following files (as seen in the merge output):
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs
- oh-my-moda/crates/oh-my-moda-agent/src/lib.rs
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs
- oh-my-moda/crates/oh-my-moda-agent/src/tool_render.rs
- oh-my-moda/crates/oh-my-moda-cli/src/main.rs
- oh-my-moda/crates/oh-my-moda-cli/tests/boot2_tool_loop.rs
- oh-my-moda/crates/oh-my-moda-cli/tests/d023_interactive_tool_rendering.rs
- oh-my-moda/crates/oh-my-moda-config/src/permission.rs

Fix the failing tests by ensuring the loop handles poisoned mutexes correctly, does not attempt to remove from an empty vector, and that the tool rendering format matches expectations. After fixing, re-run the tests to confirm they pass, then resubmit the merge request.