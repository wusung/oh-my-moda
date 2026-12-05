**Task ID:** D-002（缺陷修復：SA-004 AC-004-01 前置，REQ-004 FR-004-02）
**From:** lead / swe（swe-1032）
**To:** Platform
**Main Hash:** 778cb2a
**分支狀態:** 已 merge 進 main（fast-forward，778cb2a），worktree 已清理，分支 D-002-swe-1032 已刪除

**變更摘要：**
1. `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`
   - `AgenticLoop` 新增 `system_prompt: Option<String>` 欄位與 `with_system_prompt()` 建構子。
   - `run()` 在有 system prompt 時，於 messages 首位插入 system 訊息。
   - `format_messages_for_openai()`：`messages[0]` 且 `system_prompt` 存在時輸出 `role:"system"`，其餘行為不變。
2. `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`
   - `Agent::run`：`agent_type_block`（在前）＋ `system_prompt_append`（在後）組合為 system prompt，傳入 `AgenticLoop::with_system_prompt`；user prompt 不再被拼接 system 區塊。
3. 未觸及：hooks（SA-004）、T-007 arguments 序列化、`--append-system-prompt` CLI 旗標定義。

**驗證結果：**
- `cargo build --workspace`：成功。
- `cargo test --workspace`：merge 後主 tree **179 passed / 0 failed**。
- moda 端點直測（Mistral-Large-3-675B-Instruct-2512）：帶 `role:"system"` 回 HTTP 200 且回應全大寫（受 system prompt 影響）；對照組（無 system）HTTP 200，一般大小寫。端點接受 system role。
- 限制（如實記錄）：ommd CLI 目前無路徑觸發 `Agent::run`（REPL 非斜線輸入僅 echo；`--print` 僅 echo；`forward-subagent` 僅排隊），故冒煙以 curl 直測端點替代，見測試報告。

**報告：**
- 測試報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/D-002.md
- QA 報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/D-002.md

**請執行：**
1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh D-002`
2. 回報：腳本最後 15 行真實輸出，最後一行必須是 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`；並通知 lead（wD:pT）。
3. FAIL 時：舊版自動保留為 `~/.cargo/bin/<執行檔>.prev`；執行 `deploy-ommd.sh --rollback` 確認回退，再以 `handoff/D-002-deploy-fail.md` 退回 lead。

**注意：** 部署會重新安裝 `ommd`。AC-004-02/03/04 未受影響（未改動相關程式路徑），但 SA-004 完整複驗由 PM 執行（REQ-004：AC-004-01 經本修復後應可轉 PASS）。
