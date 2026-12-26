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

### 結

commit hash：`b5397ed47`（HEAD，訊息含 SA-035；另一 SA-035 commit `3cb896b71` 為程式碼實作，此 commit 為交接單回覆紀錄，兩者同屬本任務）
PR 編號：#882（https://github.com/wusung/oh-my-moda/pull/882；head 已重推至 b5397ed47）

測試真實輸出：
- `cargo check -p oh-my-moda-config --tests`：Finished，僅預先存在警告，無錯誤。
- `cargo test -p oh-my-moda-cli --lib`：218 passed，0 failed（含新增 `tests::agent_flags_parse`）；bin 單元測試 1 passed（`agent_flags_parse`）。
- `cargo test -p oh-my-moda-cli --test sa035_agent`：3 passed，0 failed（`agent_type_default_when_no_flags`、`agent_type_demo_with_valid_agents_json`、`invalid_agents_json_reports_error_and_exits`）。
- `cargo test -p oh-my-moda-cli --test agents`（迴歸）：8 passed，0 failed。
- `cargo test -p oh-my-moda-agent --lib subagent`：所有子測試 passed，0 failed。
- `cargo check --workspace --tests`：Finished，無錯誤。
- `cargo test --workspace --no-fail-fast`：受本任務變更影響的 crate（oh-my-moda-cli、oh-my-moda-agent）全部通過；oh-my-moda-model 的兩個網路/TLS 測試（`ac24_tls_certificate_failure_is_not_retried`、`model_lists_do_not_follow_cross_host_redirect`）在 clean main 上亦同樣失敗，為預先存在的環境問題，與本任務無關。
- `module_lint`：MODULE-LINT OK 1100（`default.rs::run` 行數已回收至基準，未新增違規）。

驗收條件皆符合：
1. `ommd --agent demo --agents '{"demo":{"name":"demo","description":"Demo agent","prompt":"You are a demo.","tools":[],"default_isolation":"none"}}' --print "test"` → 顯示 `Agent type: demo`，不因解析錯誤退出。
2. `--agents` 錯誤 JSON → stderr 回報 `Error loading agent definitions: ...`，非零退出。
3. 未提供 `--agent`/`--agents` → 顯示 `Agent type: default`。

代碼修改：`crates/oh-my-moda-cli/src/main.rs`、`crates/oh-my-moda-cli/src/setup/agent_types.rs`（新）、`crates/oh-my-moda-cli/src/setup.rs`、`crates/oh-my-moda-cli/src/commands/default.rs`、`crates/oh-my-moda-agent/src/subagent.rs`、`crates/oh-my-moda-cli/src/tests.rs`、`crates/oh-my-moda-cli/tests/sa035_agent.rs`（新）。

