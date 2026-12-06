**Task ID:** DEVELOP-TEST-fail-a89d5a7
**Failure:** Test agent::tests::agent_run_without_system_prompt_sends_no_system_message failed
**Details:** When running cargo test --workspace on develop (a89d5a7), the test agent::tests::agent_run_without_system_prompt_sends_no_system_message failed with assertion failure (left:1, right:2). The test output shows:
```
warning: 偵測到舊版環境變數（OMD_*/ANTHROPIC_*），已以後備方式套用；請改用 OMMD_* 新名（見 README「相容策略／棄用說明」）

thread 'agent::tests::agent_run_without_system_prompt_sends_no_system_message' (1963986) panicked at crates/oh-my-moda-agent/src/agent.rs:592:9:
assertion `left == right` failed
  left: 1
 right: 2
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
**Suggested fix:** Investigate the test failure; may be pre-existing. Since no tasks from this batch were merged (all had merge conflicts), this failure is not attributable to any new changes.
**分類：** 實作缺陷