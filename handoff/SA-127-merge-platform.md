**Task ID:** SA-127
**PR:** #1095 https://github.com/wusung/oh-my-moda/pull/1095
**分支：** SA-127-swe-20262773
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-20262773
**Head：** 6a44e2e5e43da1e20d9195eaa6ff3a5d63648676
**標題：** 啟動時警告無法載入的 hook，其他 hook 照常執行
**開立：** task_pr.py 2026-12-31 19:21:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-127
**分支:** SA-127-swe-20262773

## 改動

設定檔中寫錯的 hook 不再讓整份設定的 hook 失效（REQ-118）。

- 只移除寫錯的 hook、群組或事件，其他 hook 照常執行。
- 啟動時每個錯誤在 stderr 印一行警告，含設定檔路徑、位置（例如 `hooks.Stop.0.hooks.1.command`）與原因，不顯示設定值。
- 以絕對路徑指定的執行檔不存在或不可執行時也會警告；hook 仍會載入，執行時的處理不變。

行為變更：

- `PreToolUse` 的 hook 寫錯時，同一個檔的 `permissions` 不套用（fail-closed）。
- `command` 空白且沒有 `args` 的 hook 視為寫錯，不載入。

## 測試

Commit `6a44e2e5e`：

- oh-my-moda-cli `sa127_`：6 項通過（run 52953331557）
- oh-my-moda-cli `d201_`：9 項通過（run 52953627713）
- oh-my-moda-cli `sa311_`：11 項通過（run 52953924142）
- oh-my-moda-cli `d179_`：11 項通過（run 52954216126）
- oh-my-moda-cli `sa341_`：21 項通過（run 52954534330）
- oh-my-moda-cli `sa346_`：115 項通過（run 52954803670）
- oh-my-moda-config `--lib`：1289 項通過（run 52955168407）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1095 e51db616c9a877c34cbfd9be6b69ff4c40e39f3e（pr_merge.py）
