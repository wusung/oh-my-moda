**Task ID:** D-023
**失敗項目:**
agent::tests::agent_run_without_system_prompt_sends_no_system_message

**真實輸出:**
---- agent::tests::agent_run_without_system_prompt_sends_no_system_message stdout ----
thread 'agent::tests::agent_run_without_system_prompt_sends_no_system_message' (663298) panicked at crates/oh-my-moda-agent/src/agent.rs:587:9:
assertion `left == right` failed
  left: String("system")
   right: "user"

**建議修正點:**
更新測試以預期在沒有其他系統提示設置且有工具註冊時，系統訊息會包含可用工具資訊。具體來說，測試應斷言第一條訊息是系統訊息（包含 "Available tools:"），第二條訊息是使用者訊息 "Hello"。