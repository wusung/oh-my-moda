**Task ID:** D-187
**PR:** #834 https://github.com/wusung/oh-my-moda/pull/834
**分支：** D-187-swe-20262441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441
**Head：** 29bedf64ae008a3b3c121da13cc614ee77bd6bba
**標題：** [D-187] 其他行程不能從 /proc 讀到 ommd 的金鑰
**開立：** task_pr.py 2026-12-26 02:54:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-187

取代 #804。讓同一使用者的其他行程不能從 `/proc/<pid>/environ` 讀到 ommd 的金鑰。

## 改動

- ommd 啟動後設為 non-dumpable，子行程不繼承憑證變數。
- **副作用與處理：** 其他行程因此看不到 ommd 的 `/proc/<pid>/cwd`、`exe`。ommd 改為自己登記使用中的目錄（cwd、執行檔、進入過的 worktree），`tmp_gc.py` 與 `wt-cleanup.sh` 讀取登記，讀不到或無法解析時一律不刪。
- 登記的目錄只增不減：主 session 與子代理可能同時在不同目錄。
- 修正 `prune_stale` 會刪掉執行中行程的「無法解析」標記。

## 先前退回項目

- 只登記啟動時的 cwd：切換目錄經過 `exec_cwd::set` 時更新登記，`d187_registry_dirs.rs` 以實際 worktree 驗證。
- 執行檔未登記：已加入。以開啟檔案（fd）占用的目錄不登記，寫在 `docs/usage.md` 的已知限制。
- `wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py`、`park_wait.py`：main 已改用 `proc_guard`，讀不到的行程視為使用中，本 PR 不改。
- `sa050_restricted` 的 CI 失敗：已由 main 的 #815 修正。
- 結束時殘留登記檔：許多路徑以 `process::exit` 結束，不會執行 `Drop`，改用 `atexit` 刪除；`d187_registry_dirs.rs` 驗證正常結束後目錄是空的。
