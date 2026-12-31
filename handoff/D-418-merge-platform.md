**Task ID:** D-418
**PR:** #1153 https://github.com/wusung/oh-my-moda/pull/1153
**分支：** D-418-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-418-swe-20262792
**Head：** 868f4c809d541ec7a0cba2544c37d046ef6a6757
**標題：** 外掛的 install 命令不再執行，只列出提示
**開立：** task_pr.py 2027-01-01 05:59:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-418
**分支:** D-418-swe-20262792
**大量刪除：** 移除執行外掛 install 命令的程式，以及只測這個執行點的既有測試

外掛的 `SKILL.md` 只要寫 `install: <命令>`，`ommd plugin install` 與 `plugin update` 就會以使用者權限執行它，不顯示也不詢問，managed 設定也擋不住。Claude Code 沒有這個欄位。

- 不再執行這個命令，只在 stderr 列出，由使用者自行決定。命令中的控制字元會跳脫顯示。
- 本機目錄、zip、網址、git 安裝與 `plugin update` 都相同；安裝照常完成，結束碼不變。
- `--json` 的 `commandPrinted`、`commandFailed` 保留，固定為 `false`。

安裝紀錄在取得外掛期間損壞時還原舊版的測試仍保留，改由測試用的下載伺服器觸發。

Commit `07cc12b0f`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-cli `--lib`：318 項通過（run 53014352038）
- oh-my-moda-cli `d418_`：5 項通過（run 53015570618）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
