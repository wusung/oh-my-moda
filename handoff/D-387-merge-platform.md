**Task ID:** D-387
**PR:** #1147 https://github.com/wusung/oh-my-moda/pull/1147
**分支：** D-387-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-387-swe-20262796
**Head：** 888cdf727c3d7048b01a05bde022861cd8e1bf6f
**標題：** --permission-prompts auto 不得核准關鍵路徑的刪除
**開立：** task_pr.py 2027-01-01 03:53:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-387
**分支:** D-387-swe-20262796

`--permission-prompts auto` 不再核准關鍵路徑的刪除（安全修正）。

- 以前使用 `--permission-prompts auto` 或設定 `permissions.prompts: "auto"` 時，`rm -rf <工作目錄>` 會直接執行。
- 現在關鍵刪除只能由使用者或 `--permission-prompt-tool` 核准：互動模式會詢問；`-p` 沒有核准工具時拒絕。
- `auto` 與 hook 共用同一個判定，關鍵刪除與一律詢問的操作都不能由它們核准。一般刪除照舊由 `auto` 核准。
- 目標無法判定的刪除（例如 `rm -rf "$DIR"`）不在本次範圍，行為不變。
- 測試會實際執行刪除，每個案例先確認刪除目標與 `HOME` 都在測試的暫存目錄內。

## 測試

Commit `9e0da605e`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1724 項通過（run 53005756206）
- oh-my-moda-cli `d387_`：6 項通過（run 53006769567）
- oh-my-moda-cli `d136_`：6 項通過（run 53007497181）
- oh-my-moda-cli `d135_`：10 項通過（run 53010782515）
- oh-my-moda-cli `d183_`：12 項通過（run 53011198341）
- oh-my-moda-cli `d196_`：49 項通過（run 53011594774）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
