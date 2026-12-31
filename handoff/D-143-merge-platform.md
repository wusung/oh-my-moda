**Task ID:** D-143
**PR:** #1077 https://github.com/wusung/oh-my-moda/pull/1077
**分支：** D-143-swe-20262750
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-20262750
**Head：** 8d66f471e17cb449c0866d8ec43b981d3069f0e4
**標題：** ommd update 被中斷時清理自己的暫存檔
**開立：** task_pr.py 2026-12-31 14:02:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-143
**分支:** D-143-swe-20262750
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-20262750
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-143-swe-20262750.md

`git log --oneline main..HEAD`:
8d66f471e D-143: ommd update 被中斷時清理自己的暫存檔

改了哪些檔與原因：
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/update/replace.rs`：加入 SIGINT 處理器（下載中 Ctrl+C 刪除自己的 `.ommd-update-<pid>.new.tmp` 並以非零 2 結束）、`CURRENT_TEMP` 註冊/解除、透過 `/proc/<pid>` 檢查 PID 是否仍在執行、`clear_stale_temps` 清除 PID 已不存在的舊暫存檔（不動非本格式檔案與仍在執行的另一個更新）。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/update.rs`：`run()` 安裝 SIGINT 處理器；`apply_update()` 先執行 `clear_stale_temps`，下載期間註冊 `CURRENT_TEMP`，替換成功後解除。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/update/replace/tests.rs`：新增 4 個 `clear_stale_temps` 單元測試（清除 dead PID、保留 own PID、保留 `.prev.tmp`/其他檔、忽略 malformed 名）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d143_update_cleanup.rs`：新增 3 個整合測試（SIGINT 後無暫存檔；SIGKILL 後下次更新清掉；並行更新互不刪暫存檔），已註冊於 `tests/it/main.rs`。
- `docs/notes/swe/D-143.md`：做法與測試結果。

驗收條件（逐項皆有測試證明）：
- 下載中送 SIGINT 後沒有暫存檔；子行程非零結束；舊檔仍可執行。（sigint_during_download_removes_temp_file）
- 送 SIGKILL 後下一次更新會清掉殘留的暫存檔。（sigkill_then_next_update_cleans_temp）
- 另一個更新執行中時不刪它的暫存檔。（concurrent_updates_dont_delete_each_other_temp）
- 三種情況舊檔都可執行。（三個整合測試皆斷言）

測試結果：
```
cargo test -p oh-my-moda-cli --test it d143_update_cleanup
test d143_update_cleanup::sigint_during_download_removes_temp_file ... ok
test d143_update_cleanup::concurrent_updates_dont_delete_each_other_temp ... ok
test d143_update_cleanup::sigkill_then_next_update_cleans_temp ... ok
test result: ok. 3 passed; 0 failed
cargo test -p oh-my-moda-cli --lib
test result: ok. 308 passed; 0 failed
```
`module_lint.py`：`MODULE-LINT OK 1588`，無新違規，baseline 未調高。

PR 內不含 handoff/；不改 backlog／changelog；不合併 PR。
TASKPR OPEN

**暫緩合併：** `pid_alive` 在 macOS 與 Windows 永遠回傳「不存在」，會刪掉另一個執行中更新的暫存檔，違反驗收「另一個更新執行中時不刪它的暫存檔」；清理失敗也會讓更新中止。lead 提供修正檔，套用並測試通過後由 lead 刪除本行。
