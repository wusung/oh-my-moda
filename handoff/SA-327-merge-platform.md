**Task ID:** SA-327
**PR:** #1211 https://github.com/wusung/oh-my-moda/pull/1211
**分支：** SA-327-swe-20262907
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
**Head：** 024262f2d52b26c0d011c061003d1fa379240083
**標題：** SA-327: glob 權限判定補檢查 path 參數，恢復 sort/limit 與 100 筆上限測試
**開立：** task_pr.py 2027-01-01 20:39:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-327
分支：SA-327-swe-20262907
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-swe-20262982.md
修訂（main..HEAD）：
024262f2d5 SA-327: glob 權限判定補檢查 path 參數，恢復 sort/limit 與 100 筆上限測試
b26bd7f248 SA-327: 解決 PR #1211 與 main 的合併衝突（glob.rs、tests/it/main.rs）
ccad479e58 SA-327: 修正 escape_stops_a_search PTY 測試，使用 auto 權限與 stub 請求同步
04455cbf23 SA-327: 修正 long_read 測試為輸出上限存檔摘錄情境，補 escape_stops_a_search PTY 測試
0541140793 SA-327: 修正 long_read_is_still_saved 斷言（PR 1）
cfc1e25706 SA-327: 修正 fence 測試：圍外路徑確實在圍欄外（PR 1）
06f8da719e SA-327: 中斷紀錄改為逐一呼叫（PR 1 commit 2）
310c92675b SA-327: 讀取工具移到阻塞執行緒（PR 1 commit 1）

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/tool/glob.rs：glob 權限判定端同時檢查 path 參數（deny 與 blockReads），不只看 pattern；恢復 sort/limit 非 Glob 參數回 InputValidationError、mtime 排序、100 筆上限與 notes 提示；ranked_files 獨立為 inherent impl GlobTool 方法，避免超過 100 行函式上限與 trait 成員錯誤。
- crates/oh-my-moda-agent/src/tool/read_fence.rs：補回 `use std::future::Future;`（edition 2024 需顯式匯入）。
- crates/oh-my-moda-agent/src/tool/glob/tests.rs：配合分支 trait 簽名 `invoke_filtered(args, &Arc<HiddenPaths>)`，改為 `&Arc::new(HiddenPaths::default())`，補 `use std::sync::Arc;`。
- docs/notes/swe/SA-327.md：新增 2027-01-01 swe-20262982 章節（結果、根因、教訓）。
其餘 6 個 commit 為原 PR #1211 的修正與合併衝突解決（read_fence 圍欄移至阻塞執行緒、glob path 參數、測試修正、glob.rs 與 tests/it/main.rs 衝突解決）。

驗收條件：
- glob 單元測試 6/6 通過；d392 整合測試通過；d148_rules 13/13 通過；blocking 2/2 通過。
- cargo check 無錯誤；本地 quick_test check QUICK PASS local 024262f2d；GitHub CI QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53139342507。
- fence_applies_in_the_blocking_thread、long_read_is_still_saved、interrupted_batch_keeps_finished_results、escape_stops_a_search 通過。
