**Task ID:** D-187
**PR:** #834 https://github.com/wusung/oh-my-moda/pull/834
**分支：** D-187-swe-20262441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441
**Head：** 4dd141cb8f1d2f748ce1c489e99b9bdcd6a04efb
**標題：** [D-187] 其他行程不能從 /proc 讀到 ommd 的金鑰
**開立：** task_pr.py 2026-12-26 03:21:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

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

**第 2 次推送（處理 review 與 CI）：**
- 不再攔截 SIGTERM。原本的處理函式先安裝，使 MCP 的清理（只在預設處置時安裝）被略過：互動模式閒置時收到 SIGTERM，MCP 伺服器會殘留。已在舊版重現，修正後以同一方式確認伺服器會結束。被訊號結束時留下的登記檔由下一次啟動清掉。
- 新增測試 `sigterm_at_the_prompt_still_stops_mcp_servers`。
- 登記模組只在 Linux 編譯，修正 Windows 編譯失敗；`cargo check --target x86_64-pc-windows-gnu` 通過。
