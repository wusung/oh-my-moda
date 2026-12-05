**Task ID:** SA-056
**From:** swe-1006
**To:** platform
**Assignee:** platform

## Background
SA-056 為 MCP 2.1.336 新增的 `Agent` tool schema validation 與錯誤處理強化需求。實作 `AgentTool::validate_args()` 方法，在 tool 呼叫前進行靜態檢查，回傳詳細錯誤訊息。

## Scope
- 新增 `AgentTool` 結構與 `validate_args()` 方法。
- 註冊 `AgentTool` 到 `mod.rs` 並修改 `Agent::new()` 進行註冊。
- 新增測試檔案 `agent_validation_test.rs` 並通過所有測試。

## Acceptance Criteria
- `Agent` tool 呼叫前進行參數檢查，回傳明確錯誤訊息。
- 所有測試與 clippy 通過。

## Artifact Location
- **Main Hash:** `808dee3`
- **變更摘要:**
  - 新增 `crates/oh-my-omda-agent/src/tool/agent.rs`（`AgentTool` 結構與 `validate_args()` 方法）。
  - 註冊 `AgentTool` 到 `mod.rs` 並修改 `Agent::new()` 進行註冊。
  - 新增測試檔案 `agent_validation_test.rs` 並通過所有測試。
- **測試報告:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/test-reports/SA-056.md`
- **QA 報告:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/qa/SA-056.md`

## Steps
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-056`