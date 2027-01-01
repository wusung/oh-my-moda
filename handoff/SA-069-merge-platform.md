**Task ID:** SA-069
**PR:** #1213 https://github.com/wusung/oh-my-moda/pull/1213
**分支：** SA-069-swe-20262901
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
**Head：** 2daf271bc805189b49134cc3b8ca4645f9dd6872
**標題：** purge 查無資料時結束碼為 1
**開立：** task_pr.py 2027-01-01 15:02:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-069
Branch: SA-069-swe-20262901
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
交接單: /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901/handoff/SA-069-lead.md

## 改了哪些檔與原因（SA-069 相關）

- `oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`：移除 3 行 DEBUG_RUN eprintln! 除錯輸出；run_purge_path 查無 project data 時以結束碼 1 結束，訊息 "No ommd project data found for <path> under <home>/.claude." 印在 stderr、stdout 為空。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/sa069_purge_no_data.rs`（新）：6 個查無資料 → exit 1 測試（不存在路徑 / 存在但無資料 ×3 旗標 / 刪除目錄後條件在 / 會話無 cwd / 會話有 cwd / 執行中背景工作保留 exit 0）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/sa089_purge_sessions.rs`：--all 第三次 -y 維持 exit 0，僅單一路徑查無資料改 code(1)。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/purge.rs`：既有 purge 斷言改為 code(1)＋完整訊息。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：依字母序登記 sa069_purge_no_data 模組。
- `oh-my-moda/tests/acceptance/SA-089.sh`：ac5 斷言改為 "No ommd project data found"。
- `oh-my-moda/docs/usage.md`：purge 小節增寫查無資料以結束碼 1 結束，標「v0.12.0 起，尚未出版」。
- `docs/notes/swe/SA-069.md`：執行筆記（AGENTS.md REFAC-docs 規則：不得在內層 docs/notes 新增檔案）。
- `handoff/SA-069-lead.md`：## Reply 寫入完成回報、commit、測試結果。

## 驗收條件（REQ-069 AC-069-05、FR-069-06、AC-069-19）

- `ommd purge <path>` 查無 project data → 結束碼 1，stderr 印完整訊息，stdout 為空，檔案不變。
- `--all` 全無資料維持結束碼 0。
- 有執行中背景工作時維持現行行為（exit 0）。

## 驗證結果（GitHub quick_test，非本機 cargo）

- `quick_test test oh-my-moda-cli sa069_`: QUICK PASS，6 passed，0 failed
  https://github.com/wusung/oh-my-moda/actions/runs/53103105442
- `quick_test test oh-my-moda-cli purge`: QUICK PASS，65 passed，0 failed
  https://github.com/wusung/oh-my-moda/actions/runs/53103671552
- `module_lint.py`: OK 1680 檔

## 未執行（由 lead 腳本處理）

- task PR 合併、worktree 移除（本腳本僅開 PR，不合併、不直接執行 gh）。
