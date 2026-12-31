**Task ID:** SA-116
**PR:** #1108 https://github.com/wusung/oh-my-moda/pull/1108
**分支：** SA-116-swe-20262790
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-20262790
**Head：** 6deb40e6013d20f2939c26f40312c4b855905d71
**標題：** 回應進行中立即顯示 /status
**開立：** task_pr.py 2026-12-31 23:15:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-116
**分支:** SA-116-swe-20262790

模型回應進行中輸入 `/status` 會立即顯示，不排隊、不中斷回合（REQ-097 FR-097-03）。

- 回合開始時先取好資料，顯示時不等待回合使用的鎖。
- 只在固定底部區使用中的回合適用；逐行輸出模式與 `/compact` 等待期間維持排隊。
- `Version` 列與 `ommd --version` 相同（含 ` (oh my jet)`）；沒有設定模型時 `Model` 列顯示 `not set`。
- 閒置時的其他輸出不變。

## 測試

Commit `6deb40e60`：

- oh-my-moda-cli `--lib`：319 項通過（run 52986698213）
- oh-my-moda-cli `sa116_`：13 項通過（run 52987020715）
- oh-my-moda-cli `d198_`：26 項通過（run 52987518381）
- oh-my-moda-cli `d236_`：8 項通過（run 52987879738）
- oh-my-moda-cli `d185_`：2 項通過（run 52988244510）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 2026-12-31：要補上驗收發現的 Version、Model 兩個欄位修正再合併；補完由 lead 解除。
