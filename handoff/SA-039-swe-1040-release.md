**Task ID:** SA-039
**From:** swe-1040
**To:** platform
**Date:** 2026-12-04

**main hash:** 0349649ccc35dd68a9f3d8076fba149c61a0a88d（SA-039: 實作 --forward-subagent-text 功能，包含子代理執行迴圈和output轉發）

**部署結果（2026-12-04，platform 回報）:** 

**變更摘要:**
- `crates/oh-my-moda-agent/src/subagent.rs`：新增 `ForwardTarget` enum、`SubagentManager` 的 `forward_targets` 欄位、`set_forward_target` 與 `forward_text` 方法
- `crates/oh-my-moda-agent/src/agent.rs`：`Agent` 結構加入對應的 `set_forward_target` 與 `forward_text` 方法
- `crates/oh-my-moda-cli/src/main.rs`：實作 `--forward-subagent-text` 旗標的解析和處理，建立子代理執行迴圈並轉發文字輸出
- `tests/forward_subagent_test.rs`：新增測試案例驗證轉發至 stdout、檔案及另一個 subagent 的功能

**測試報告：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/SA-039.md
**QA 自審：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/SA-039.md

**部署指令:** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-039`

**部署後：** 請依部署腳本輸出回報（最後一行 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`），並一行通知 lead（wD:pT）。