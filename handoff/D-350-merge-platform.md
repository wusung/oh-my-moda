**Task ID:** D-350
**PR:** #1188 https://github.com/wusung/oh-my-moda/pull/1188
**分支：** D-350-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788
**Head：** 0453fc36a5b1ea7df6e4244db2e5b640d0d7dade
**標題：** 輸出的讀端提早關閉時不再 panic
**開立：** task_pr.py 2027-01-01 11:57:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-350
**分支:** D-350-swe-20262788

輸出的讀端提早關閉時（例如 `ommd -p … | head -c 100`），ommd 不再 panic 並以 101 結束。

- 工作照常做完，結束碼與讀端沒有關閉時相同：成功為 0，端點錯誤仍為非 0。會話與 `Stop` hook 照常執行。
- 適用 `-p` 三種輸出格式、`--version` 與各子命令；stderr 的讀端關閉也一樣。
- 做法是新的零相依 crate `oh-my-moda-out`，以同名巨集覆蓋輸出巨集，只忽略 `BrokenPipe`，其他寫入錯誤維持原本行為。沒有改變 `SIGPIPE` 的處理方式。

Commit `0453fc36a`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-out `--lib`：1 項通過（run 53083748684）
- oh-my-moda-config `--lib`：1344 項通過（run 53083969159）
- oh-my-moda-agent `--lib`：1743 項通過（run 53084304594）
- oh-my-moda-cli `--lib`：318 項通過（run 53084642938）
- oh-my-moda-cli `d350_`：7 項通過（run 53084955188）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
