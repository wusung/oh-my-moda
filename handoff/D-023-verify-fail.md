**Task ID:** D-023
**失敗項目:**
1. interactive_model_fetch_failure_keeps_current_model
2. interactive_model_list_switch_and_use
3. agent::tests::agent_run_without_system_prompt_sends_no_system_message

**真實輸出:**
See the test output above. The failures include panics in boot1b_model.rs due to model not remaining 'moda' after a failed /model and stdout not marking current model, and an assertion failure in agent.rs where left == "system" but right == "user".

**建議修正點:**
The boot1b_model failures are pre-existing flaky tests seen in previous batches (e.g., 2223, 2238, 2316). They appear to be PTY/environmental flakiness where the interactive session does not reset properly. Suggested fixes for those:
- Increase wait timeout for model switching in the test.
- Ensure proper cleanup of session state between tests.
- Consider mocking the interactive session for deterministic behaviour.

The agent test failure indicates a regression in the agent loop logic where the system prompt is incorrectly being sent as a user message. Review the changes in D-023 to oh-my-moda-agent/src/agent.rs, lib.rs, loop_.rs, tool_render.rs, and related files. Ensure that the system prompt handling is correct.

After fixing, re-run the tests to confirm they pass, then resubmit the merge request.