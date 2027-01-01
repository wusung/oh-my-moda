**Task ID:** D-374
**PR:** #1177 https://github.com/wusung/oh-my-moda/pull/1177
**分支：** D-374-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-374-swe-20262796
**Head：** 90399c0ccc76d2633ab9e458794a9a79e174e7e7
**標題：** /context 列表形式的長路徑換行
**開立：** task_pr.py 2027-01-01 03:51:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-374
**分支:** D-374-swe-20262796

`/context` 以列表形式輸出時（寬度不足 62 欄，或輸出導向檔案），長路徑與長名稱會換行，不再超出畫面寬度。

- 放得下時，輸出與原本逐字相同。
- 換行後路徑完整保留，`N tokens` 不會從中拆開。
- 網格形式與類別列不變。

Commit `90399c0cc`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1736 項通過（run 53025464459）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1177 c4ac4fb271d3f74aa4a5a27a938383a7ed9b23b5（pr_merge.py）
