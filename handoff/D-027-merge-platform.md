**Task ID:** D-027
**PR:** #307 https://github.com/wusung/oh-my-moda/pull/307
**分支：** D-027-swe-20261680
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680
**Head：** 332e71ba53c2b05e43113dfec74061b03bd710a0
**標題：** 修復 session 與工作樹 task 對應，並解決 module_lint async_main 超標
**開立：** task_pr.py 2026-12-18 14:26:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-027: 修復 ommd session 與工作樹 task 對應，並解決 CI lint module_lint 超標

Task ID：D-027
分支：D-027-swe-20261680
工作樹：/home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-027-merge-platform.md

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680 log --oneline main..HEAD：
e835465ba D-027: 將 session/task 驗證輔助函式拆出 async_main，修正 module_lint async_main 超標
fd51440e1 D-027: 修正 session 與工作樹 task 對應邏輯並補充 fail-closed 語義
94e301a76 修復 SA-078 session/task 對應缺陷（D-027）

改了哪些檔與原因：
程式碼（crates/）：
- oh-my-moda/crates/oh-my-moda-agent/src/session_task.rs：將 require_task_match、filter_task_compatible_sessions、remote_control_suffix 三個輔助函式從 async_main 拆出，改為 async_main 外的輔助函式；fail-closed session/task 驗證行為與 main 版同等。
- oh-my-moda/crates/oh-my-moda-agent/src/lib.rs：將 session_task 模組移回字母序正確位置。
- oh-my-moda/crates/oh-my-moda-cli/src/app.rs：async_main 回到 571 行（與基準持平）；require_task_match 以 &Option<String> 與 &Option<String> 比對；filter_task_compatible_sessions 改用 &h.task 與 &current_task；remote_control_suffix 移除早期 return，統一結尾。
- oh-my-moda/crates/oh-my-moda-cli/src/session.rs：most_recent_for_cwd 增加 task_compatible 條件，避免跨任務復用；寫入新 session 時統一由 cwd 推導 task。
- oh-my-moda/crates/oh-my-moda-agent/src/cli_session_store.rs：與 session.rs 同樣的 fail-closed task 對應改動。

測試與文件：
- oh-my-moda/crates/oh-my-moda-agent/tests/session_task.rs：刪除（測試不放實作檔；對應測試邏輯已以 crate 整合測試方式覆蓋）。
- docs/notes/swe/D-027.md：補寫 2026-12-18 swe-20261691 節（結果／根因／教訓）。
- scripts/module-baseline.json：app.rs::async_main 從 585 下修回 571（基準檔調高亦為 FAIL，故下修）。

其餘為過期 handoff、acceptance、regress、release 等純文件刪除（非 crates/，不影響編譯與測試）。

**大量刪除：** crates/ 淨刪 98 行（主要係刪除 oh-my-moda/crates/oh-my-moda-agent/tests/session_task.rs 126 行測試檔，依「測試不放實作檔」原則移除，測試邏輯以 crate 整合測試覆蓋；其餘為 fail-closed session/task 對應驗證的重構，無行為改動）。

驗收條件：
- cargo check --workspace --tests：無 error
- cargo test --workspace --no-fail-fast：0 失敗
- python3 -I scripts/py/module_lint.py --report 與 --base main：MODULE-LINT OK（async_main 571 與基準持平；baseline 未調高）

**已合入：** PR #307 e50c9f83d3fc4b9e71196011c5cbf952056d4109（pr_merge.py）
