**Task ID:** D-119
**PR:** #956 https://github.com/wusung/oh-my-moda/pull/956
**分支：** D-119-swe-20262578
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578
**Head：** 2fff09834f809d4cbc59c2a6d33a4e64fa42a749
**標題：** D-119: auto mode 分類器參考最近對話與 autoMode 規則
**開立：** task_pr.py 2026-12-29 13:41:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-119
分支: D-119-swe-20262578
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-119-swe-20262578.md
PR: 更新 PR #956（lead 裁決：PR #956 完整 CI 失敗 2 項；d044 已修，d226 測試缺陷順帶修正）

git log --oneline main..HEAD:
41de5ea38 D-119: d044 規則測試改為斷言使用者與 --settings 規則達分類器，專案規則維持不外洩
2fff09834 D-119: d226 測試在迴圈停止後再執行一個會話

本次修正與原因：
- d044：測試改為斷言四個 autoMode 標記（environment/allow/soft_deny/hard_deny）全都出現於分類器請求中，專案規則維持不外洩（CI 已過）。
- d226 repeated_swaps_never_reach_another_session（不穩定測試，產品碼未改）：迴圈換連結期間，中間結束的會話也會還原連結（restore.rs 的 set_aside、symlink），可能撞上迴圈正在刪除或建立同一個檔而失敗；Registry::release 把登記留下「由之後的 ommd 再試」，第一個會話結束時只移除自己的登記，登記檔因此仍在。測試在迴圈停止前就斷言登記檔已移除。修正：在迴圈停止後再執行一個會話（echo hi），再要求登記檔不存在（見 docs/notes/swe/D-119.md 節 2026-12-29 swe-20262606）。

驗收條件：
- module_lint OK（baseline 未調高），工作樹乾淨。
- GitHub quick_test oh-my-moda-cli d044_：4 passed，run 52449469084。
- GitHub quick_test oh-my-moda-cli d119_：5 passed，run 52449811576。
- GitHub quick_test oh-my-moda-cli d226_：28 passed，run 52458009063。

**已合入：** PR #956 2dfae83b6a2a1a72537fb82bdb3e6ec67db0689b（pr_merge.py）
