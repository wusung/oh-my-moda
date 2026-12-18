**Task ID:** SA-180
**PR:** #302 https://github.com/wusung/oh-my-moda/pull/302
**分支：** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**Head：** eb279eaa682419f95f8c1418b5b6c5f801da9161
**標題：** 修復 PR #300 與 main 衝突，僅保留本任務變更
**開立：** task_pr.py 2026-12-18 05:37:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-180
**分支:** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261669.md
**原 verify-fail:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md

**git log --oneline main..HEAD:**
eb279eaa6 SA-180: 修復 PR #300 與 main 衝突，僅保留本任務變更

**改動檔與原因（共 6 檔，皆為本任務 SA-180 權限閘門 / REQ-128）：**
- crates/oh-my-moda-agent/src/loop_.rs：併入 permissions.n 權限閘門（settings.permissions.n=true 時，需提示的呼叫改為直接拒絕且回合繼續）；測試模組 mcp_permission 替換為 permission_n_tests（+6/-3 行）。
- crates/oh-my-moda-agent/src/loop_/permission_n_tests.rs：新增 permissions.n 單元測試（新檔 +141 行）。
- crates/oh-my-moda-config/src/settings.rs：在 PermissionsSettings 新增 `n` 欄位（+6 行）。
- crates/oh-my-moda-config/tests/permission_gate.rs：權限閘門測試（+50 行）。
- docs/notes/swe/SA-180.md：SWE 開發筆記（+6 行）。
- docs/requirements/backlog.md：相關 SA 狀態由 Redo 更新為 Deployed（+20/-? 行）。

**驗證：**
- `cargo check --workspace --tests`：通過（exit 0）。
- `cargo test --workspace --no-fail-fast`：agent lib 190 測試全通過（含 loop_::tests::test_permission_checking）；其餘 crate 測試通過。
- 已知非本任務既有失敗（與權限閘門無關）：`sa201_paste_collapse` 2 個互動式終端測試於沙箱逾時/無輸出（與貼上摺疊相關，未碰觸本任務程式碼）；`d018_input_echo` 單獨運行 4 測試全通過。

PR 以 main 為基準，`git diff main` 僅 6 個 SA-180 檔，未併入 main 的雜亂 handoff/ 與 docs/ 變更。
