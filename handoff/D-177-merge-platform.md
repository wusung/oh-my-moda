**Task ID:** D-177
**PR:** #868 https://github.com/wusung/oh-my-moda/pull/868
**分支：** D-177-swe-20262494
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-20262494
**Head：** bb3bfd22fa436bba4cf1568536b904e7ebf3bd1d
**標題：** doctor 輸出設定載入警告，managed 非布林不顯示純粹 OK
**開立：** task_pr.py 2026-12-27 04:40:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-177
**分支:** D-177-swe-20262494
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-20262494
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-177-swe-20262494.md

**git log --oneline main..HEAD:**
```
bb3bfd22f D-177: 修正 doctor 載入警告測試不依賴家目錄環境，CI 穩定通過
6337d210a D-177: Redo doctor 輸出設定載入警告，managed 非布林不顯示純粹 OK
```

**本次修正與原因：**
CI FAIL（run 51986744794），單一項目 `ommd::commands::doctor::tests::doctor_emits_report_warnings`。production code `doctor.rs` 已依 AC-167-07b 輸出 `report.warnings`（`- warning: …`）、managed 有 `startup_error` 時 `organization_policy()` 不顯示純粹 `OK`，rc 維持 0；失敗在測試本身依賴 `~/.claude/settings.json` / `~/.ommd/settings.json` 現有 hooks 載入警告，CI 無這些檔案則 `report.warnings` 為空，斷言失敗。改以 `OMMD_SETTINGS_FILE` 指向自行建立的臨時檔（`disableAllHooks` 非布林＋PreToolUse hook），使 `report.warnings` 在任何環境皆可複現。

**驗收條件（對應退回原因 AC-167-07b）：**
- managed `allowManagedHooksOnly: "yes"` 跑 `ommd doctor`：rc=0，輸出含 `allowManagedHooksOnly` 與 managed 路徑，不顯示純粹 `Organization policy: OK (managed settings: …)`。
- managed `disableAllHooks: "yes"`：同樣有警告、rc 維持 0、不顯示純粹 `OK`。
- 不退步：AC-167-07a（managed non-boolean 啟動失敗 rc=1）、AC-167-14e（managed disableAllHooks non-boolean 啟動失敗）維持。
- 本機：`cargo check --workspace --tests` 通過；`doctor_emits_report_warnings` 測試通過。

只修本任務的問題；未碰 REQ-167／REQ-004 條文、未碰去重與 `/goal` 既有正確行為。

**已合入：** PR #868 653d9003b2d1adcc29f5663e4bbb4977a547102e（pr_merge.py）
