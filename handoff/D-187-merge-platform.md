**Task ID:** D-187
**PR:** #834 https://github.com/wusung/oh-my-moda/pull/834
**分支：** D-187-swe-20262441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441
**Head：** 4ece45efe1be7312e5995d2a2ab072d908e2da97
**標題：** [D-187] [D-187] [D-187] 其他行程不能從 /proc 讀到 ommd 的金鑰
**開立：** task_pr.py 2026-12-26 08:20:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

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
- `wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py`、`park_wait.py`：本 PR 已改讀登記，見「第 3 次推送」。
- `sa050_restricted` 的 CI 失敗：已由 main 的 #815 修正。
- 結束時殘留登記檔：許多路徑以 `process::exit` 結束，不會執行 `Drop`，改用 `atexit` 刪除；`d187_registry_dirs.rs` 驗證正常結束後目錄是空的。

**第 2 次推送（處理 review 與 CI）：**
- 不再攔截 SIGTERM。原本的處理函式先安裝，使 MCP 的清理（只在預設處置時安裝）被略過：互動模式閒置時收到 SIGTERM，MCP 伺服器會殘留。已在舊版重現，修正後以同一方式確認伺服器會結束。被訊號結束時留下的登記檔由下一次啟動清掉。
- 新增測試 `sigterm_at_the_prompt_still_stops_mcp_servers`。
- 登記模組只在 Linux 編譯，修正 Windows 編譯失敗；`cargo check --target x86_64-pc-windows-gnu` 通過。

**第 3 次推送（PM 2026-12-26 釐清的 6 點）：**
- (1)(3) 登記接進共用的 `proc_guard.py`，因此 `wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py`、`park_wait.py` 都改依登記判斷。`park_wait.py` 會因本 PR 失效（同樣靠 `environ`），所以一併納入並加測試。
- (2) 失敗關閉：部署版 ommd 沒有登記、登記讀不到，或行程仍在而登記格式錯誤 → 一律不刪，`UNKNOWN` 行印出原因。
  - 例外一：`target/<profile>/ommd` 開發版沒有登記時，只保護命令列看得出的 worktree。`cargo test` 以隔離的 HOME 啟動它，幾乎隨時都有，全部擋下會讓清理停擺。
  - 例外二：行程已不存在的壞登記檔略過。這台機器有 6 個開發期間留下的舊格式檔，照原規則合併後所有清理會立刻停擺。
- 磁碟壓力下的「孤兒 ommd」例外：有登記者，只有執行檔是該 worktree 自己編出的才忽略；在其中工作的部署版背景 ommd 受保護。
- (4) `/proc` 使用者清單：
  - 讀 cwd／exe／environ 判斷使用中：`tmp_gc.py`、`wt-cleanup.sh`、`wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py`、`park_wait.py`、`proc_guard.py` → 都已改讀登記。
  - 不受影響：`pump.sh`（只看 cargo／rustc 的 cwd）、`swe_close.py`（只看 Claude Code 的 shell）、`cargo-limit.sh` 與 `push-remote.sh`（鎖檔的 fd）、`qa_busy.py`（stat）、`regress_ctl.py`（cmdline）、`mem_gate.py`（meminfo）、`swe-ommd-start.sh`（uuid）、`identity.rs`（以 stat 的啟動時間判斷；讀 `exe` 的退路只用於沒有 `pid_start` 的舊紀錄，那些行程屬於仍讀得到的舊版 ommd，已寫在檔頭）。
- (5) 測試用假登記與假 `/proc`，五支腳本各有案例。另以真正的 ommd 執行檔實測：執行中只保護所在目錄；移除登記後全部不刪；行程結束後不再保護。
- (6) fd 的已知限制不變。

**第 4 次推送（背景 daemon 沒有登記）：**
- `--background` 以 `daemonize` 分岔後，由存活的 daemon 重新登記自己的 pid，結束時刪除自己的登記。這是目前唯一會換 pid 而繼續執行的地方；worker 重新 `exec`，會自己登記。
- 新增 `the_supervisor_registers_its_working_directory`：執行中有 daemon pid 的登記且內含工作目錄，結束後登記目錄為空。未修正時此測試失敗。

## 合併 main（2026-12-26）

- 與 D-256 在 `main.rs` 的啟動順序衝突：先判斷是否以 `rm` 執行（會換成真正的 `rm`，不返回），再隱藏行程並登記，避免留下殘檔。
- `d256_targets.rs` 的 `ac02_everything_in_home`：登記檔使家目錄多了 `.local`，「全部隱藏項目」的案例因此補上 `.local`，並新增沒有列出 `.local` 時不攔截的案例。攔截的判斷沒有改動。
- 完整 workspace 測試有 2 項失敗：上述案例（已修正，重跑通過）；`consecutive_inputs_each_get_their_whole_reply` 在完整測試中失敗 1 次，單獨重跑 4 次都通過，根因未查。

**已合入：** PR #834 393ce77971d1bc889f9b20e34eec7f002bf27277（pr_merge.py）
