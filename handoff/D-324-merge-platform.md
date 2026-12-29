**Task ID:** D-324
**PR:** #1009 https://github.com/wusung/oh-my-moda/pull/1009
**分支：** D-324-swe-20262659
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-324-swe-20262659
**Head：** a29807ed2b83b63bb1260409a42cb9b436b9dabf
**標題：** 用量逐次請求計算，端點沒有回報時才估算
**開立：** task_pr.py 2026-12-30 04:32:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-324（一併處理 D-279 剩餘部分）
分支：D-324-swe-20262659
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-324-swe-20262659
交接單路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/D-324-swe-20262659.md

git log --oneline main..HEAD：
a29807ed2 D-324 D-279: 用量逐次請求計算，端點沒有回報時才估算

改了哪些檔與原因：
- docs/usage.md、docs/notes/swe/D-324.md：用量說明與 swe 筆記更新
- DEPLOYMENTS.md、handoff/*.md：移除／歸檔已完成的 platform 與 review 紀錄（純文件）
- crates/oh-my-moda-agent/src/request_cost.rs（+tests.rs）：用量逐次請求計算，端點未回報 token 時才估算；history_requests 逐次判斷
- crates/oh-my-moda-cli/src/commands/usage.rs、usage/breakdown.rs（+tests.rs、acceptance.rs）：/usage 與 breakdown 總量含快取讀寫，各資源 share 最多 100%
- crates/oh-my-moda-cli/src/statusline/payload.rs（+tests.rs）：狀態列 API 耗時仍用耗時紀錄
- crates/oh-my-moda-config/src/price_table.rs：價格表微調
- 其餘（D-176、SA-332、client_timeouts、model、ui 等來源檔與測試）：隨 D-279 剩餘部分一併套用的相關修正與測試

驗收條件：quick_test.py test 於 GitHub 依序跑 11 組測試，最後一行 D324-TESTS ALL PASS；本機 cargo check 與 cargo test 於 commit 前已通過；不合併、不直接執行 gh。

**大量刪除：** crates/ 淨刪 387 行，主要是重寫用量與 breakdown 邏輯，移除舊估算與重複計算程式碼（request_cost、usage、breakdown、payload 等）。
