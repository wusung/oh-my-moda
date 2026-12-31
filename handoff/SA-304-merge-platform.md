**Task ID:** SA-304
**PR:** #1156 https://github.com/wusung/oh-my-moda/pull/1156
**分支：** SA-304-b1-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-304-b1-swe-20262788
**Head：** b098745bbb0ded3a4095f183f483126d59d4c5af
**標題：** 新增共用選單元件
**開立：** task_pr.py 2027-01-01 02:52:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-304
**分支:** SA-304-b1-swe-20262788

新增共用的選單元件（SA-304 批 B1）。還沒有接到任何命令，使用者看不到差異。

- 清單上下循環、跳過停用的項目、可捲動並標示上下還有幾項。
- 可加分頁列、數字選取、單字母熱鍵與左右調整。`Esc` 按一次關閉，`Ctrl+C` 要在 800 毫秒內按兩次。
- 外部文字的控制字元換成空白，並依顯示欄寬截斷。貼上內容中的換行不會選定項目。

Commit `b098745bb`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-ui `--lib`：125 項通過（run 53019838433）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
