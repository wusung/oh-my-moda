**Task ID:** D-422
**PR:** #1162 https://github.com/wusung/oh-my-moda/pull/1162
**分支：** D-422-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792
**Head：** d5c5c1adb84154eb32c45d2d3b730ee7e64f99d4
**標題：** 查詢 git 狀態時可立即中斷，並加上逾時
**開立：** task_pr.py 2027-01-01 03:12:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-422
**分支:** D-422-swe-20262792

送出請求前查詢 git 狀態時，不再擋住中斷。

- **修正前：** 大型 repo 或 git 回應很慢時，`-p` 收到 SIGINT、SIGTERM，或互動模式按 `Esc`，都要等 git 結束才有反應，而且沒有逾時。
- **現在：** 立刻中斷，git 與它啟動的子行程一起停止。
- 分支與工作區狀態合計超過 10 秒沒有結果時，請求照常送出，系統提示寫明 git 狀態無法取得。
- git 正常時，系統提示的內容不變。

Commit `d5c5c1adb`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1724 項通過（run 53016054742）
- oh-my-moda-cli `d422_`：4 項通過（run 53019423205）
- oh-my-moda-cli `d114_`：63 項通過（run 53020121920）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
