**Task ID:** SA-441
**PR:** #1178 https://github.com/wusung/oh-my-moda/pull/1178
**分支：** SA-441-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-441-swe-20262792
**Head：** 5f15a8eb71fb375dec0420824733df5224fa203a
**標題：** Bash 詢問按 Shift+Tab 可輸入附加說明
**開立：** task_pr.py 2027-01-01 03:51:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-441
**分支:** SA-441-swe-20262792

權限詢問 `Bash` 命令時，游標在 `Yes` 按 `Shift+Tab` 原本沒有反應，現在與 `Tab` 相同，可以輸入附加說明，與 Claude Code 一致。

- 檔案編輯詢問的 `Shift+Tab` 仍是切換到自動接受編輯。
- 游標在其他選項，或其他工具的詢問，按 `Shift+Tab` 仍沒有作用。

Commit `5f15a8eb7`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-ui `--lib`：119 項通過（run 53022986121）
- oh-my-moda-agent `--lib`：1733 項通過（run 53025300844）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1178 e2b6c5f474b5a31313f146ada035efa1cec928b0（pr_merge.py）
