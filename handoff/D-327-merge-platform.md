**Task ID:** D-327
**PR:** #1114 https://github.com/wusung/oh-my-moda/pull/1114
**分支：** D-327-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-327-swe-20262775
**Head：** 36293d4ab7cb53c1ca35e1ecf5abe93acf3c3b4b
**標題：** 修正 sa347_compact_interactive 誤中暫存目錄名的不穩定測試
**開立：** task_pr.py 2026-12-31 22:43:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-327
**分支:** D-327-swe-20262775

修正會讓無關 PR 失敗的不穩定測試。只改測試，產品行為不變。

- 根因：測試在整段終端輸出中找 `A1`、`A2`，畫面上的隨機暫存目錄名剛好含這兩個字元時，等待提早結束，取到錯的請求。
- 模擬回覆改為 `REPLY-<n>`；`-` 不會出現在暫存目錄名。
- 比對摘要前先等到第 3 個請求；失敗訊息帶出請求數與最後一個請求。
- 限制：CI 紀錄沒有畫面內容，無法證明過去四次失敗都屬此因。

## 測試

Commit `36293d4ab`：

- oh-my-moda-cli `sa347_`：97 項通過（run 52983073295）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1114 650766dd5b71cd12df437449f45e451f4c10f713（pr_merge.py）
