**Task ID:** SA-427
**PR:** #1220 https://github.com/wusung/oh-my-moda/pull/1220
**分支：** SA-427-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796
**Head：** e44c1da958404e1cc98f38d5491d024f5edde866
**標題：** SA-427: 子代理 API 錯誤回報
**開立：** task_pr.py 2027-01-02 16:48:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-427
分支: SA-427-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-swe-20263110.md

修正：PR #1220 與 main 衝突，在 worktree 執行 `git merge main`（不 rebase／force）並解衝突，僅 oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs 一處衝突：main 端呼叫本分支已刪除的 `subagent::output_scan::scan`，採 SA-427 分支的 `api_failure::ApiFailure` 錯誤回報實作。docs/notes/swe/SA-427.md 補 2027-01-02 swe-20263110 筆記（結果、根因、教訓）。未實作退回檔未註明的其他任務變更。

git log --oneline main..HEAD:
e44c1da958 SA-427: 解決 PR #1220 與 main 合併衝突（merge main，tool/agent.rs 保留 SA-427 api_failure 錯誤回報）
06ee6ce14a SA-427: 合入 main 並解決 PR #1220 合併衝突
03064da784 SA-427: 修正 a_dropped_connection_ 測試在斷線時找不到 agent 結果 block
a18f7f7395 SA-427: 修正 sa427_ 測試 CLAUDE_CODE_MAX_RETRIES=0 導致全部失敗
9343bbdf1c Merge branch 'main' into SA-427-swe-20262796
d4ac6a68a9 SA-427: 子代理被 API 錯誤中止時交回部分輸出
198fac7e3f SA-427: 子代理遇 API 錯誤時回報可讀的中止原因

驗收條件：
- oh-my-moda-cli sa427_：11 項通過，0 失敗（GitHub Actions run 53159707765；本次 run 53273974259 被平台取消，非測試失敗）
- oh-my-moda-agent --lib：1845 項通過，0 失敗（QUICK PASS，GitHub Actions run 53273978406）
