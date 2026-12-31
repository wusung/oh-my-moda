**Task ID:** D-443
**PR:** #1186 https://github.com/wusung/oh-my-moda/pull/1186
**分支：** D-443-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-443-swe-20262788
**Head：** c1490ec5e6e4df87f469d70bfa2faa7587801c0e
**標題：** 游標在 No 時 Shift+Tab 不再核准
**開立：** task_pr.py 2027-01-01 06:06:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-443
**分支:** D-443-swe-20262788

權限詢問的游標停在 `No` 時，按 `Shift+Tab` 不再核准，也不切換模式（D-443 第 1 張 PR）。

- 以前編輯詢問只看按鍵、不看游標：游標已移到 `No`，按 `Shift+Tab` 仍會寫入檔案並切到 accept edits。
- 現在每一種詢問都登記拒絕項，游標在該項時 `Shift+Tab` 不選定任何項目；輸入說明文字時按下也一樣。
- 游標在其他位置時行為不變。
- 這一點刻意比 Claude Code 嚴格（PM 定案，REQ-407）。`Bash` 與 MCP 詢問在 `No` 上按 `Shift+Tab` 開啟附加說明，另開第 2 張 PR。

Commit `c1490ec5e`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-ui `--lib`：117 項通過（run 53028360124）
- oh-my-moda-agent `--lib`：1736 項通過（run 53044912389）
- oh-my-moda-cli `d443_`：1 項通過（run 53045329071）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
