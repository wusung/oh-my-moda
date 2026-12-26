**Task ID:** D-177
**PR:** #868 https://github.com/wusung/oh-my-moda/pull/868
**分支：** D-177-swe-20262494
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-20262494
**Head：** 6337d210a91cf5f05403b7ceb37a7b2befd6d12f
**標題：** doctor 輸出設定載入警告，managed 非布林不顯示純粹 OK
**開立：** task_pr.py 2026-12-27 02:02:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-177
**分支:** D-177-swe-20262494
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-20262494
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-177-swe-20262494.md
**git log --oneline main..HEAD:**
```
6337d210a D-177: Redo doctor 輸出設定載入警告，managed 非布林不顯示純粹 OK
```
**改了哪些檔與原因：**
1. `oh-my-moda/crates/oh-my-moda-cli/src/commands/doctor.rs`：`run()` 拆為可供測試呼叫的 `doctor_report()`，在 `Organization policy` 行之後輸出 `report.warnings` 全部（`- warning: …`），rc 維持 0，警告不計入 issues（修正要求 #1）；`organization_policy()` 遇 managed 有 `startup_error`（如 `allowManagedHooksOnly: "yes"`、`disableAllHooks: "yes"`）時不顯示純粹 `OK`，而輸出鍵名與 managed 設定檔路徑（修正要求 #2）；不改 `evaluate()` 求值結果，doctor 不中止（修正要求 #3）。
2. `oh-my-moda/crates/oh-my-moda-cli/src/commands/doctor/tests.rs`：新增 `doctor_emits_report_warnings` 單元測試，驗證 doctor 輸出 `report.warnings`（驗收要求 #4：qc 重跑 #8）。
3. `docs/notes/swe/D-177.md`：尾追加 `## 2026-12-27 swe-20262494 Redo` 筆記（結果／根因／教訓，與修正同一 commit，依 handoff step 2b）。

**驗收條件（對應退回原因 #8 AC-167-07b）：**
- managed `allowManagedHooksOnly: "yes"` 跑 `ommd doctor`：rc=0（不中止），輸出含 `allowManagedHooksOnly` 與 managed 路徑，不顯示純粹 `Organization policy: OK (managed settings: …)`。
- managed `disableAllHooks: "yes"`：同樣有警告、rc 維持 0、不顯示純粹 `OK`。
- 不退步：AC-167-07a（managed non-boolean 啟動失敗 rc=1）、AC-167-14e（managed disableAllHooks non-boolean 啟動失敗）維持。

**本機驗證：** `cargo check --workspace` 通過；`doctor_emits_report_warnings` 測試通過；`oh-my-moda-config` lib 測試 910 passed、0 failed（含 AC-167-10 nine_combinations、AC-167-14 invalid_disable_all 等）。CI 仍為最終判定。
