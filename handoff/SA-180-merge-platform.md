**Task ID:** SA-180
**PR:** #302 https://github.com/wusung/oh-my-moda/pull/302
**分支：** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**Head：** 187d85e81689be5228824b53463483861b0f9ddd
**標題：** SA-180: 修正權限閘門設定鍵為 permissions.denyInsteadOfPrompting（REQ-128）
**開立：** task_pr.py 2026-12-18 09:13:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-180
**分支:** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261677.md
**原 verify-fail:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md

**git log --oneline main..HEAD:**
187d85e81 SA-180: 還原非本任務 handoff 與 docs 檔至 main 版本
e4e56a0d1 SA-180: 還原非本任務 acceptance 檔至 main 版本
005519df9 Merge branch 'main' into SA-180-swe-20261669
6003c9e40 SA-180: 修正權限閘門設定鍵為 permissions.denyInsteadOfPrompting（REQ-128）
c1e4828e3 Merge branch 'main' into SA-180-swe-20261669
eb279eaa6 SA-180: 修復 PR #300 與 main 衝突，僅保留本任務變更

**本次修正與原因：**
PR #302 review agent FAIL（head eb279eaa6）：REQ-128 FR-128-01 規定設定鍵為 `permissions.denyInsteadOfPrompting`，實作卻用 `permissions.n`（`PermissionsSettings.n`，`rename = "n"`），`permissions.denyInsteadOfPrompting: true` fixture 不會生效，未符驗收條件（AC-128-01）。

修正：
- `crates/oh-my-moda-config/src/settings.rs`：`PermissionsSettings.n` → `deny_instead_of_prompting`（`#[serde(rename = "denyInsteadOfPrompting")]`，讀取鍵為 `permissions.denyInsteadOfPrompting`，非布林值載入階段 fail-closed，AC-128-05）。
- `crates/oh-my-moda-agent/src/loop_.rs`：`permission_gate` `Decision::Prompt` 分支改用 `settings.permissions.deny_instead_of_prompting`；為真時直接拒絕並回合繼續，拒絕訊息標示 `denyInsteadOfPrompting`（FR-128-04 稽查記錄含工具名稱與原因）；deny 規則優先序不變（FR-128-05/06，不動 `decide()` 矩陣）。
- `crates/oh-my-moda-agent/src/loop_/permission_n_tests.rs`：改名 `permission_deny_instead_of_prompting_tests.rs`，2 個單元測試同步改用 `denyInsteadOfPrompting`（AC-128-01/03）。
- `crates/oh-my-moda-config/tests/permission_gate.rs`：3 個設定載入測試改用 `denyInsteadOfPrompting`（AC-128-01/03/05）。
- 將分支殘留的非本任務異動（docs/bootstrap/ommd-watch.md、docs/qa/SA-180.md、docs/acceptance/SA-172/SA-180、tests/acceptance/SA-172/SA-180、handoff/D-026/PR-304/SA-084 merge-platform 等）全部還原為 main 版本，使 `git diff main` 僅含本任務 6 檔。
- `docs/notes/swe/SA-180.md`：補寫本輪筆記（## 2026-12-18 swe-20261677：結果／根因／教訓）。

**驗證：**
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：全區 0 失敗（含新增 `permission_deny_instead_of_prompting_*` 2 測、`permissions_deny_instead_of_prompting_*` 3 測）。
- `module_lint`：MODULE-LINT OK。
- 已知非本任務既有失敗（與權限閘門無關）：`sa201_paste_collapse` 2 個互動式終端測試於沙箱逾時/無輸出。

**驗收條件：** REQ-128 FR-128-01／AC-128-01（Manual + denyInsteadOfPrompting: true，寫檔不出現互動提示、該呼叫未執行、回合繼續且模型收到拒絕結果）、AC-128-03（未設定維持現行提示路徑）、AC-128-05（非布林值載入階段報錯）、FR-128-05/06（明確 deny 規則優先、不提升權限）。
