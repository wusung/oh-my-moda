**Task ID:** D-155
**PR:** #654 https://github.com/wusung/oh-my-moda/pull/654
**分支：** D-155-swe-20262261
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-155-swe-20262261
**Head：** 1cbfe27afd668492dc591573fc128a79e110e702
**標題：** D-155: 子命令的確認詢問只採用詢問出現後的輸入
**開立：** task_pr.py 2026-12-23 04:09:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
子命令的確認詢問會採用詢問出現前打的字：先輸入 `y`，`ommd purge` 直接刪除資料，`ommd ultrareview` 直接信任資料夾並送出變更。改為只採用詢問出現後的輸入。同一張 PR 另含 SA-088 的兩項小修（lead 指示併入）。

- **Task ID：** D-155、SA-088
- **分支／worktree：** D-155-swe-20262261 ／ /home/ubuntu/Workspace/oh-my-moda-wt/D-155-swe-20262261
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-155-swe-20262261.md

## 改動
D-155：
- `commands/ultrareview.rs`、`commands/purge.rs`（三處）、`commands/import.rs`（兩處）、`commands/auto_mode/reset.rs`：詢問改用 D-149 的 `stdin_gate::ask_line`。`purge` 的三處共用 `prompt_yes_no`。
- `tests/d155_subcommand_typeahead.rs`：PTY 測試。HOME 與 XDG 目錄隔離，執行前斷言 HOME 在暫存目錄下。

SA-088（`commands/import.rs`、`tests/import.rs`）：
- 沒有 `~/.ommd` 目錄時，先建立再寫入設定檔；原本寫入失敗。
- 摘要由 `skipped (已存在)` 改為 `略過（已存在）`。

## 行為變更
- 詢問出現前輸入的內容不再當成答案，會被捨棄，也不會留給之後的 shell。
- 逐項詢問時，前一題多打的字不會回答下一題。
- EOF 與讀取失敗視為拒絕，結束碼與訊息同選「否」。
- stdin 不是終端時不變；接受哪些答案不變；信任檔位置與格式不變。
- `import` 摘要的文字改變，會自動建立設定目錄。

## 驗收條件
- 每個詢問：詢問前輸入 `y`、`yes` 都停在詢問，資料仍在、信任檔沒有新增、stub 收到 0 個請求；詢問後輸入 `y` 照常執行。
- 連續詢問、管線多行輸入、EOF、Ctrl+C（終端設定還原）各有測試。
- SA-088 #2b、#4b 各有測試。

## 驗證
- 修正前，新的 D-155 測試 25 失敗、1 通過；修正後 26/26，另連跑 15 輪全數通過。SA-088 的兩個測試只在修正後執行過，修正前的失敗依 qa、PM 的重現紀錄。
- 合併 main 後：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 2324 通過、0 失敗；`module_lint.py` 為 MODULE-LINT OK。

## 已知事項（未在此修）
- `ommd purge --all -i` 只對資料目錄逐項詢問，`~/.claude.json` 的專案項目不詢問就移除。這是既有行為，已在交接單回報 lead。
- D-165 也改 `purge.rs`；若衝突，以 D-165 的版本為準再套用 `ask_line`。

## Commits
```
1cbfe27af Merge branch 'main' into D-155-swe-20262261
07fceb315 SA-088: import 先建立設定目錄再寫入，摘要標示「略過（已存在）」
6ad881bdc D-155: 子命令的確認詢問只採用詢問出現後的輸入
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
