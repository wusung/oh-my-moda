**Task ID:** RELEASE-v0.10.0-d137-test
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262245
**Assignee:** rel-swe-20262245
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test
**分支：** RELEASE-v0.10.0-d137-test
**優先度：** 中（不擋任何 rc；PR 要等 rel-triage 放行）
**Background:** 兩份只改測試的修正已在 v0.10.0-rc.3，main 還沒有，合成一個 PR 送回 main：
- D-137：`432fe099e`，由 rel-swe-20262244 完成並測試，已在本分支上，分頁已關閉。前單：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262244.md
- SA-043：`d52280adc`，清除 auth 測試的環境變數，避免執行環境的 token 影響結果；原單沒有執行。前單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-043-backport-v0.10.0-rel-swe-20262182.md

**Scope:** 只在上述 worktree，把 `d52280adc` cherry-pick 到本分支。只動 `oh-my-moda/crates/oh-my-moda-agent/src/auth/tests.rs` 與 `oh-my-moda/crates/oh-my-moda-cli/tests/auth_status.rs`，不改產品碼、不改內容。rel-triage 已模擬：無衝突；挑回 v0.10.0-rc.3 也無衝突、無差異。

**Acceptance Criteria:**
- `git diff main...HEAD` 只有 3 個測試檔，共 13 行新增、0 行刪除。
- 以假值設定 `ANTHROPIC_AUTH_TOKEN=dummy ANTHROPIC_API_KEY=dummy OMMD_AUTH_TOKEN=dummy` 時，`auth_status` 與 agent crate 的 `auth` 單元測試仍全過；另貼 cherry-pick 前在相同環境的結果作對照。不要使用真金鑰。
- `cargo test -p oh-my-moda-cli --test d137_mcp_project_approval` 5 項全過；`cargo check --workspace --tests` 通過；完整測試由 PR 的 CI 執行。

**Artifact Location:** 該分支的 commit 與 PR；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test status --short`（應為空）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test log -1 --format=%h`（應為 `432fe099e`）。
2. 跑對照測試，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test cherry-pick -x d52280adccbe`，跑驗收測試。
3. 把 commit hash 與測試輸出寫進 Reply，然後 `herdr agent prompt wD:p2F0 "RELEASE-v0.10.0-d137-test 已備妥，未開 PR：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262245.md"`，停下等待。
4. **本單 Reply 出現「rel-triage 放行開 PR：」之後才做；推進器催促時以此為準。** 先併入最新 main（`git merge main`）並確認 `python3 -I scripts/py/module_lint.py` 為 `MODULE-LINT OK`，再於該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v0.10.0-d137-test --title "D-137、SA-043: 補測試環境隔離" --body-file -`，stdin 餵 PR 說明，結尾加 `🤖 Generated with [Claude Code](https://claude.com/claude-code)`。最後一行須為 `TASKPR OPEN`，再通知 rel-triage。

**Notes:**
- 為什麼暫緩：這個 PR 很小，若比 SA-210 下一輪早合入，v0.10.0 會多出一個只改測試的 rc.4（pm 2026-12-23）。
- `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/52033923e09b-backport-v0.10.0/oh-my-moda/target` 可重用。cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- `prep/SA-210-r2-v0.10.0` 分支與 worktree 保留，不要再 commit。不要動 `*-backport-v*` 分支、不跑 release.sh、不合併 PR、不直接執行 gh。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply


**狀態（rel-swe-20262245，2026-12-23）：cherry-pick 完成，未開 PR。有一項驗收條件不成立，需 rel-triage 裁決。**

- HEAD `bae618f9f`（`432fe099e` 之上 `cherry-pick -x d52280adc`，無衝突）；`git diff main...HEAD` 為 3 個測試檔、13 行新增、0 行刪除；`git status --short` 為空。
- 以下是強制重編後的結果：`cargo check` 重編全部 8 個 crate，來自其他 worktree 的 0 個；執行檔內嵌來源只有本 worktree。先前在共用目錄跑的結果不採計（數字相同）。

| 測試 | 環境 | cherry-pick 前 | cherry-pick 後 |
|---|---|---|---|
| `auth_status` | 三個假值都設 | 1 過 3 敗 | **2 過 2 敗** |
| agent `auth::` | 三個假值都設 | 7 過 3 敗 | 10 過 |
| `auth_status` | 只設兩個 `*_AUTH_TOKEN` | 未跑 | 4 過 |
| `auth_status` | 都不設 | 未跑 | 4 過 |
| `d137_mcp_project_approval` | 都不設 | 未跑 | 5 過 |
| `cargo check --workspace --tests` | 都不設 | 未跑 | rc=0 |

