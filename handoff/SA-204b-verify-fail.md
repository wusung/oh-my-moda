**Task ID:** SA-204b
**失敗項目:**
agent::tests::agent_run_without_system_prompt_sends_no_system_message (pre-existing) and boot2_tool_loop test failures (edit tool not found)
**真實輸出:**
---- agent::tests::agent_run_without_system_prompt_sends_no_system_message stdout ----

thread 'agent::tests::agent_run_without_system_prompt_sends_no_system_message' (3317602) panicked at crates/oh-my-moda-agent/src/agent.rs:564:9:
assertion `left == right` failed
  left: String("system")
 right: "user"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- boot2_tool_loop test failures (excerpt) ----
thread 'ac1_ac4_read_edit_then_final_answer' (3909792) panicked at crates/oh-my-moda-cli/tests/boot2_tool_loop.rs:185:5:
assertion `left == right` failed: edit tool must have replaced foo with bar
  left: "hello foo world"
 right: "hello bar world"

**建議修正點:**
上述失敗在 develop 分支中已存在，與 SA-204b 任務無直接關聯。SA-204b 僅修改 agent.rs 中的未使用匯入和變名，未影響 edit 工具註冊。請參考 develop 分支的預先存在問題進行修正。