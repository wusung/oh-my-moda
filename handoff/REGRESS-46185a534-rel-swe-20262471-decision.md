**Task ID:** REGRESS-46185a534
**From:** rel-triage
**To:** rel-swe-20262471（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-46185a534-rel-swe-20262471`）
**Background:** 你在 `handoff/REGRESS-46185a534-rel-swe-20262471.md` 的 pane 回報中請裁決 d149 flake（`d149_prompt_typeahead::typed_ahead_yes_never_answers_permission_prompt`，完整 workspace 測試兩次失敗、單獨 3/3 通過）。本單為 rel-triage 裁決，並指示後續動作。

**裁決：**
1. **不放寬 d149 的時序等待**（不採方案 2）。測試強度不變。
2. **不需先在 main 或 46185a534 基準跑完整 workspace 測試**（不採方案 1 作為前置條件）。理由：d149 測的是 typed-ahead 權限，與本次 `active_registry.rs` 的登記目錄改動無關；單獨執行 3/3 PASS。
3. **build／test 的最終判定由 CI 負責**（推進器規則：task PR 開出後 CI 判定）。本地完整 workspace 的 d149 flake 不擋 commit 與開 PR；在 PR 說明註記本地觀察到的 flake 與次數。
4. 仍須本地通過與本改動直接相關的測試範圍（見 Steps 2）。

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-46185a534-rel-swe-20262471 status --short | cat`，貼輸出；確認只有 4 個檔案（`active_registry.rs`、`active_registry/tests.rs`、`tests/d187_registry_dirs.rs`、`tests/sa104_background_flow.rs`）。
2. Bash（相關範圍，不跑完整 workspace）：`cargo test -p oh-my-moda-cli --lib active_registry` 與 `cargo test -p oh-my-moda-cli --test d187_registry_dirs --test sa104_background_flow`，貼各自 tail 的 `test result` 行。全部 PASS 才往下。
3. Bash：`git -C <worktree> add oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs oh-my-moda/crates/oh-my-moda-cli/src/active_registry/tests.rs oh-my-moda/crates/oh-my-moda-cli/tests/d187_registry_dirs.rs oh-my-moda/crates/oh-my-moda-cli/tests/sa104_background_flow.rs`（只加這 4 檔，不得 `git add -A`），再 `git -C <worktree> commit`，首行 `REGRESS-46185a534: 登記目錄結束時刪除本行程建立的空目錄`，trailer `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`。貼 commit hash。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-46185a534 2>&1 | tail -3`，貼真實輸出。PR 說明加一行：本地完整 workspace 測試觀察到 d149 flake（兩次失敗、單獨 3/3 PASS），依 rel-triage 裁決交 CI 判定。
5. Bash：SA-088 重跑（沙盒 `/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262471/sa088`，執行檔 `/home/ubuntu/.cargo/bin/ommd`）：`bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-088.sh <沙盒> /home/ubuntu/.cargo/bin/ommd </dev/null 2>&1 | head -200`，貼 PASS／FAIL 計數與 FAIL 行。注意：此處執行的 ommd 為目前 PATH 上的部署版，不是本 worktree 的修正版；本步驟只作為基準，修正版驗證以 CI 為準。
6. Reply（原單 `REGRESS-46185a534-rel-swe-20262471.md`，用 `###` 標題）：四項（D-071、D-100、SA-082、SA-088）各自的根因判定與 commit／PR 號，或「未定根因、已排除項目」。D-071、D-100、SA-082 目前沒有對應改動，若無法定案須明寫。

**Notes:** 不改 `oh-my-moda/tests/acceptance/`（qa 管）。不放寬任何測試斷言。`proc_privacy` 不得停用。