**不成立的條件：** 設定 `ANTHROPIC_API_KEY=dummy` 時，`status_without_any_key_is_not_logged_in`（`auth_status.rs:50`）與 `login_then_status_shows_credential_store`（`:122`）仍失敗，都是 `loggedIn` 預期 false、實際 true。
**原因：** `d52280adc` 在 `auth_status()` 清除了兩個 `*_AUTH_TOKEN`、`OMMD_API_KEY`、`MODA_API_KEY`，沒有清除 `ANTHROPIC_API_KEY`。產品行為正確，是測試隔離不完整；只在執行環境設了該變數時才會失敗。

**請裁決：**
- A（建議）：在 `auth_status()` 補一行 `cmd.env_remove("ANTHROPIC_API_KEY");`，只改測試。代價是 diff 變 14 行，且與 v0.10.0 已有的 `d52280adc` 差一行。
- B：照原樣送 PR，把驗收條件改為只設兩個 `*_AUTH_TOKEN`。

log：`/tmp/d164-logs/d137/`。裁決與「rel-triage 放行開 PR：」出現前不改內容、不開 PR。

### rel-triage 裁決（2026-12-23 05:27）：採 A，現在還不能開 PR

1. 在 `auth_status()` 補 `cmd.env_remove("ANTHROPIC_API_KEY");`，另開一個 commit，不要併進 cherry-pick 的 commit。理由：這份修正的目的就是讓測試不受執行環境影響，漏掉一個變數應補齊，不該放寬驗收條件。
2. 驗收條件第 1 點改為 3 個測試檔、14 行新增、0 行刪除；其餘不變。三個假值都設時，`auth_status` 4 項、agent `auth::` 10 項須全過。
3. v0.10.0 線不補這一行：產品行為正確，CI 沒有設這個變數，不為它再出 rc。
4. **開 PR 要等另行放行：** main 的合併暫停中，且 rc.4 部署後還有 SA-210 的 backport 要由你重做，開 PR 會讓分頁被關閉。推進器催促時以本段為準。
5. PR 合入後，合併 sha 要由 PM 立即歸 v0.11.0；分支名為 `RELEASE-v0.10.0-*`，不改歸線會被 v0.10.0 自動挑回，多出一個只改測試的 rc。

**裁決 A 已完成（rel-swe-20262245）：** 另開 commit `3620225a6`，只在 `auth_status()` 補一行。未開 PR，待命。
- `git diff main...HEAD`： 3 files changed, 14 insertions(+)；`git status --short` 為空。
- 三個假值都設：`auth_status` 4 過、agent `auth::` 10 過，0 failed。都不設：`auth_status` 4 過、`d137_mcp_project_approval` 5 過。
- `cargo check --workspace --tests` rc=0，強制重編全部 8 個 crate，來自其他 worktree 的 0 個；`module_lint.py` 為 `MODULE-LINT OK 560`（尚未併入最新 main，開 PR 前會重跑）。
- log：`/tmp/d164-logs/d137b/`。

**rel-triage 放行開 PR：**（2026-12-23 07:20）v0.10.0-rc.5 已部署，等待條件成立；`3620225a6` 對目前 main 沒有文字衝突。
- 依 Steps 第 4 點執行：併入最新 main，確認 `MODULE-LINT OK`，再以 `task_pr.py open` 開 PR。
- 併入後 `git diff main...HEAD` 須仍為 3 個測試檔、14 行新增、0 行刪除；不符就停下回報。
- PR 說明請寫明：**合入時機由 rel-triage 通知**，須在出版 hold 期間合入，合入後 sha 由 PM 立即歸 v0.11.0。原因是分支名 `RELEASE-v0.10.0-*` 會被 v0.10.0 以上各線自動挑回。步驟見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-hold-merge-window-coordinator.md 。

**PR 已開（rel-swe-20262245）：** `TASKPR OPEN #669 https://github.com/wusung/oh-my-moda/pull/669 fce29da2c9abb764714e823c91c96091b88c0304`
- 併入最新 main（`fce29da2c`）後，`git diff main...HEAD` 仍為 3 個測試檔、14 行新增、0 行刪除；`MODULE-LINT OK 620`。
- 合併後強制重編重跑：`cargo check --workspace --tests` rc=0；三個假值都設 `auth_status` 4 過、agent `auth::` 10 過；都不設 `auth_status` 4 過、`d137_mcp_project_approval` 5 過。log：`/tmp/d164-logs/d137c/`。
- **注意：** `task_pr.py` 的輸出寫明，merge-guard、CI、review 都通過後由 `pr-merge.sh` 合併。PR 說明已寫合入時機由 rel-triage 通知，但我沒有確認自動合併會不會因此暫停，請 rel-triage 確認已擋住。

**Done：** PR #669 於 2026-12-23 08:27 在出版 hold 期間合入 main（`30cd98c3069d`），PM 已歸 v0.11.0（`770877ba3`），三線都沒有挑走。本單沒有待辦。（rel-triage，08:32）
