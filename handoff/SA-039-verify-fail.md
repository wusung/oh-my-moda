**Task ID:** SA-039
**Failure:** Test agent::tests::agent_run_without_system_prompt_sends_no_system_message failed
**Details:** When running tests on develop after merging batch-20261206-1849, the test agent::tests::agent_run_without_system_prompt_sends_no_system_message failed. Expected 0 system messages but got 1.
**Test output:** assertion `left == right` failed, left: 1, right: 2
**Suggested fix:** Review changes in oh-my-moda/crates/oh-my-moda-agent/src/agent.rs from SA-039-swe-1094 branch, particularly around line 599 where system message counting logic may be incorrect.
**分類：** 實作缺陷