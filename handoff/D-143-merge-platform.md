**Task ID:** D-143
**PR:** #1077 https://github.com/wusung/oh-my-moda/pull/1077
**分支：** D-143-swe-20262750
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-20262750
**Head：** 6afb69795896232e73be4c972c348ad8f5e47142
**標題：** ommd update 被中斷時清理自己的暫存檔
**開立：** task_pr.py 2026-12-31 14:25:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-143
**分支:** D-143-swe-20262750

## 問題

`ommd update` 下載中按 Ctrl+C 或被強制結束時，會在執行檔旁留下 `.ommd-update-<pid>.new.tmp`（最多約 28 MB），之後的更新也不會清掉。

## 改動

- 下載中收到 SIGINT：刪除自己的暫存檔，以結束碼 2 結束。處理器只呼叫 `unlink` 與 `_exit`。
- 更新開始時：刪除同目錄中 `.ommd-update-<pid>.new.tmp` 且該 PID 已不存在的檔案。
  - Linux 與 macOS 以 `kill(pid, 0)` 回傳 `ESRCH` 判定不存在；其他結果（含無權限、PID 無效）一律保留檔案。
  - Windows 沒有加入檢查方式，因此不清理殘留檔。
  - 讀不到目錄或刪不掉時略過，更新照常進行。
- 不處理 `.prev.tmp`（備份現行檔的暫存檔）。

## 審查後的修正

第一版只看 `/proc/<pid>`，在 macOS 與 Windows 會把執行中的另一個更新當成已結束而刪掉它的暫存檔；清理失敗也會中止更新。兩者都已修正。並行測試改為等第一個更新的暫存檔出現後才啟動第二個，確保第二個的清理真的看得到它。

## 測試

Commit `6afb69795`：

- oh-my-moda-cli `d143_`：3 項通過（run 52914870981）
- oh-my-moda-cli `update`：48 項通過（run 52915155897）
- oh-my-moda-cli `--lib`：308 項通過（run 52915417027）

`replace/tests.rs` 的單元測試（含新增的「別的行程執行中保留、結束後清除」「無法確定的 PID 保留」「讀不到目錄不中止」）屬於執行檔內的測試，快速測試跑不到，由本 PR 的完整 CI 執行。macOS 與 Windows 沒有實機測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1077 780b4388850b4b3deddc4ba1a068614ab0f61e52（pr_merge.py）
