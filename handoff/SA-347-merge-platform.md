**Task ID:** SA-347
**PR:** #990 https://github.com/wusung/oh-my-moda/pull/990
**分支：** SA-347-swe-20262633
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262633
**Head：** b7539dab1275c24fe345a14df3c6bbf01f4a6d42
**標題：** Ctrl+O 查看壓縮摘要全文
**開立：** task_pr.py 2026-12-30 00:38:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
壓縮對話之後，使用者可以查看摘要全文（SA-347 批次 4b，REQ-310）。

- 壓縮完成時顯示 `Compacted (ctrl+o to see full summary)`。
- 在閒置的輸入列按 Ctrl+O，對話區印出 `Compact summary` 與最近一次的摘要全文。
- 摘要中的終端控制字元會先移除。
- 使用說明已更新。

測試（GitHub Actions）：cli `sa347_` 65、`d316_` 10、`sa210_` 26、`d217_` 13、`req285_` 33、`sa100_` 5，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #990 6ecf7daf571fd1a50bd068becb6e2da066e2eddb（pr_merge.py）
