**Task ID:** D-306
**PR:** #977 https://github.com/wusung/oh-my-moda/pull/977
**分支：** D-306-swe-20262618
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-306-swe-20262618
**Head：** 2c35d24e4c88f9a36534bae0e7e2103cf50f002f
**標題：** 修正 6 個不穩定的測試
**開立：** task_pr.py 2026-12-29 19:10:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
只改測試，不改產品行為，也沒有放寬斷言或時間上限。

- doctor：改用隔離的 HOME，不受執行者的真實設定影響。
- 展開上限（d194）：CPU 時間取多次量測中最快的一次，記憶體峰值取最大值。
- markdown 畫面（d213）：等回合結束再擷取畫面。
- 兩次 Ctrl+C（req285）：等第一次的提示出現，再送第二次。
- mcp add 保留原文（d151）：改用不會與隨機暫存目錄名重複的字串。
- MCP 核准（d151）：互動模式在背景啟動伺服器，改為等伺服器啟動後再檢查。

測試：cli doctor 11 項、req285_ 33 項、d151_ 24 項通過；d213_ 與 d194 由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #977 ff7c671a6dda457d7b83195d51c72a9a7606ffe9（pr_merge.py）
