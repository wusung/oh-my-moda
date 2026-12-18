**Task ID:** SA-180
**PR:** #302 https://github.com/wusung/oh-my-moda/pull/302
**分支：** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**Head：** 7ff863b11c78919714f47b7a6f567feb212401e6
**標題：** SA-180: 修正權限閘門設定鍵為 permissions.denyInsteadOfPrompting（REQ-128）
**開立：** task_pr.py 2026-12-18 11:41:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261669
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
PR: #302（同一張 PR 更新，重新 review）

本次修正與原因：
PR #302（head 41803dec9）被 review agent FAIL 擋下。SA-180-verify-fail.md 末項指出：loop_.rs 將既有的 `mod mcp_permission;` 替換為 `mod permission_deny_instead_of_prompting_tests;`，導致 `mcp_permission.rs` 中既有的 mcp 參數級 deny 測試（FR-266 / AC-266-01）不再編譯執行；另 PR diff 夾雜非本任務的 handoff/ 與 docs/ 異動。
修正：
1. loop_.rs 保留 `mod mcp_permission;`，僅新增 `mod permission_deny_instead_of_prompting_tests;`，不刪除既有 mcp 參數級 deny 既有測試。
2. 以 `git checkout main --` 還原非本任務 handoff/、docs/ 版本；將合併主線時帶入的非本任務檔（docs/bootstrap/ommd-watch.md 監看記錄、docs/qa/D-026.md、docs/test-reports/D-026.md）從分支移除，使 3-dot PR diff 僅含本任務檔。
3. docs/notes/swe/SA-180.md 檔尾追加 `## 2026-12-18 swe-20261689` 節（結果／根因／教訓）。

本次修正僅碰本任務 REQ-128 權限閘門：設定鍵採 REQ 規定的 `permissions.denyInsteadOfPrompting`（settings.rs `PermissionsSettings.deny_instead_of_prompting`），loop_.rs `permission_gate()` Prompt 分支命中時直接拒絕、不執行、回合繼續；deny 規則優先序不變；非布林值載入階段 fail-closed 報錯（AC-128-05）；未設定時維持現行提示路徑（AC-128-03）。

git log --oneline main..HEAD:
7ff863b11 SA-180: 從分支移除 main 非本任務異動，使 PR diff 僅含本任務檔
2f0f0194a Merge branch 'main' into SA-180-swe-20261669
3fe6ab947 SA-180: 修正 PR #302 review FAIL（REQ-128 權限閘門）
41803dec9 SA-180: 再次對齊目前 main（e89104a47），確保 PR diff 僅含本任務 REQ-128 權限閘門變更
83759e309 SA-180: 解決 PR #302 與 main 衝突，PR diff 僅含本任務 REQ-128 權限閘門變更
187d85e81 SA-180: 還原非本任務 handoff 與 docs 檔至 main 版本
e4e56a0d1 SA-180: 還原非本任務 acceptance 檔至 main 版本
005519df9 Merge branch 'main' into SA-180-swe-20261669
6003c9e40 SA-180: 修正權限閘門設定鍵為 permissions.denyInsteadOfPrompting（REQ-128）
c1e4828e3 Merge branch 'main' into SA-180-swe-20261669
eb279eaa6 SA-180: 修復 PR #300 與 main 衝突，僅保留本任務變更

驗收條件：REQ-128 FR-128-01／AC-128-01（Manual + denyInsteadOfPrompting: true，寫檔不出現互動提示、該呼叫未執行、回合繼續且模型收到拒絕結果）、AC-128-03（未設定維持現行提示路徑）、AC-128-05（非布林值載入階段報錯）、FR-128-05/06（明確 deny 規則優先、不提升權限）。

本機驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 全區 0 失敗（含新增 permission_deny_instead_of_prompting_* 2 測、permissions_deny_instead_of_prompting_* 3 測）；module_lint MODULE-LINT OK；3-dot PR diff 僅剩 settings.rs、loop_.rs、permission_deny_instead_of_prompting_tests.rs、permission_gate.rs、docs/notes/swe/SA-180.md 與 PR 紀錄 handoff/SA-180-merge-platform.md。

未實作項目：無（失敗分類為實作缺陷，所有退回項目已在本任務允許檔內修正）。

**已合入：** PR #302 2539f9e43a2c4faed18e3732debb3f7c4b0cdb9b（pr_merge.py）
