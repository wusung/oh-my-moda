**Task ID:** D-188
**PR:** #1185 https://github.com/wusung/oh-my-moda/pull/1185
**分支：** D-188-pr2-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-188-pr2-swe-20262796
**Head：** 4e71f6bcec6e1d01ccf4e1d56a6ba3243a44ea42
**標題：** 互動模式的 Interrupt hook 在背景執行
**開立：** task_pr.py 2027-01-01 06:03:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-188
**分支:** D-188-pr2-swe-20262796

互動模式的 `Interrupt` hook 改在背景執行，不必等它結束就能送出下一句，與 Claude Code 相同（D-188 第 2 張）。

- hook 收到的 `session_id`、`cwd`、`scratchpad_dir` 是中斷當下的值，之後 `/clear` 或切換 worktree 不影響它。
- hook 還在執行時又中斷一次，兩個都會跑完。
- ommd 結束時（`/exit`、Ctrl+D、SIGTERM、SIGHUP），還在執行的 hook 會被終止；已正常結束的 hook 所留下的背景程序不受影響。`SessionEnd` hook 會先跑完。
- `-p`、`--bg` 與非互動模式不變，仍等 hook 結束。

已知限制：hook 剛啟動、尚未登記的極短時間內收到結束訊號，該 hook 會殘留；SIGKILL 不處理。

既有測試改為等 hook 寫出內容後再比對，斷言沒有放寬。

Commit `4e71f6bce`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-hooks `--lib`：254 項通過（run 53019550795）
- oh-my-moda-cli `d188_`：16 項通過（run 53020081397）
- oh-my-moda-cli `d217_`：13 項通過（run 53022098672）
- oh-my-moda-cli `d218_`：9 項通過（run 53025254805）
- oh-my-moda-cli `sa118_`：11 項通過（run 53028083302）
- oh-my-moda-cli `sa346_`：141 項通過（run 53044957877）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
