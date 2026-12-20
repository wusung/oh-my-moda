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
