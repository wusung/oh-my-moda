**Task ID:** OMMD-UTF8-ERROR
**PR:** #401 https://github.com/wusung/oh-my-moda/pull/401
**分支：** OMMD-UTF8-ERROR-swe-20261850
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261850
**Head：** 3064f9d0d3f01059c0c90795d81a4807dddc176e
**標題：** OMMD-UTF8-ERROR: Grep UTF-8 stream error
**開立：** task_pr.py 2026-12-19 22:17:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** OMMD-UTF8-ERROR
**分支:** OMMD-UTF8-ERROR-swe-20261850
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261850/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-swe-20261850.md（lead→swe-20261850）；相關 /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-pm.md（coordinator→PM，backlog 已登錄 line 330 Pending/High）
**git log --oneline main..HEAD:**
3064f9d0d FIX-OMMD-UTF8-ERROR: ommd Grep 工具遇二進位與無效 UTF-8 檔案不再中止整次查詢

**改了哪些檔與原因：**
- `crates/oh-my-moda-agent/src/tool/grep.rs`：改用 `fs::read()` 讀位元組並以 `str::from_utf8()` 驗證，二進位／不可讀檔案靜默略過，避免 `fs::read_to_string()` 對無效 UTF-8 串流拋出 "stream did not contain valid UTF-8" 導致 Grep(SA-207) 整次失敗；`walkdir` 讀取錯誤亦略過並繼續下一個檔；不存在路徑仍回錯。
- `crates/oh-my-moda-agent/src/tool/grep/tests.rs`（新增）：5 單元測試（文字檔多行比對、二進位檔略過不出錯、目錄遞迴略過二進位檔、不存在路徑回錯、`Ultrareview {` 大括號 pattern 仍可比對）。

依 AGENTS.md 模組化規則：測試放對應 `tests.rs` 子模組，不動既有實作檔（除修復必須）；`search_file` 為自由函式（≤100 行），grep.rs ≤800 行，無 inline tests，module_lint PASS。

**驗收條件：**
- `cargo check --workspace --tests`：PASS（僅既有警告，無錯誤）。
- `cargo test --workspace --no-fail-fast`：所有目標 PASS，唯 `oh-my-moda-cli::commands::plugin::install::tests::install_command_exit_one_sets_command_failed` 在全量並行執行時 FAILED，單獨執行 PASS；為預先存在的順序相關/環境 flaky，與本 Grep UTF-8 修改（oh-my-moda-agent crate）無關，不阻塞。
- Grep 對無效 UTF-8 輸入不再回傳 "stream did not contain valid UTF-8" 錯誤（已以新增測試驗證）。

純文件：否；大量刪除：否。

**已合入：** PR #401 481b607210bf587e02303645bc2264b0f800c683（pr_merge.py）
