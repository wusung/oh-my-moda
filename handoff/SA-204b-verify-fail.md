**Task ID:** SA-204b
**失敗項目:**
agent::tests::agent_run_without_system_prompt_sends_no_system_message
**真實輸出:**
---- agent::tests::agent_run_without_system_prompt_sends_no_system_message stdout ----

thread 'agent::tests::agent_run_without_system_prompt_sends_no_system_message' (3317602) panicked at crates/oh-my-moda-agent/src/agent.rs:564:9:
assertion `left == right` failed
  left: String("system")
 right: "user"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

**建議修正點:**
檢查 agent.rs 中的斷言，確保在無系統提示時不發送系統訊息。此失敗為 develop 分支預先存在的問題，與本批次任務無直接關聯。