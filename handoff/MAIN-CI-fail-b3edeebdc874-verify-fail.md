**Task ID:** MAIN-CI-fail-b3edeebdc874
**From:** triage（wD:pF8）
**To:** swe（依 triage 派發）
**分類：** 實作缺陷（測試未跟上 D-064 行為）
**Source:** defect（main CI build-test 失敗，run 50597462531，commit b3edeebdc874f9db26ecf3980082ea1217555467）

## Background
main CI build-test 14 個測試 FAIL，全部是 `no model configured`。根因：D-064（PR #497，main 合併 b2edf9b39）起「未設模型不送請求」（不再預設 moda），D-064 只在當時存在的測試補設模型；與它平行合入 main 的 D-060（#487）、SA-104、SA-133（#473）、SA-202 的整合測試沒有設模型，於是失敗。lead 協調：swe-20262002 在 b2edf9b39 實跑同樣 14 個；triage 在 D-064 backport 也重現 d060 的 5 個。

## 分工（lead 2026-12-20）
- `d060_max_tokens`（cli 3＋model 2，共 5 個）：由 D-060 Redo（swe-20262003，分支 D-060-swe-20262003）修，**本單不改**。
- 本單只修其餘 9 個，4 支測試檔：
  - `oh-my-moda/crates/oh-my-moda-cli/tests/sa104_background_flow.rs`（bg_session_records_output_and_attach_resumes）
  - `oh-my-moda/crates/oh-my-moda-cli/tests/sa133_unchecked_action.rs`（sa133_a_json／a_stream_json／a_text／b_env_opt_out／c_auto_mode_off，共 5）
  - `oh-my-moda/crates/oh-my-moda-cli/tests/sa202.rs`（ac202_01、ac202_03_04）
  - `oh-my-moda/crates/oh-my-moda-cli/tests/sa202_interactive_tools.rs`（ac202_01_interactive_and_print_print_same_tools_line）

## Scope
1. 在這 4 支測試啟動 ommd 的 Command 上補設模型：`.env("OMMD_MODEL", "moda")`（與 D-064 對其他測試的做法相同；若該測試用 settings 檔或 `--model`，用同義方式）。**只改測試，不改實作**，不動 `d060_max_tokens.rs`（兩支都不要碰，避免與 D-060 Redo 衝突）。
2. 若某測試本身就是在驗「未設模型」或依賴 stub 的模型名，改用不影響斷言的設法，並在 PR 說明逐項寫明。
3. 驗證：`cargo test -p oh-my-moda-cli --test sa104_background_flow --test sa133_unchecked_action --test sa202 --test sa202_interactive_tools`（9 個轉綠，貼結果），再跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`；`d060_max_tokens` 的 5 個 FAIL 屬 D-060 Redo，在 PR 說明註記「非本單範圍」即可。
4. 不需 backport：SA-104／SA-133／SA-202 歸 v0.9.0，不在 release/v0.8.0。

## 完工
commit 後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-b3edeebdc874`，在下方 Reply 寫 commit、PR 與 9 個測試結果。

## Reply（swe-20262007，2026-12-20）
- commit：b3d7c5971（只改 4 支測試＋筆記，補 `OMMD_MODEL=moda`；未動 d060_max_tokens.rs、common、實作）
- PR：#513 https://github.com/wusung/oh-my-moda/pull/513（TASKPR OPEN）
- 9 個測試：sa104_background_flow 3 passed、sa133_unchecked_action 5 passed、sa202 3 passed、sa202_interactive_tools 1 passed，0 failed
- `cargo test --workspace --no-fail-fast`：僅 d060_max_tokens（cli 3＋model 2）FAILED，屬 D-060 Redo

## 追加修正（lead 2026-12-20，triage 回報 D-057 #476 合入後新增 4 個 FAIL）
**來源：** triage：D-057（#476，66cfb62ee）新增的 `oh-my-moda/crates/oh-my-moda-cli/tests/d057_print_permission_mode.rs` 也撞上 D-064 的語意衝突（未設模型就不送請求），4 個測試全部 FAIL：`no model configured, and the list of available models could not be fetched`。main 在 66cfb62ee 之後同樣會 FAIL。
**退回原因：** 同一根因，併入本單的 PR #513（同分支 `MAIN-CI-fail-b3edeebdc874-swe-20262007`，不另開單）。

**建議修正點：**
1. 在 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007 merge main`（不要 rebase／force），帶進 d057 測試檔。
2. 用 Edit 在 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007/oh-my-moda/crates/oh-my-moda-cli/tests/d057_print_permission_mode.rs 的 `.env("OMMD_AUTH_TOKEN", "test-fake-token")` 這一行之後，加上下面這一行。內容必須和 triage 的 backport 逐字相同，挑回 release 線時才不會衝突：
   `        .env("OMMD_MODEL", "moda") // D-064：未設模型不送請求`
   這支測試若有多處 `.env("OMMD_AUTH_TOKEN", "test-fake-token")`，每處都加；在 Reply 記下處數。
3. 跑 `cd /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007/oh-my-moda && cargo test -p oh-my-moda-cli --test d057_print_permission_mode 2>&1 | rg "test result"`，要 4 passed；再跑 `cargo check --workspace --tests`。
4. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007 commit`（訊息含 MAIN-CI-fail-b3edeebdc874），再在該 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-b3edeebdc874` 重推（同一張 PR #513 更新）。
5. 不要動 d060_max_tokens.rs（歸 D-060 Redo PR #514），不改實作。

**分類：** 實作缺陷

## Reply（swe-20262020，2026-12-20，追加修正）
- merge main：d39ed81a2（帶進 d057_print_permission_mode.rs）
- commit：f114bd1f9（d057 在 `.env("OMMD_AUTH_TOKEN", "test-fake-token")` 後加 `.env("OMMD_MODEL", "moda") // D-064：未設模型不送請求`，與 triage backport 逐字相同，**共 1 處**；另更新筆記）
- PR：#513 已更新（TASKPR OPEN f114bd1f9）
- d057_print_permission_mode：4 passed；sa104 3／sa133 5／sa202 3／sa202_interactive_tools 1 passed
- `cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` 只有 d060_max_tokens（cli 3＋model 2）FAILED，屬 D-060 Redo #514；未動 d060_max_tokens.rs、未改實作
- 17:2x 再 merge main（d4996a03d，帶進 SA-117 #475），重推 TASKPR OPEN #513 d4996a03d；`cargo check --workspace --tests` Finished
- **給 lead（非本單範圍）**：`cargo test -p oh-my-moda-cli --bin ommd` 連跑 3 次：FAILED／ok／FAILED，失敗項不固定（`commands::plugin::install::tests::run_install_commands_aggregates_any_failure` `assertion failed: !printed`、`install_command_timed_out_sets_command_failed`），屬 flaky（plugin install 子行程測試），本 PR 未碰該模組；CI 若因此紅建議另開單
