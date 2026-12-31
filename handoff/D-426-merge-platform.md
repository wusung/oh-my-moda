**Task ID:** D-426
**PR:** #1173 https://github.com/wusung/oh-my-moda/pull/1173
**分支：** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**Head：** 9720d06b7bdc4e17c36009caa61f24a374e3003a
**標題：** 沙箱執行期間狀態目錄以目錄佔位
**開立：** task_pr.py 2027-01-01 03:31:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-426
**分支:** D-426-swe-20262792

沙箱命令執行期間，兩個狀態目錄不再被佔位成 JSON 檔。

- 以前 `~/.local/state/ommd/worktrees` 與 `~/.local/state/ommd/settings` 不存在時，沙箱會在該處放一個內容為 `{}` 的檔案，執行期間 ommd 自己無法寫入 worktree 狀態與行內設定。
- 現在改以目錄佔位。沙箱內仍然唯讀；命令結束後空目錄會刪除，有檔案則保留。
- 舊版遺留的佔位檔在下一個沙箱命令結束時清除；使用者自己的同名檔案不動。

Commit `9720d06b7`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1727 項通過（run 53019535341）
- oh-my-moda-cli `d426_`：1 項通過（run 53020346853）
- oh-my-moda-cli `sa353_`：18 項通過（run 53024194776）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
