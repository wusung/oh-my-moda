**Task ID:** D-150
**PR:** #1148 https://github.com/wusung/oh-my-moda/pull/1148
**分支：** D-150-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775
**Head：** 23c8ff485e2fbd10ce599b7d7934307826dce368
**標題：** 驗證測試行程被強制終止後不留下 ommd
**開立：** task_pr.py 2027-01-01 02:18:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-150
**分支:** D-150-swe-20262775

D-150 修正了測試結束後留下 `ommd` 的問題，但「測試行程被強制終止」一直沒有自動驗證。這張 PR 只加測試，之後每次 CI 都會檢查。

- 測試行程被 SIGKILL、正常返回或 panic 後，它啟動的兩個互動模式 `ommd` 都要結束。
- 對照：主控端沒有設定 `FD_CLOEXEC` 時，`ommd` 仍會留著，證明測試能抓到原本的問題。
- 只終止測試自己記下的行程，並比對 pid 與啟動時間。

Commit `23c8ff485`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-cli `d150_`：4 項通過（run 53014302368）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
