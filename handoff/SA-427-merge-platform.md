**Task ID:** SA-427
**PR:** #1220 https://github.com/wusung/oh-my-moda/pull/1220
**分支：** SA-427-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796
**Head：** 03064da7845bb16e56b1560b662cc6809e445eee
**標題：** SA-427: 子代理 API 錯誤回報
**開立：** task_pr.py 2027-01-01 23:40:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-427
分支: SA-427-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-swe-20262998.md

main..HEAD:
03064da784 SA-427: 修正 a_dropped_connection_ 測試在斷線時找不到 agent 結果 block
a18f7f7395 SA-427: 修正 sa427_ 測試 CLAUDE_CODE_MAX_RETRIES=0 導致全部失敗
9343bbdf1c Merge branch 'main' into SA-427-swe-20262796
d4ac6a68a9 SA-427: 子代理被 API 錯誤中止時交回部分輸出
198fac7e3f SA-427: 子代理遇 API 錯誤時回報可讀的中止原因

改了哪些檔與原因：
- crates/oh-my-moda-cli/tests/it/sa427_subagent_api_error.rs
  1. 將兩處 CLAUDE_CODE_MAX_RETRIES 從 "0" 改為 "1"（根因：parse_max_retries 視 "0" 為無效值，ommd 啟動即非零結束，stub 一則請求都收不到，全部 11 支 sa427_ 測試失敗）。
  2. a_dropped_connection_is_not_reported_as_an_api_error：Reply::Drop 為連線斷線（非 API 錯誤，無狀態碼），run_subagent 直接回 Err，主代理未產生含 tool_use_id="agent" 的 tool_result block，導致 agent_result helper panic。改為直接執行 ommd -p go 並檢查程式輸出（與 a_main_request_failure_is_not_reported_as_an_agent_failure 同樣方式），保留 lead 要求的兩項斷言（out.contains("error") 且 !out.contains("Agent terminated")），不放寬既有斷言。
- docs/notes/swe/SA-427.md（新增）：記錄放行根因、修法與現行行為。

驗收條件：
- oh-my-moda-cli sa427_：11 項通過，0 失敗（本地 cargo test；GitHub Actions 單一 run 曾因上述斷線測試 panic 停止，現已修正）。
- oh-my-moda-agent --lib：1727 項通過，0 失敗（QUICK PASS，GitHub Actions run 53159707765）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
