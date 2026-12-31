**Task ID:** D-353
**PR:** #1187 https://github.com/wusung/oh-my-moda/pull/1187
**分支：** D-353-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792
**Head：** 34815ef7241704770c9ae13aa4a921328a1d6da3
**標題：** Stop hook 警告不再重複，--bare 套用所選代理（含 D-345）
**開立：** task_pr.py 2027-01-01 06:18:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-353、D-345
**分支:** D-353-swe-20262792

兩項小修正：

- **D-353：** Stop hook 失敗的警告裡，hook 的 stderr 印了兩次，現在只印一次。
- **D-345：** `--bare` 搭配 `--agent` 時，所選代理的系統提示沒有套用。現在代理內文取代預設的身分句，工具限制照常套用。沒有 `--agent` 時行為不變。

Commit `34815ef72`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-hooks `--lib`：254 項通過（run 53044973251）
- oh-my-moda-agent `--lib`：1735 項通過（run 53045264813）
- oh-my-moda-cli `d353_`：1 項通過（run 53045656133）
- oh-my-moda-cli `d345_`：2 項通過（run 53046439145）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
