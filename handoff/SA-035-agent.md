**Task ID:** SA-035
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 Agent 指定 (--agent) 與自訂 Agent 定義 (--agents) 功能需求，已在 `ommd` CLI 中加入對應參數解析與占位回應，提供 agent 類別切換與 JSON 定義載入機制。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 新增 `--agent`、`--agents` 參數的解析與占位處理，並在 `run` 之前根據設定建立相應的 AgentType。
**Acceptance Criteria:**
- 執行 `ommd --agent demo --agents '{"demo":{"name":"demo","description":"Demo agent","prompt":"You are a demo.","tools":[],"default_isolation":"none"}}' --print "test"` 時，程式顯示 `Agent type: demo` 並進入 REPL（占位），不因解析錯誤退出。
- 提供錯誤 JSON 時，程式回報 `Error loading agent definitions: ...` 並退出。
- 未提供 `--agent` 或 `--agents` 時，程式顯示 `Agent type: default`。
**Artifact Location:**
- 代碼修改：`crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-035-agent.md`
**Notes:** 待後續實作完整 agent 類別行為與工具註冊。
