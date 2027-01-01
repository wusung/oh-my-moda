**Task ID:** D-401
**PR:** #1146 https://github.com/wusung/oh-my-moda/pull/1146
**分支：** D-401-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-401-swe-20262792
**Head：** db38d2cde007ecafb0fd52a46514139ced7ea3cf
**標題：** purge 不穿過連結刪除，HOME 無效時不刪任何資料
**開立：** task_pr.py 2027-01-01 06:01:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-401
**分支:** D-401-swe-20262792

修正 `ommd purge` 刪到專案資料以外檔案的兩個缺陷（D-401、D-402）。

- D-401：`~/.claude/projects/<專案>` 是符號連結時，不再穿過它刪除目標的內容。該項列為失敗、結束碼 1，其他項目照常刪除；`--dry-run` 與確認清單會標示不會刪除。
- D-402：Linux 與 macOS 上 `HOME` 未設定、為空字串或相對路徑時，不刪除任何資料，以結束碼 1 結束。以前空字串會退回系統帳號的家目錄。

會實際刪除的測試，執行前都先確認 `HOME` 與連結目標在暫存目錄內；`HOME` 無效的案例只用 `--dry-run`。

Commit `8d6cc1d30`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-cli `d401_`：5 項通過（run 53007524054）
- oh-my-moda-cli `d402_`：1 項通過（run 53010892084）
- oh-my-moda-cli `purge`：64 項通過（run 53011424174）
- oh-my-moda-cli `sa344_`：18 項通過（run 53011947316）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
